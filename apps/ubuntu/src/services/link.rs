//! Le lien avec le serveur : ce que chaque appel à l'API en apprend.
//!
//! [`Session::call`](super::session::Session::call) prévient le lien au
//! départ et au retour de chaque appel. L'interface y lit trois choses :
//!
//! - l'état écrit sous le nom du compte ([`Link::state`]) ;
//! - si une action refusée peut être refaite ([`Link::refused`]) ;
//! - le moment où une relecture a échoué alors que rien ne l'avait encore
//!   dit (signal `lost`), et celui où le serveur répond de nouveau
//!   (`restored`).
//!
//! Les règles sont dans `docs/chargement-et-erreurs.md`.

use std::cell::{Cell, RefCell};
use std::sync::OnceLock;
use std::time::Duration;

use chrono::{DateTime, Local};
use gtk::glib;
use gtk::glib::subclass::Signal;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

/// Un appel plus court ne montre pas « Synchronisation ».
const QUIET: Duration = Duration::from_millis(200);

/// Ce qui s'écrit sous le nom du compte.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum)]
#[enum_type(name = "OverkillLinkState")]
pub enum LinkState {
    #[default]
    Synced,
    /// Un appel dure, ou un essai est en cours pendant une coupure.
    Syncing,
    /// Le serveur ne répond pas.
    Offline,
}

/// Comment un appel s'est terminé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// L'API a fait ce qui était demandé.
    Answered,
    /// L'API a dit non : refaire la demande ne changerait rien.
    Refused,
    /// L'API a répondu par une panne.
    Broken,
    /// L'API n'a pas répondu.
    Unreachable,
}

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Link)]
    pub struct Link {
        #[property(get, builder(LinkState::default()))]
        pub(super) state: Cell<LinkState>,
        /// Le dernier appel est resté sans réponse.
        #[property(get)]
        pub(super) offline: Cell<bool>,
        /// Un essai demandé par « Réessayer » est en cours.
        #[property(get)]
        pub(super) retrying: Cell<bool>,

        /// Les appels partis et pas encore revenus.
        pub(super) running: Cell<u32>,
        /// Un appel dure depuis plus de [`QUIET`].
        pub(super) busy: Cell<bool>,
        pub(super) busy_wait: RefCell<Option<glib::JoinHandle<()>>>,
        pub(super) last: Cell<Option<Outcome>>,
        pub(super) read_at: Cell<Option<DateTime<Local>>>,
        /// La coupure en cours a déjà été dite, par une fenêtre ou un toast.
        pub(super) told: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Link {
        const NAME: &'static str = "OverkillLink";
        type Type = super::Link;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Link {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    // Une action part vers l'API.
                    Signal::builder("called").build(),
                    // Une relecture a échoué, et rien n'a encore dit la coupure.
                    Signal::builder("lost").build(),
                    // Le serveur répond de nouveau.
                    Signal::builder("restored").build(),
                ]
            })
        }
    }
}

glib::wrapper! {
    pub struct Link(ObjectSubclass<imp::Link>);
}

impl Default for Link {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Link {
    /// Un appel part. `quiet` : une lecture, ou un essai de l'app pendant une
    /// coupure. Rien n'y change sur le serveur : ce n'est pas une action.
    pub(super) fn begin(&self, quiet: bool) {
        let imp = self.imp();
        imp.running.set(imp.running.get() + 1);
        if imp.running.get() == 1 {
            let wait = glib::spawn_future_local(glib::clone!(
                #[weak(rename_to = link)]
                self,
                async move {
                    glib::timeout_future(QUIET).await;
                    let imp = link.imp();
                    imp.busy_wait.replace(None);
                    imp.busy.set(true);
                    link.settle();
                }
            ));
            imp.busy_wait.replace(Some(wait));
        }
        if !quiet {
            self.emit_by_name::<()>("called", &[]);
        }
    }

    /// Un appel revient.
    pub(super) fn end(&self, outcome: Outcome) {
        let imp = self.imp();
        imp.running.set(imp.running.get().saturating_sub(1));
        if imp.running.get() == 0 {
            if let Some(wait) = imp.busy_wait.take() {
                wait.abort();
            }
            imp.busy.set(false);
        }
        imp.last.set(Some(outcome));

        let was_offline = imp.offline.get();
        let offline = match outcome {
            Outcome::Unreachable => true,
            Outcome::Answered | Outcome::Refused => false,
            // Une panne ne dit rien du lien : il reste ce qu'il était.
            Outcome::Broken => was_offline,
        };
        if outcome == Outcome::Answered {
            imp.read_at.set(Some(Local::now()));
        }
        if offline != was_offline {
            imp.offline.set(offline);
            self.notify_offline();
        }
        self.settle();
        if was_offline && !offline {
            imp.told.set(false);
            self.emit_by_name::<()>("restored", &[]);
        }
    }

    /// La session se ferme : le lien repart de zéro.
    pub(super) fn reset(&self) {
        let imp = self.imp();
        imp.last.set(None);
        imp.read_at.set(None);
        imp.told.set(false);
        if imp.offline.replace(false) {
            self.notify_offline();
        }
        self.settle();
    }

    pub(super) fn set_retrying(&self, retrying: bool) {
        if self.imp().retrying.replace(retrying) != retrying {
            self.notify_retrying();
        }
        self.settle();
    }

    fn settle(&self) {
        let imp = self.imp();
        let state = if imp.retrying.get() || imp.busy.get() {
            LinkState::Syncing
        } else if imp.offline.get() {
            LinkState::Offline
        } else {
            LinkState::Synced
        };
        if imp.state.replace(state) != state {
            self.notify_state();
        }
    }

    /// Une action vient d'être refusée. Rend vrai si la refaire peut
    /// aboutir : le serveur n'a pas répondu, ou il est en panne. Le message
    /// qui suit dit la coupure : la fenêtre « Connexion perdue » ne s'ouvrira
    /// pas en plus.
    ///
    /// À appeler dès le retour de l'appel, avant d'en attendre un autre.
    pub fn refused(&self) -> bool {
        let imp = self.imp();
        if imp.offline.get() {
            imp.told.set(true);
        }
        matches!(imp.last.get(), Some(Outcome::Unreachable | Outcome::Broken))
    }

    /// Une relecture vient d'échouer alors que la page a des données. Le
    /// signal `lost` part si le serveur ne répond pas et que rien ne l'a
    /// encore dit pendant cette coupure.
    pub fn reading_failed(&self) {
        let imp = self.imp();
        if imp.offline.get() && !imp.told.replace(true) {
            self.emit_by_name::<()>("lost", &[]);
        }
    }

    /// Le moment de la dernière réponse du serveur.
    pub fn read_at(&self) -> Option<DateTime<Local>> {
        self.imp().read_at.get()
    }

    /// Une action part vers l'API : un toast d'action refusée s'efface.
    pub fn connect_called<F: Fn() + 'static>(&self, callback: F) -> glib::SignalHandlerId {
        self.connect_local("called", false, move |_| {
            callback();
            None
        })
    }

    pub fn connect_lost<F: Fn() + 'static>(&self, callback: F) -> glib::SignalHandlerId {
        self.connect_local("lost", false, move |_| {
            callback();
            None
        })
    }

    pub fn connect_restored<F: Fn() + 'static>(&self, callback: F) -> glib::SignalHandlerId {
        self.connect_local("restored", false, move |_| {
            callback();
            None
        })
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::services::session::tests::on_main_loop;

    fn counted(link: &Link, connect: impl Fn(&Link, Box<dyn Fn()>)) -> Rc<Cell<u32>> {
        let count = Rc::new(Cell::new(0));
        let seen = count.clone();
        connect(link, Box::new(move || seen.set(seen.get() + 1)));
        count
    }

    #[test]
    fn a_call_without_answer_puts_the_link_offline_until_one_is_answered() {
        on_main_loop(|| async {
            let link = Link::default();
            let restored = counted(&link, |link, run| {
                link.connect_restored(run);
            });
            assert_eq!(link.state(), LinkState::Synced);
            assert!(link.read_at().is_none());

            link.begin(false);
            link.end(Outcome::Unreachable);
            assert!(link.offline());
            assert_eq!(link.state(), LinkState::Offline);

            // Une panne ne dit pas que le serveur est revenu.
            link.begin(false);
            link.end(Outcome::Broken);
            assert!(link.offline());

            // Un refus, si : le serveur a répondu.
            link.begin(false);
            link.end(Outcome::Refused);
            assert!(!link.offline());
            assert_eq!(link.state(), LinkState::Synced);
            assert_eq!(restored.get(), 1);
            assert!(link.read_at().is_none());

            link.begin(false);
            link.end(Outcome::Answered);
            assert!(link.read_at().is_some());
            assert_eq!(restored.get(), 1);
        });
    }

    #[test]
    fn only_a_silent_server_or_a_breakdown_is_worth_a_second_try() {
        on_main_loop(|| async {
            let link = Link::default();
            assert!(!link.refused());
            for (outcome, again) in [
                (Outcome::Answered, false),
                (Outcome::Refused, false),
                (Outcome::Broken, true),
                (Outcome::Unreachable, true),
            ] {
                link.begin(false);
                link.end(outcome);
                assert_eq!(link.refused(), again, "{outcome:?}");
            }
        });
    }

    #[test]
    fn a_cut_is_told_once() {
        on_main_loop(|| async {
            let link = Link::default();
            let lost = counted(&link, |link, run| {
                link.connect_lost(run);
            });

            // Tant que le serveur répond, une relecture ratée n'ouvre rien.
            link.reading_failed();
            assert_eq!(lost.get(), 0);

            link.begin(false);
            link.end(Outcome::Unreachable);
            link.reading_failed();
            link.reading_failed();
            assert_eq!(lost.get(), 1);

            // Le serveur revient, puis repart : c'est une autre coupure.
            link.begin(false);
            link.end(Outcome::Answered);
            link.begin(false);
            link.end(Outcome::Unreachable);
            // Découverte par une action : le toast la dit, pas la fenêtre.
            assert!(link.refused());
            link.reading_failed();
            assert_eq!(lost.get(), 1);
        });
    }

    #[test]
    fn a_trial_of_the_app_is_not_an_action() {
        on_main_loop(|| async {
            let link = Link::default();
            let called = counted(&link, |link, run| {
                link.connect_called(run);
            });
            link.begin(true);
            link.end(Outcome::Unreachable);
            assert_eq!(called.get(), 0);
            link.begin(false);
            link.end(Outcome::Answered);
            assert_eq!(called.get(), 1);
        });
    }

    #[test]
    fn a_long_call_shows_as_syncing() {
        on_main_loop(|| async {
            let link = Link::default();
            link.begin(false);
            assert_eq!(link.state(), LinkState::Synced);
            glib::timeout_future(QUIET + Duration::from_millis(80)).await;
            assert_eq!(link.state(), LinkState::Syncing);
            // Un second appel prolonge l'attente, le dernier retour la finit.
            link.begin(false);
            link.end(Outcome::Answered);
            assert_eq!(link.state(), LinkState::Syncing);
            link.end(Outcome::Answered);
            assert_eq!(link.state(), LinkState::Synced);

            // Un essai demandé se voit aussitôt, même pendant une coupure.
            link.begin(false);
            link.end(Outcome::Unreachable);
            link.set_retrying(true);
            assert_eq!(link.state(), LinkState::Syncing);
            link.set_retrying(false);
            assert_eq!(link.state(), LinkState::Offline);
        });
    }
}
