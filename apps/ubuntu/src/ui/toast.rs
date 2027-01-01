//! Un message flottant, posé en bas d'un `GtkOverlay`.
//!
//! - Une confirmation ([`Toast::show`]) s'efface seule et peut proposer
//!   « Annuler ».
//! - Une action refusée ([`Toast::refuse`]) reste jusqu'à « Réessayer », la
//!   croix ou l'action suivante ([`Toast::dismiss_refusal`]).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;

/// Le temps laissé pour lire une confirmation, ou l'annuler.
pub const SECONDS: u64 = 6;

/// Ce que refait « Réessayer ».
pub type Again = Rc<dyn Fn()>;

/// Ce que défait « Annuler ».
type Undo = Rc<dyn Fn()>;

#[derive(Clone)]
pub struct Toast {
    root: gtk::Box,
    icon: gtk::Image,
    label: gtk::Label,
    undo: gtk::Button,
    retry: gtk::Button,
    close: gtk::Button,
    timer: Rc<RefCell<Option<glib::SourceId>>>,
    /// Ce que refait « Réessayer », tant qu'une action refusée est affichée.
    again: Rc<RefCell<Option<Again>>>,
    /// Le message affiché dit une action refusée.
    refusal: Rc<Cell<bool>>,
    /// Ce que fait « Annuler » : l'annulation de la page.
    page_undo: Rc<RefCell<Option<Undo>>>,
    /// Ce que fait « Annuler » pour le message affiché, s'il a sa propre
    /// façon de se défaire.
    own_undo: Rc<RefCell<Option<Undo>>>,
}

impl Default for Toast {
    fn default() -> Self {
        Self::new()
    }
}

impl Toast {
    pub fn new() -> Self {
        let root = gtk::Box::builder()
            .visible(false)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::End)
            .build();
        root.add_css_class("toast");
        let icon = gtk::Image::new();
        let label = gtk::Label::new(None);
        let undo = gtk::Button::with_label("Annuler");
        undo.add_css_class("btn");
        undo.add_css_class("btn-ghost");
        let retry = gtk::Button::with_label("Réessayer");
        retry.add_css_class("btn");
        retry.add_css_class("btn-ghost");
        let close = gtk::Button::from_icon_name("ph-x-symbolic");
        close.set_tooltip_text(Some("Fermer"));
        close.update_property(&[gtk::accessible::Property::Label("Fermer")]);
        close.add_css_class("btn-quiet");
        close.add_css_class("close");
        root.append(&icon);
        root.append(&label);
        root.append(&undo);
        root.append(&retry);
        root.append(&close);
        let toast = Self {
            root,
            icon,
            label,
            undo,
            retry,
            close,
            timer: Rc::default(),
            again: Rc::default(),
            refusal: Rc::default(),
            page_undo: Rc::default(),
            own_undo: Rc::default(),
        };
        toast.undo.connect_clicked({
            let toast = toast.clone();
            move |_| {
                // L'annulation du message passe avant celle de la page.
                let undo = toast
                    .own_undo
                    .take()
                    .or_else(|| toast.page_undo.borrow().clone());
                toast.hide();
                if let Some(undo) = undo {
                    undo();
                }
            }
        });
        toast.retry.connect_clicked({
            let toast = toast.clone();
            move |_| {
                let again = toast.again.borrow().clone();
                toast.hide();
                if let Some(again) = again {
                    again();
                }
            }
        });
        toast.close.connect_clicked({
            let toast = toast.clone();
            move |_| toast.hide()
        });
        toast
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Ce que fait « Annuler ». La confirmation s'efface aussitôt.
    pub fn connect_undo(&self, run: impl Fn() + 'static) {
        self.page_undo.replace(Some(Rc::new(run)));
    }

    /// Affiche `text` quelques secondes, avec « Annuler », qui lance `undo`
    /// plutôt que l'annulation habituelle de la page.
    pub fn show_undoable(&self, text: &str, undo: impl Fn() + 'static) {
        self.show(text, true);
        self.own_undo.replace(Some(Rc::new(undo)));
    }

    /// Affiche `text` quelques secondes. `undo` y ajoute « Annuler ».
    pub fn show(&self, text: &str, undo: bool) {
        self.fill(text, "ph-check-circle-symbolic", false);
        self.undo.set_visible(undo);

        let toast = self.clone();
        let timer = glib::timeout_add_local_once(Duration::from_secs(SECONDS), move || {
            toast.timer.replace(None);
            toast.root.set_visible(false);
        });
        self.timer.replace(Some(timer));
    }

    /// Dit qu'une action a été refusée : `text` nomme ce qui n'a pas été
    /// fait. `again` la refait, derrière « Réessayer » : à donner seulement
    /// si elle peut aboutir. Le message reste jusqu'à « Réessayer », la croix
    /// ou l'action suivante.
    pub fn refuse(&self, text: &str, again: Option<Again>) {
        self.fill(text, "ph-warning-circle-symbolic", true);
        self.retry.set_visible(again.is_some());
        self.close.set_visible(true);
        self.again.replace(again);
    }

    /// Une autre action part : le message d'une action refusée s'efface. Une
    /// confirmation, elle, reste le temps d'être lue.
    pub fn dismiss_refusal(&self) {
        if self.refusal.get() {
            self.hide();
        }
    }

    fn fill(&self, text: &str, icon: &str, refusal: bool) {
        if let Some(previous) = self.timer.take() {
            previous.remove();
        }
        self.again.replace(None);
        self.own_undo.replace(None);
        self.refusal.set(refusal);
        self.label.set_label(text);
        self.icon.set_icon_name(Some(icon));
        if refusal {
            self.root.add_css_class("failure");
        } else {
            self.root.remove_css_class("failure");
        }
        self.undo.set_visible(false);
        self.retry.set_visible(false);
        self.close.set_visible(false);
        self.root.set_visible(true);
        self.root
            .announce(text, gtk::AccessibleAnnouncementPriority::Medium);
    }

    pub fn hide(&self) {
        if let Some(timer) = self.timer.take() {
            timer.remove();
        }
        self.again.replace(None);
        self.own_undo.replace(None);
        self.refusal.set(false);
        self.root.set_visible(false);
    }
}

/// Ce qu'un test lit d'une confirmation.
#[cfg(test)]
impl Toast {
    pub fn is_shown(&self) -> bool {
        self.root.is_visible()
    }

    pub fn text(&self) -> glib::GString {
        self.label.label()
    }

    /// « Annuler » est proposé.
    pub fn offers_undo(&self) -> bool {
        self.root.is_visible() && self.undo.is_visible()
    }

    /// Fait comme un clic sur « Annuler ».
    pub fn undo(&self) {
        self.undo.emit_clicked();
    }

    /// Le message dit une action refusée.
    pub fn refuses(&self) -> bool {
        self.root.is_visible() && self.refusal.get()
    }

    /// « Réessayer » est proposé.
    pub fn offers_retry(&self) -> bool {
        self.root.is_visible() && self.retry.is_visible()
    }

    /// Fait comme un clic sur « Réessayer ».
    pub fn retry(&self) {
        self.retry.emit_clicked();
    }

    /// Fait comme un clic sur la croix.
    pub fn close(&self) {
        self.close.emit_clicked();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gtk::test]
    fn a_message_can_bring_its_own_undo() {
        crate::testing::init_widgets();
        let toast = Toast::new();
        let undone = Rc::new(RefCell::new(Vec::new()));
        let tell = |what: &'static str| {
            let undone = undone.clone();
            move || undone.borrow_mut().push(what)
        };
        toast.connect_undo(tell("page"));

        toast.show_undoable("Fichier retiré", tell("fichier"));
        assert!(toast.offers_undo());
        toast.undo();
        assert!(!toast.is_shown());

        // Le message suivant retrouve l'annulation de la page.
        toast.show_undoable("Fichier retiré", tell("fichier"));
        toast.show("Ticket terminé", true);
        toast.undo();
        assert_eq!(*undone.borrow(), ["fichier", "page"]);
    }

    #[gtk::test]
    fn a_refused_action_stays_until_retried_closed_or_followed() {
        crate::testing::init_widgets();
        let toast = Toast::new();
        let tries = Rc::new(Cell::new(0));
        let again: Rc<dyn Fn()> = Rc::new({
            let tries = tries.clone();
            move || tries.set(tries.get() + 1)
        });

        // Une confirmation ne propose ni « Réessayer » ni croix.
        toast.show("Ticket terminé", true);
        assert!(toast.offers_undo() && !toast.offers_retry() && !toast.refuses());
        // L'action suivante ne l'efface pas.
        toast.dismiss_refusal();
        assert!(toast.is_shown());

        // Une action refusée : « Réessayer » la refait et efface le message.
        toast.refuse("Le ticket n'a pas été terminé", Some(again.clone()));
        assert!(toast.refuses() && toast.offers_retry() && !toast.offers_undo());
        assert_eq!(toast.text(), "Le ticket n'a pas été terminé");
        toast.retry();
        assert_eq!(tries.get(), 1);
        assert!(!toast.is_shown());

        // La croix la ferme sans rien refaire.
        toast.refuse("Le ticket n'a pas été terminé", Some(again));
        toast.close();
        assert!(!toast.is_shown());
        assert_eq!(tries.get(), 1);

        // Un refus définitif ne propose pas « Réessayer », et part à
        // l'action suivante.
        toast.refuse("Le ticket n'a pas été terminé", None);
        assert!(toast.refuses() && !toast.offers_retry());
        toast.dismiss_refusal();
        assert!(!toast.is_shown());
    }
}
