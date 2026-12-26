use std::cell::{Cell, OnceCell, RefCell};
use std::time::Duration;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use super::step::{Act, Page, SUCCESS_HOLD_MS, Situation, Step, View, Visual};
use crate::services::session::{Session, SessionState};

const RESOURCES: &str = "/dev/overkill/Dashboard";

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::Onboarding)]
#[template(resource = "/dev/overkill/Dashboard/ui/onboarding.ui")]
pub struct Onboarding {
    /// `welcome` ou `sign-in` : la page montrée tant que personne n'est
    /// connecté. L'action `onboarding.page` la lit et l'écrit.
    #[property(get = Self::page, set = Self::set_page, type = String)]
    page: Cell<Page>,
    /// Vrai quand la session est ouverte : la fenêtre peut montrer l'app.
    #[property(get)]
    done: Cell<bool>,

    #[template_child]
    logo: TemplateChild<gtk::Image>,
    #[template_child]
    content: TemplateChild<gtk::Box>,
    #[template_child]
    illustration: TemplateChild<gtk::Picture>,
    #[template_child]
    big_logo: TemplateChild<gtk::Image>,
    #[template_child]
    spinner: TemplateChild<gtk::Box>,
    #[template_child]
    mark: TemplateChild<gtk::Box>,
    #[template_child]
    mark_icon: TemplateChild<gtk::Image>,
    #[template_child]
    title: TemplateChild<gtk::Label>,
    #[template_child]
    text: TemplateChild<gtk::Label>,
    #[template_child]
    google: TemplateChild<gtk::Button>,
    #[template_child]
    google_logo: TemplateChild<gtk::Image>,
    #[template_child]
    hint: TemplateChild<gtk::Label>,
    #[template_child]
    actions: TemplateChild<gtk::Box>,
    #[template_child]
    primary: TemplateChild<gtk::Button>,
    #[template_child]
    secondary: TemplateChild<gtk::Button>,
    #[template_child]
    ghost: TemplateChild<gtk::Button>,
    #[template_child]
    steps: TemplateChild<gtk::Box>,
    #[template_child]
    step_welcome: TemplateChild<gtk::Button>,
    #[template_child]
    step_sign_in: TemplateChild<gtk::Button>,

    session: OnceCell<Session>,
    settings: OnceCell<gio::Settings>,
    /// L'étape affichée.
    step: Cell<Option<Step>>,
    /// Le délai de « Connexion réussie », tant qu'il court.
    celebration: RefCell<Option<glib::SourceId>>,
    /// Laquelle des deux animations d'arrivée a servi en dernier.
    entered_a: Cell<bool>,
    /// Étape imposée par `OVERKILL_ONBOARDING` : la session n'est plus suivie.
    previewing: Cell<bool>,
}

#[glib::object_subclass]
impl ObjectSubclass for Onboarding {
    const NAME: &'static str = "OverkillOnboarding";
    type Type = super::Onboarding;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("onboarding");
        // Les points d'étape et « Commencer » changent de page par cette action.
        klass.install_property_action("onboarding.page", "page");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for Onboarding {
    fn constructed(&self) {
        self.parent_constructed();

        self.google_logo
            .set_paintable(Some(&svg("icons/google-g.svg")));

        // L'anneau du logo et les orbites changent de couleur avec le thème.
        let style = adw::StyleManager::default();
        self.sync_artwork(&style);
        style.connect_dark_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |style| imp.sync_artwork(style)
        ));
    }

    fn dispose(&self) {
        if let Some(celebration) = self.celebration.take() {
            celebration.remove();
        }
    }
}

impl WidgetImpl for Onboarding {}
impl BinImpl for Onboarding {}

impl Onboarding {
    pub(super) fn setup(&self, session: &Session, settings: &gio::Settings) {
        // La bienvenue ne s'affiche qu'au premier lancement.
        let page = if settings.boolean("welcome-seen") {
            Page::SignIn
        } else {
            Page::Welcome
        };
        self.page.set(page);
        self.settings
            .set(settings.clone())
            .expect("l'écran n'est branché qu'une fois");

        session.connect_notify_local(
            None,
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, _| imp.sync()
            ),
        );
        self.session
            .set(session.clone())
            .expect("l'écran n'est branché qu'une fois");
        self.sync();
    }

    #[cfg(debug_assertions)]
    pub(super) fn preview(&self, name: &str) -> bool {
        let Some(step) = Step::named(name) else {
            return false;
        };
        self.previewing.set(true);
        self.show(step);
        true
    }

    fn page(&self) -> String {
        self.page.get().name().to_owned()
    }

    fn set_page(&self, name: &str) {
        let Some(page) = Page::parse(name) else {
            return;
        };
        self.page.set(page);
        if page == Page::SignIn {
            self.remember_welcome();
        }
        self.sync();
    }

    fn remember_welcome(&self) {
        let Some(settings) = self.settings.get() else {
            return;
        };
        if let Err(error) = settings.set_boolean("welcome-seen", true) {
            glib::g_warning!("overkill", "bienvenue non enregistrée : {error}");
        }
    }

    /// Recalcule l'étape depuis la session et l'affiche si elle a changé.
    fn sync(&self) {
        let Some(session) = self.session.get() else {
            return;
        };
        if self.previewing.get() {
            return;
        }

        let signed_in = session.state() == SessionState::SignedIn;
        if !signed_in {
            self.stop_celebrating();
        } else if self.step.get().is_some_and(Step::is_interactive) {
            self.celebrate();
        }

        let step = Step::of(&Situation {
            state: session.state(),
            signing_in: session.signing_in(),
            failure: session.failure(),
            page: self.page.get(),
            celebrating: self.celebration.borrow().is_some(),
        });
        self.show(step);
    }

    /// Laisse « Connexion réussie » à l'écran un instant avant d'ouvrir l'app.
    fn celebrate(&self) {
        let hold = glib::timeout_add_local_once(
            Duration::from_millis(SUCCESS_HOLD_MS),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || {
                    imp.celebration.take();
                    imp.sync();
                }
            ),
        );
        if let Some(previous) = self.celebration.replace(Some(hold)) {
            previous.remove();
        }
    }

    fn stop_celebrating(&self) {
        if let Some(celebration) = self.celebration.take() {
            celebration.remove();
        }
    }

    fn show(&self, step: Step) {
        if self.step.replace(Some(step)) == Some(step) {
            return;
        }
        let obj = self.obj();

        // Une fois passé par la connexion, l'utilisateur n'y revient pas par la bienvenue.
        if matches!(step, Step::Waiting | Step::Failed(_)) && self.page.get() != Page::SignIn {
            self.page.set(Page::SignIn);
            self.remember_welcome();
            obj.notify_page();
        }

        let done = step == Step::Done;
        if let Some(view) = View::of(step) {
            self.render(&view);
            self.enter();
            self.focus_main_action();
            self.announce(&view);
        }
        if self.done.replace(done) != done {
            obj.notify_done();
        }
    }

    fn render(&self, view: &View) {
        self.illustration
            .set_visible(view.visual == Visual::Illustration);
        self.big_logo.set_visible(view.visual == Visual::Logo);
        self.spinner.set_visible(view.visual == Visual::Spinner);
        match view.visual {
            Visual::Trouble(icon) => {
                self.mark_icon.set_icon_name(Some(icon));
                self.mark.remove_css_class("success");
                self.mark.set_visible(true);
            }
            Visual::Success => {
                self.mark_icon.set_icon_name(Some("ph-check-symbolic"));
                self.mark.add_css_class("success");
                self.mark.set_visible(true);
            }
            _ => self.mark.set_visible(false),
        }

        self.title.set_label(view.title);
        if view.large {
            self.title.add_css_class("large");
        } else {
            self.title.remove_css_class("large");
        }
        self.text.set_label(view.text);
        self.text.set_visible(!view.text.is_empty());

        self.google.set_visible(view.google);
        self.hint.set_visible(view.google);
        self.act(&self.google, view.google.then_some(Act::Retry));

        let buttons = [
            (&*self.primary, view.primary),
            (&*self.secondary, view.secondary),
            (&*self.ghost, view.ghost),
        ];
        for (button, content) in buttons {
            button.set_visible(content.is_some());
            if let Some((label, _)) = content {
                button.set_label(label);
            }
            self.act(button, content.map(|(_, act)| act));
        }
        self.actions
            .set_visible(buttons.iter().any(|(_, content)| content.is_some()));

        self.steps.set_visible(view.steps);
        for (dot, page) in [
            (&*self.step_welcome, Page::Welcome),
            (&*self.step_sign_in, Page::SignIn),
        ] {
            if self.page.get() == page {
                dot.add_css_class("current");
            } else {
                dot.remove_css_class("current");
            }
        }
    }

    /// Relie un bouton à l'action qu'il déclenche. L'action dit elle-même si
    /// elle est disponible : le bouton se grise tout seul.
    fn act(&self, button: &gtk::Button, act: Option<Act>) {
        let restoring = self
            .session
            .get()
            .is_some_and(|session| session.state() == SessionState::Unknown);
        let (name, target) = match act {
            // Une étape imposée pour l'aperçu n'agit pas sur la vraie session.
            _ if self.previewing.get() => (None, None),
            None => (None, None),
            Some(Act::ShowSignIn) => (Some("onboarding.page"), Some(Page::SignIn.name())),
            Some(Act::Retry) if restoring => (Some("app.restore-session"), None),
            Some(Act::Retry) => (Some("app.sign-in"), None),
            Some(Act::ReopenPage) => (Some("app.reopen-sign-in-page"), None),
            Some(Act::CancelSignIn) => (Some("app.cancel-sign-in"), None),
            Some(Act::DismissFailure) => (Some("app.dismiss-session-failure"), None),
        };
        // L'ancienne action est retirée d'abord : elle n'accepte pas forcément
        // la nouvelle cible.
        button.set_action_name(None);
        button.set_action_target_value(target.map(|target| target.to_variant()).as_ref());
        button.set_action_name(name);
    }

    /// Donne le focus au bouton principal de l'étape : celui qui l'avait a pu
    /// disparaître, et Entrée doit suffire à avancer.
    fn focus_main_action(&self) {
        let main = [&*self.google, &*self.primary, &*self.secondary]
            .into_iter()
            .find(|button| button.is_visible());
        if let Some(button) = main {
            button.grab_focus();
        }
    }

    /// Rejoue l'animation d'arrivée du contenu.
    fn enter(&self) {
        let (old, new) = if self.entered_a.replace(!self.entered_a.get()) {
            ("enter-a", "enter-b")
        } else {
            ("enter-b", "enter-a")
        };
        self.content.remove_css_class(old);
        self.content.add_css_class(new);
    }

    /// Dit l'étape à un lecteur d'écran : rien d'autre ne lui signale le changement.
    fn announce(&self, view: &View) {
        let message = if view.text.is_empty() {
            view.title.to_owned()
        } else {
            format!("{}. {}", view.title, view.text)
        };
        let priority = if view.alert {
            gtk::AccessibleAnnouncementPriority::High
        } else {
            gtk::AccessibleAnnouncementPriority::Medium
        };
        self.obj().announce(&message, priority);
    }

    fn sync_artwork(&self, style: &adw::StyleManager) {
        let (logo, illustration) = if style.is_dark() {
            (
                "icons/overkill-mark-nuit.svg",
                "illustrations/systeme-solaire-nuit.svg",
            )
        } else {
            (
                "icons/overkill-mark.svg",
                "illustrations/systeme-solaire.svg",
            )
        };
        let logo = svg(logo);
        self.logo.set_paintable(Some(&logo));
        self.big_logo.set_paintable(Some(&logo));
        self.illustration.set_paintable(Some(&svg(illustration)));
    }
}

/// Un SVG embarqué, dessiné net à n'importe quelle taille.
fn svg(path: &str) -> gtk::Svg {
    gtk::Svg::from_resource(&format!("{RESOURCES}/{path}"))
}

/// L'écran piloté par une vraie session, branchée sur un faux serveur. Ces
/// tests créent des widgets : il leur faut un écran.
#[cfg(test)]
mod tests {
    use std::rc::Rc;
    use std::sync::Once;
    use std::time::Instant;

    use super::*;
    use crate::services::session::SessionFailure;
    use crate::services::session::tests::{
        MemoryStore, consenting_browser, on_gtk_loop, prepare, refusing_server, server, session,
    };
    use crate::settings;

    fn screen(session: &Session, settings: &gio::Settings) -> super::super::Onboarding {
        static RESOURCES: Once = Once::new();
        adw::init().expect("un écran est disponible");
        RESOURCES.call_once(|| {
            gio::resources_register_include!("overkill.gresource")
                .expect("les ressources sont lisibles");
        });
        let screen: super::super::Onboarding = glib::Object::new();
        screen.setup(session, settings);
        screen
    }

    fn step(screen: &super::super::Onboarding) -> Step {
        screen.imp().step.get().expect("une étape est affichée")
    }

    #[gtk::test]
    fn a_first_sign_in_goes_from_the_welcome_to_the_app() {
        let api = prepare(server());
        on_gtk_loop(async {
            let session = session(api.uri(), MemoryStore::default(), consenting_browser());
            let settings = settings::in_memory();
            let screen = screen(&session, &settings);
            let imp = screen.imp();
            assert_eq!(step(&screen), Step::Starting);

            session.restore().await;
            assert_eq!(step(&screen), Step::Welcome);
            assert_eq!(imp.title.label(), "Bienvenue dans Overkill");
            assert!(imp.steps.is_visible());
            assert!(!imp.google.is_visible());

            // « Commencer » et le second point passent par cette action.
            WidgetExt::activate_action(&screen, "onboarding.page", Some(&"sign-in".to_variant()))
                .expect("l'action de page existe");
            assert_eq!(step(&screen), Step::SignIn);
            assert!(settings.boolean("welcome-seen"));
            assert!(imp.google.is_visible());
            assert_eq!(imp.google.action_name().as_deref(), Some("app.sign-in"));

            let seen = Rc::new(RefCell::new(Vec::new()));
            session.connect_signing_in_notify(glib::clone!(
                #[weak]
                screen,
                #[strong]
                seen,
                move |_| seen.borrow_mut().push(step(&screen))
            ));
            let started = Instant::now();
            session.sign_in().await;
            assert_eq!(seen.borrow().first(), Some(&Step::Waiting));
            assert_eq!(step(&screen), Step::Succeeded);
            assert_eq!(imp.title.label(), "Connexion réussie");
            assert!(!screen.done());

            while !screen.done() {
                assert!(
                    started.elapsed() < Duration::from_secs(6),
                    "l'app ne s'ouvre pas"
                );
                glib::timeout_future(Duration::from_millis(50)).await;
            }
            assert_eq!(step(&screen), Step::Done);
            assert!(started.elapsed() >= Duration::from_millis(SUCCESS_HOLD_MS));
        });
    }

    #[gtk::test]
    fn a_restored_session_opens_the_app_at_once() {
        let api = prepare(server());
        on_gtk_loop(async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            let screen = screen(&session, &settings::in_memory());

            session.restore().await;
            assert_eq!(step(&screen), Step::Done);
            assert!(screen.done());
        });
    }

    #[gtk::test]
    fn an_expired_session_asks_to_sign_in_again_without_the_welcome() {
        let api = prepare(refusing_server());
        on_gtk_loop(async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            let screen = screen(&session, &settings::in_memory());
            let imp = screen.imp();

            session.restore().await;
            assert_eq!(step(&screen), Step::Failed(SessionFailure::Expired));
            assert_eq!(imp.title.label(), "Session expirée");
            assert!(imp.google.is_visible());
            assert!(!imp.steps.is_visible());
            assert_eq!(screen.page(), "sign-in");
        });
    }

    #[gtk::test]
    fn an_unreachable_api_at_startup_offers_to_check_again() {
        on_gtk_loop(async {
            let session = session(
                "http://127.0.0.1:9".to_owned(),
                MemoryStore::holding("renouv-1"),
                None,
            );
            let screen = screen(&session, &settings::in_memory());
            let imp = screen.imp();

            session.restore().await;
            assert_eq!(step(&screen), Step::Failed(SessionFailure::Unreachable));
            assert_eq!(
                imp.primary.action_name().as_deref(),
                Some("app.restore-session")
            );
            assert_eq!(
                imp.ghost.action_name().as_deref(),
                Some("app.dismiss-session-failure")
            );

            // « Annuler » renonce à la session enregistrée : place à la connexion.
            session.dismiss_failure();
            assert_eq!(step(&screen), Step::SignIn);
            assert_eq!(imp.google.action_name().as_deref(), Some("app.sign-in"));
        });
    }
}
