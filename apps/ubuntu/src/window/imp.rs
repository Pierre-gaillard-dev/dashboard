use std::cell::OnceCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gdk, gio, glib, graphene};

use crate::application::Application;
use crate::demo;
use crate::models::Project;
use crate::navigation::Route;
use crate::pages::onboarding::Onboarding;
use crate::pages::placeholder::PlaceholderPage;
use crate::pages::settings::SettingsPage;
use crate::pages::tickets::TicketsPage;
use crate::shell::header::Header;
use crate::shell::sidebar::Sidebar;
use crate::tokens;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/window.ui")]
pub struct Window {
    #[template_child]
    root: TemplateChild<gtk::Stack>,
    #[template_child]
    onboarding: TemplateChild<Onboarding>,
    #[template_child]
    sidebar: TemplateChild<Sidebar>,
    #[template_child]
    header: TemplateChild<Header>,
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    theme_veil: TemplateChild<gtk::Picture>,
    theme_fade: OnceCell<adw::TimedAnimation>,

    settings: OnceCell<gio::Settings>,
    projects: OnceCell<gio::ListStore>,
    /// La page partagée par tous les projets.
    project_page: OnceCell<PlaceholderPage>,
}

#[glib::object_subclass]
impl ObjectSubclass for Window {
    const NAME: &'static str = "OverkillWindow";
    type Type = super::Window;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        // Les widgets cités par le gabarit doivent être enregistrés avant lui.
        Onboarding::ensure_type();
        Sidebar::ensure_type();
        Header::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for Window {}
impl WidgetImpl for Window {}

impl WindowImpl for Window {
    fn close_request(&self) -> glib::Propagation {
        self.save_size();
        self.parent_close_request()
    }
}

impl ApplicationWindowImpl for Window {}
impl AdwApplicationWindowImpl for Window {}

impl Window {
    /// Branche la fenêtre sur les préférences, la session, les données et la
    /// navigation. Appelé une fois, juste après la création.
    pub(super) fn setup(&self, app: &Application) {
        let obj = self.obj();
        let settings = app.settings();
        self.settings
            .set(settings.clone())
            .expect("la fenêtre n'est configurée qu'une fois");

        obj.set_default_size(settings.int("window-width"), settings.int("window-height"));
        if settings.boolean("window-maximized") {
            obj.maximize();
        }

        // L'app ne se montre qu'une fois la session ouverte.
        self.onboarding.setup(app.session(), settings);
        self.onboarding.connect_done_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.show_root(true)
        ));
        self.show_root(false);

        self.add_pages();

        let projects = gio::ListStore::new::<Project>();
        projects.extend_from_slice(&demo::projects());
        self.sidebar.bind_projects(&projects);
        self.sidebar.set_account_name(demo::ACCOUNT_NAME);
        self.projects
            .set(projects)
            .expect("la fenêtre n'est configurée qu'une fois");

        // Chaque préférence de la coque pilote une propriété de la barre
        // latérale et s'expose en action `win.<clé>`.
        for (key, property) in [
            ("sidebar-collapsed", "collapsed"),
            ("projects-expanded", "projects-expanded"),
        ] {
            settings.bind(key, &*self.sidebar, property).build();
            obj.add_action(&settings.create_action(key));
        }

        let navigate = gio::SimpleAction::new_stateful(
            "navigate",
            Some(glib::VariantTy::STRING),
            &Route::DEFAULT.path().to_variant(),
        );
        navigate.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |action, target| {
                let Some(route) = target.and_then(|t| t.str()).and_then(Route::parse) else {
                    return;
                };
                if imp.show(&route) {
                    action.set_state(&route.path().to_variant());
                }
            }
        ));
        obj.add_action(&navigate);
        self.show(&Route::DEFAULT);
    }

    /// Une page par route. Tant qu'un écran n'est pas construit, une page
    /// d'attente tient sa place : la remplacer ici suffira.
    fn add_pages(&self) {
        let waiting = |route: Route, description: &str| {
            let page = PlaceholderPage::new("Overkill", route.title(), description);
            self.stack.add_named(&page, Some(route.page()));
        };

        waiting(
            Route::Home,
            "Vue d'ensemble des projets et des tickets en cours.",
        );
        self.stack.add_named(
            &glib::Object::new::<TicketsPage>(),
            Some(Route::Tickets.page()),
        );
        waiting(Route::Activity, "Ce qui a changé récemment.");
        waiting(
            Route::Diagrams,
            "Schémas de base de données et diagrammes libres.",
        );
        waiting(Route::Portfolio, "Projets publiés sur le portfolio.");
        self.stack
            .add_named(&SettingsPage::default(), Some(Route::Settings.page()));

        let project_page =
            PlaceholderPage::new("Projet", "", "Tickets, contenu et diagrammes du projet.");
        self.stack.add_named(&project_page, Some("project"));
        self.project_page
            .set(project_page)
            .expect("les pages ne sont ajoutées qu'une fois");
    }

    /// Montre l'app si la session est ouverte, sinon la bienvenue et la connexion.
    fn show_root(&self, animated: bool) {
        let name = if self.onboarding.done() {
            "app"
        } else {
            "onboarding"
        };
        let transition = if animated {
            gtk::StackTransitionType::Crossfade
        } else {
            gtk::StackTransitionType::None
        };
        self.root.set_visible_child_full(name, transition);
    }

    /// Fige la bienvenue et la connexion sur une étape (`OVERKILL_ONBOARDING`).
    #[cfg(debug_assertions)]
    pub(super) fn preview_onboarding(&self, step: &str) -> bool {
        self.onboarding.preview(step)
    }

    /// Affiche une route. Renvoie `false` si elle désigne un projet inconnu.
    fn show(&self, route: &Route) -> bool {
        let title = match route {
            Route::Project(id) => {
                let Some(project) = self.project(id) else {
                    return false;
                };
                if let Some(page) = self.project_page.get() {
                    page.set_title(project.name());
                }
                project.name()
            }
            fixed => fixed.title().to_owned(),
        };

        self.stack.set_visible_child_name(route.page());
        self.header.set_page_title(title);
        self.sidebar.set_route(route.path());
        true
    }

    /// Rend la fenêtre telle qu'elle est dans une image, pose cette image
    /// par-dessus le contenu et la fait disparaître en fondu.
    pub(super) fn fade_from_current_look(&self) {
        let obj = self.obj();
        let (width, height) = (obj.width(), obj.height());
        let (Some(renderer), Some(surface)) = (obj.renderer(), obj.surface()) else {
            return;
        };
        if !obj.is_mapped() || width == 0 || height == 0 {
            return;
        }
        // « Réduire les animations » : le thème change d'un coup.
        if !obj.settings().is_gtk_enable_animations() {
            return;
        }

        // Rendue à la densité de l'écran, pour rester nette pendant le fondu.
        let scale = surface.scale() as f32;
        let snapshot = gtk::Snapshot::new();
        snapshot.scale(scale, scale);
        gtk::WidgetPaintable::new(Some(&*obj)).snapshot(&snapshot, width.into(), height.into());
        let Some(node) = snapshot.to_node() else {
            return;
        };
        let bounds = graphene::Rect::new(0.0, 0.0, width as f32 * scale, height as f32 * scale);
        let image = renderer.render_texture(&node, Some(&bounds));

        self.theme_veil.set_paintable(Some(&image));
        self.theme_veil.set_opacity(1.0);
        self.theme_veil.set_visible(true);

        // Un changement pendant un fondu repart de l'image du moment, voile compris.
        let fade = self.theme_fade.get_or_init(|| self.new_theme_fade());
        fade.reset();
        fade.play();
    }

    fn new_theme_fade(&self) -> adw::TimedAnimation {
        let veil = &*self.theme_veil;
        let fade = adw::TimedAnimation::builder()
            .widget(veil)
            .value_from(1.0)
            .value_to(0.0)
            .duration(tokens::DURATION_THEME_MS)
            .easing(adw::Easing::EaseInOutSine)
            .target(&adw::PropertyAnimationTarget::new(veil, "opacity"))
            .build();
        fade.connect_done(glib::clone!(
            #[weak]
            veil,
            move |_| {
                veil.set_visible(false);
                veil.set_paintable(gdk::Paintable::NONE);
            }
        ));
        fade
    }

    fn project(&self, id: &str) -> Option<Project> {
        self.projects
            .get()?
            .iter::<Project>()
            .flatten()
            .find(|project| project.id() == id)
    }

    fn save_size(&self) {
        let Some(settings) = self.settings.get() else {
            return;
        };
        let obj = self.obj();
        let saved = settings
            .set_boolean("window-maximized", obj.is_maximized())
            .and_then(|()| settings.set_int("window-width", obj.default_width()))
            .and_then(|()| settings.set_int("window-height", obj.default_height()));
        if let Err(error) = saved {
            glib::g_warning!("overkill", "taille de la fenêtre non enregistrée : {error}");
        }
    }
}
