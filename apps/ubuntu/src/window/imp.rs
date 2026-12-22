use std::cell::OnceCell;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::demo;
use crate::models::Project;
use crate::navigation::Route;
use crate::pages::placeholder::PlaceholderPage;
use crate::pages::settings::SettingsPage;
use crate::pages::tickets::TicketsPage;
use crate::shell::header::Header;
use crate::shell::sidebar::Sidebar;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/window.ui")]
pub struct Window {
    #[template_child]
    sidebar: TemplateChild<Sidebar>,
    #[template_child]
    header: TemplateChild<Header>,
    #[template_child]
    stack: TemplateChild<gtk::Stack>,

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
    /// Branche la fenêtre sur les préférences, les données et la navigation.
    /// Appelé une fois, juste après la création.
    pub(super) fn setup(&self, settings: &gio::Settings) {
        let obj = self.obj();
        self.settings
            .set(settings.clone())
            .expect("la fenêtre n'est configurée qu'une fois");

        obj.set_default_size(settings.int("window-width"), settings.int("window-height"));
        if settings.boolean("window-maximized") {
            obj.maximize();
        }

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
