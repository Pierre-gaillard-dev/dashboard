use std::cell::{OnceCell, RefCell};

use adw::prelude::*;
use gtk::glib;
use gtk::subclass::prelude::*;

use super::history::HistoryDialog;
use super::infos::InfosTab;
use super::tickets::TicketsTab;
use super::timeline::Timeline;
use crate::models::Project;
use crate::services::board::Board;
use crate::services::projects::Projects;

/// L'onglet sur lequel un projet s'ouvre.
const DEFAULT_TAB: &str = "tickets";
/// L'affichage sur lequel l'onglet Tickets s'ouvre.
const DEFAULT_VIEW: &str = "list";

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::ProjectPage)]
#[template(resource = "/dev/overkill/Dashboard/ui/project_page.ui")]
pub struct ProjectPage {
    /// Le nom du projet affiché.
    #[property(get, set)]
    title: RefCell<String>,
    /// L'onglet affiché : `infos`, `tickets` ou `diagrams`.
    #[property(get, set = Self::set_tab)]
    tab: RefCell<String>,
    /// L'affichage de l'onglet Tickets : `list` ou `timeline`, la frise des
    /// terminés.
    #[property(get, set = Self::set_view)]
    view: RefCell<String>,

    #[template_child]
    planet: TemplateChild<gtk::Box>,
    #[template_child]
    views: TemplateChild<gtk::Box>,
    #[template_child]
    history_button: TemplateChild<gtk::Button>,
    #[template_child]
    done_count: TemplateChild<gtk::Label>,
    #[template_child]
    tabs: TemplateChild<gtk::Stack>,
    #[template_child]
    infos: TemplateChild<InfosTab>,
    #[template_child]
    tickets: TemplateChild<TicketsTab>,
    #[template_child]
    timeline: TemplateChild<Timeline>,

    board: OnceCell<Board>,
    project: RefCell<Option<Project>>,
}

#[glib::object_subclass]
impl ObjectSubclass for ProjectPage {
    const NAME: &'static str = "OverkillProjectPage";
    type Type = super::ProjectPage;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        InfosTab::ensure_type();
        TicketsTab::ensure_type();
        Timeline::ensure_type();
        klass.bind_template();
        klass.set_css_name("project-page");
        klass.install_property_action("project.tab", "tab");
        klass.install_property_action("project.view", "view");
        klass.install_action("project.history", None, |page, _, _| {
            page.imp().show_history();
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for ProjectPage {
    fn constructed(&self) {
        self.parent_constructed();
        self.view.replace(DEFAULT_VIEW.to_owned());
        self.obj().set_tab(DEFAULT_TAB);
    }
}

impl WidgetImpl for ProjectPage {}
impl BoxImpl for ProjectPage {}

impl ProjectPage {
    pub(super) fn setup(&self, projects: &Projects, board: &Board) {
        self.board
            .set(board.clone())
            .expect("la page n'est configurée qu'une fois");
        self.tickets.setup(board);
        self.timeline.setup(board);
        self.infos.setup(projects);

        board.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |board| {
                imp.done_count
                    .set_label(&board.done().n_items().to_string());
            }
        ));
    }

    fn set_tab(&self, tab: String) {
        self.views.set_visible(tab == "tickets");
        self.history_button.set_visible(tab == "tickets");
        if tab == "infos" {
            self.infos.load();
        }
        self.tab.replace(tab);
        self.show_tab();
    }

    fn set_view(&self, view: String) {
        self.view.replace(view);
        self.show_tab();
    }

    /// Affiche l'onglet choisi. Celui des tickets a deux affichages.
    fn show_tab(&self) {
        let tab = self.tab.borrow();
        let shown = match (tab.as_str(), self.view.borrow().as_str()) {
            ("tickets", "timeline") => "timeline",
            (tab, _) => tab,
        };
        self.tabs.set_visible_child_name(shown);
    }

    pub(super) fn open(&self, project: &Project) {
        let obj = self.obj();
        let same = self
            .project
            .borrow()
            .as_ref()
            .is_some_and(|shown| shown.id() == project.id());
        if !same {
            self.tickets.reset();
            self.timeline.reset();
            self.infos.show(project);
            self.project.replace(Some(project.clone()));
        }
        obj.set_title(project.name());
        for color in ["blue", "copper", "teal"] {
            self.planet.remove_css_class(&format!("planet-{color}"));
        }
        self.planet
            .add_css_class(&format!("planet-{}", project.color()));
        obj.set_view(DEFAULT_VIEW);
        obj.set_tab(DEFAULT_TAB);

        // Rouvrir le même projet relit ses tickets.
        let board = self.board.get().expect("la page est configurée").clone();
        let id = project.id();
        glib::spawn_future_local(async move { board.open(&id).await });
    }

    pub(super) fn start_new_ticket(&self) {
        self.obj().set_view(DEFAULT_VIEW);
        self.obj().set_tab("tickets");
        self.tickets.start_adding();
    }

    fn show_history(&self) {
        let Some(board) = self.board.get() else {
            return;
        };
        HistoryDialog::new(board).present(Some(&*self.obj()));
    }
}
