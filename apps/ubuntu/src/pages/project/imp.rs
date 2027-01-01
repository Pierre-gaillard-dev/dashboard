use std::cell::{OnceCell, RefCell};

use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib};

use super::delete::DeleteProjectDialog;
use super::history::HistoryDialog;
use super::infos::InfosTab;
use super::tickets::TicketsTab;
use super::timeline::Timeline;
use crate::dates;
use crate::models::Project;
use crate::pages::attempt::{attempt, refuse};
use crate::services::board::{Board, LoadState};
use crate::services::projects::Projects;
use crate::ui;

/// L'onglet sur lequel un projet s'ouvre.
const DEFAULT_TAB: &str = "tickets";
/// L'affichage sur lequel l'onglet Tickets s'ouvre.
const DEFAULT_VIEW: &str = "list";
/// Ce que dit le toast quand l'API refuse une action.
const DELETE_REFUSED: &str = "Le projet n'a pas été supprimé";
const COLOR_REFUSED: &str = "La couleur n'a pas été enregistrée";

/// Ce qui suit l'ouverture d'un ticket : son projet, puis le ticket.
type TicketOpened = Box<dyn Fn(&str, &str)>;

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
    color_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    pub(super) colors: TemplateChild<ui::Planets>,
    #[template_child]
    name_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    name_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    more_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    views: TemplateChild<gtk::Box>,
    #[template_child]
    history_button: TemplateChild<gtk::Button>,
    #[template_child]
    done_count: TemplateChild<gtk::Label>,
    #[template_child]
    body: TemplateChild<gtk::Overlay>,
    #[template_child]
    tabs: TemplateChild<gtk::Stack>,
    #[template_child]
    infos: TemplateChild<InfosTab>,
    #[template_child]
    tickets: TemplateChild<TicketsTab>,
    #[template_child]
    timeline: TemplateChild<Timeline>,

    projects: OnceCell<Projects>,
    board: OnceCell<Board>,
    project: RefCell<Option<Project>>,
    toast: ui::Toast,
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
        ui::Planets::ensure_type();
        klass.bind_template();
        klass.set_css_name("project-page");
        klass.install_property_action("project.tab", "tab");
        klass.install_property_action("project.view", "view");
        klass.install_action("project.history", None, |page, _, _| {
            page.imp().show_history();
        });
        klass.install_action("project.rename", None, |page, _, _| {
            page.imp().edit_name();
        });
        klass.install_action("project.delete", None, |page, _, _| {
            page.imp().confirm_delete();
        });
        klass.install_action("project.manage-features", None, |page, _, _| {
            page.set_tab("infos");
            page.imp().infos.manage_features();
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
        self.body.add_overlay(self.toast.widget());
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
        self.projects
            .set(projects.clone())
            .expect("la page n'est configurée qu'une fois");
        self.tickets.setup(board);
        self.timeline.setup(board);
        self.infos.setup(projects, board);
        self.setup_name_entry();
        self.setup_color(projects);
        // Une action refusée s'efface quand la suivante part.
        let toast = self.toast.clone();
        projects
            .link()
            .connect_called(move || toast.dismiss_refusal());

        // « Terminés 7 » : le nombre attend que les tickets soient lus.
        board.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |board| imp.count_done(board)
        ));
        board.connect_state_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |board| imp.count_done(board)
        ));
    }

    fn count_done(&self, board: &Board) {
        let count = match board.state() {
            LoadState::Ready => board.done().n_items().to_string(),
            _ => String::new(),
        };
        self.done_count.set_label(&count);
    }

    /* ───────────── Nom modifié sur place ───────────── */

    fn edit_name(&self) {
        self.name_entry.set_text(&self.obj().title());
        self.name_stack.set_visible_child_name("edit");
        self.name_entry.grab_focus();
    }

    fn close_name(&self) {
        self.name_stack.set_visible_child_name("read");
    }

    /// Entrée valide, Échap annule, quitter le champ aussi. Un nom vide ou
    /// refusé laisse le champ ouvert.
    fn setup_name_entry(&self) {
        let entry = &*self.name_entry;
        entry.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.save_name()
        ));
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    imp.close_name();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        ));
        entry.add_controller(keys);
        let focus = gtk::EventControllerFocus::new();
        focus.connect_leave(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                // Pendant l'enregistrement, le champ est grisé et perd le focus.
                if imp.name_entry.is_sensitive() {
                    imp.close_name();
                }
            }
        ));
        entry.add_controller(focus);
    }

    fn save_name(&self) {
        let (Some(projects), Some(project)) =
            (self.projects.get().cloned(), self.project.borrow().clone())
        else {
            return;
        };
        let name = self.name_entry.text().trim().to_owned();
        if name.is_empty() {
            return;
        }
        if name == project.name() {
            self.close_name();
            return;
        }
        self.name_entry.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let renamed = projects.rename(&project.id(), &name).await;
                imp.name_entry.set_sensitive(true);
                let shown = imp
                    .project
                    .borrow()
                    .as_ref()
                    .is_some_and(|shown| shown.id() == project.id());
                if !shown {
                    return;
                }
                if renamed {
                    imp.obj().set_title(name);
                    imp.close_name();
                } else if imp.name_stack.visible_child_name().as_deref() == Some("edit") {
                    imp.name_entry.grab_focus();
                }
            }
        ));
    }

    /* ───────────── Suppression du projet ───────────── */

    /// Compte ce qui part avec le projet, puis demande son nom pour
    /// confirmer.
    fn confirm_delete(&self) {
        let (Some(projects), Some(project)) =
            (self.projects.get().cloned(), self.project.borrow().clone())
        else {
            return;
        };
        self.more_button.popdown();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let Some(contents) = projects.contents(&project.id()).await else {
                    let again = glib::clone!(
                        #[weak]
                        imp,
                        move || imp.confirm_delete()
                    );
                    refuse(&projects.link(), &imp.toast, DELETE_REFUSED, again);
                    return;
                };
                // Un autre projet a pu s'ouvrir pendant le compte.
                if imp.project.borrow().as_ref() != Some(&project) {
                    return;
                }
                let dialog = DeleteProjectDialog::new(&project.name(), &project.color(), contents);
                dialog.connect_confirmed(glib::clone!(
                    #[weak]
                    imp,
                    #[strong]
                    project,
                    move || imp.delete(project.id())
                ));
                dialog.present(Some(&*imp.obj()));
            }
        ));
    }

    /// Supprime le projet, puis revient à la liste des projets : c'est elle
    /// qui le dit, et qui offre d'annuler.
    pub(super) fn delete(&self, id: String) {
        let Some(projects) = self.projects.get().cloned() else {
            return;
        };
        attempt(
            &projects.link(),
            &self.toast,
            DELETE_REFUSED,
            glib::clone!(
                #[strong]
                projects,
                move || {
                    let (projects, id) = (projects.clone(), id.clone());
                    async move { projects.delete(&id).await }
                }
            ),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |deleted| {
                    if deleted {
                        imp.project.replace(None);
                        imp.obj()
                            .activate_action("win.navigate", Some(&"projects".to_variant()))
                            .ok();
                    }
                }
            ),
        );
    }

    fn set_tab(&self, tab: String) {
        self.views.set_visible(tab == "tickets");
        self.history_button.set_visible(tab == "tickets");
        self.more_button.set_visible(tab == "infos");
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

    /// Le choix de la couleur, sous la planète du titre : un clic sur une
    /// planète l'enregistre aussitôt, et le panneau reste ouvert.
    fn setup_color(&self, projects: &Projects) {
        self.colors.connect_picked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |color| imp.set_color(color)
        ));
        // La couleur change ici, ou revient si l'API l'a refusée.
        projects.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.paint()
        ));
    }

    /// Met la planète du titre et les planètes à choisir à la couleur du
    /// projet.
    fn paint(&self) {
        let (Some(projects), Some(project)) = (self.projects.get(), self.project.borrow().clone())
        else {
            return;
        };
        ui::tint(&*self.planet, "planet", &project.color());
        self.colors
            .show(&projects.colors(Some(&project.id())), &project.color());
    }

    fn set_color(&self, color: &str) {
        let (Some(projects), Some(project)) =
            (self.projects.get().cloned(), self.project.borrow().clone())
        else {
            return;
        };
        let color = color.to_owned();
        attempt(
            &projects.link(),
            &self.toast,
            COLOR_REFUSED,
            glib::clone!(
                #[strong]
                projects,
                move || {
                    let (projects, id, color) = (projects.clone(), project.id(), color.clone());
                    async move { projects.set_color(&id, &color).await }
                }
            ),
            |_| {},
        );
    }

    pub(super) fn open(&self, project: &Project) {
        let obj = self.obj();
        let same = self
            .project
            .borrow()
            .as_ref()
            .is_some_and(|shown| shown.id() == project.id());
        self.close_name();
        if !same {
            self.tickets.reset();
            self.timeline.reset();
            self.infos.show(project);
            self.project.replace(Some(project.clone()));
        }
        obj.set_title(project.name());
        self.color_button.popdown();
        self.paint();
        obj.set_view(DEFAULT_VIEW);
        // Un projet terminé s'ouvre sur sa fiche : il n'a plus de ticket à
        // faire avancer.
        obj.set_tab(if project.finished(dates::today()) {
            "infos"
        } else {
            DEFAULT_TAB
        });

        // Rouvrir le même projet relit ses tickets.
        let board = self.board.get().expect("la page est configurée").clone();
        let id = project.id();
        glib::spawn_future_local(async move { board.open(&id).await });
    }

    /// Relit les tickets du projet affiché, et sa fiche si elle est montrée
    /// sans avoir pu être lue.
    pub(super) fn reread(&self) {
        if self.project.borrow().is_none() {
            return;
        }
        let board = self.board.get().expect("la page est configurée").clone();
        glib::spawn_future_local(async move { board.reread().await });
        if *self.tab.borrow() == "infos" {
            self.infos.load();
        }
    }

    pub(super) fn forget(&self) {
        self.project.replace(None);
        self.infos.forget();
        if let Some(board) = self.board.get() {
            board.forget();
        }
    }

    pub(super) fn want_ticket(&self, ticket: &str) {
        self.obj().set_tab("tickets");
        self.tickets.want(ticket);
    }

    pub(super) fn start_new_ticket(&self) {
        self.obj().set_view(DEFAULT_VIEW);
        self.obj().set_tab("tickets");
        self.tickets.start_adding();
    }

    /// Montre un ticket terminé sur la frise, à la période de son dernier
    /// jour, ouvert dans le panneau. Sans date de fin, la frise ne le montre
    /// pas : la fenêtre « Terminés et archivés » s'ouvre sur son titre.
    pub(super) fn show_finished(
        &self,
        title: &str,
        ended: Option<chrono::NaiveDate>,
        unfolded: Option<&str>,
        opened: &str,
    ) {
        let obj = self.obj();
        obj.set_tab("tickets");
        match ended {
            Some(ended) => {
                obj.set_view("timeline");
                self.timeline.show_day(ended, unfolded, Some(opened));
            }
            None => self.show_in_history("done", title),
        }
    }

    /// Ouvre « Terminés et archivés » sur un ticket, par son titre.
    pub(super) fn show_in_history(&self, tab: &str, title: &str) {
        let Some(board) = self.board.get() else {
            return;
        };
        self.obj().set_tab("tickets");
        HistoryDialog::on(board, tab, title).present(Some(&*self.obj()));
    }

    pub(super) fn create_ticket(&self, title: &str) {
        self.obj().set_view(DEFAULT_VIEW);
        self.obj().set_tab("tickets");
        self.tickets.create(title);
    }

    /// Un ticket ouvert dans le détail ou dans le panneau de la frise.
    pub(super) fn connect_ticket_opened(&self, run: TicketOpened) {
        let page = self.obj().downgrade();
        let opened = std::rc::Rc::new(move |ticket: &str| {
            let project = page
                .upgrade()
                .and_then(|page| page.imp().project.borrow().as_ref().map(Project::id));
            if let Some(project) = project {
                run(&project, ticket);
            }
        });
        self.tickets.connect_opened({
            let opened = opened.clone();
            move |ticket| opened(ticket)
        });
        self.timeline.connect_opened(move |ticket| opened(ticket));
    }

    fn show_history(&self) {
        let Some(board) = self.board.get() else {
            return;
        };
        HistoryDialog::new(board).present(Some(&*self.obj()));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};
    use wiremock::matchers::{method, path, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::{PROJECT, labels, statuses, tickets};
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    /// Le projet « Overkill », dont l'anglais a gardé un autre titre.
    fn project() -> Value {
        json!({
            "id": PROJECT,
            "color": "blue",
            "coverUrl": null,
            "githubUrl": null,
            "prodUrl": null,
            "isPublic": false,
            "isFeatured": false,
            "position": 0,
            "startDate": null,
            "endDate": null,
            "stackIds": [],
            "translations": [
                { "languageCode": "de", "slug": "overkill", "title": "Overkill", "metaTitle": null, "metaDescription": null },
                { "languageCode": "en", "slug": "the-dashboard", "title": "The dashboard", "metaTitle": null, "metaDescription": null },
                { "languageCode": "fr", "slug": "overkill", "title": "Overkill", "metaTitle": "Un titre", "metaDescription": null },
            ],
            "createdAt": "2026-01-01T00:00:00.000Z",
            "updatedAt": "2026-01-01T00:00:00.000Z",
            "blocs": [],
        })
    }

    /// Un faux serveur avec ce projet et ces tickets.
    async fn project_server(tickets: Value) -> MockServer {
        let api = server().await;
        for (route, body) in [
            ("/v1/statuses".to_owned(), statuses()),
            ("/v1/stacks".to_owned(), json!([])),
            ("/v1/projects".to_owned(), json!([project()])),
            (format!("/v1/projects/{PROJECT}"), project()),
            (format!("/v1/projects/{PROJECT}/labels"), labels()),
            (format!("/v1/projects/{PROJECT}/tickets"), tickets),
        ] {
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(&api)
                .await;
        }
        Mock::given(method("PUT"))
            .and(path_regex("^/v1/projects/[^/]+/translations/[a-z]+$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(project()))
            .mount(&api)
            .await;
        Mock::given(method("DELETE"))
            .and(path(format!("/v1/projects/{PROJECT}")))
            .respond_with(ResponseTemplate::new(204))
            .mount(&api)
            .await;
        api
    }

    async fn until(done: impl AsyncFn() -> bool) {
        for _ in 0..200 {
            if done().await {
                return;
            }
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        panic!("l'attente a expiré");
    }

    /// La page du projet ouvert, ses tickets lus.
    async fn page(api: &MockServer) -> (super::super::ProjectPage, Projects) {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let projects = Projects::new(&session);
        projects.load().await;
        let board = Board::new(&session);
        let page = super::super::ProjectPage::new(&projects, &board);
        let project = projects.find(PROJECT).expect("le projet est dans la liste");
        page.imp().count_done(&board);
        assert!(page.imp().done_count.label().is_empty());
        page.open(&project);
        until(async || board.project().as_deref() == Some(PROJECT)).await;
        // « Terminés » attend la lecture pour dire son nombre.
        until(async || !page.imp().done_count.label().is_empty()).await;
        (page, projects)
    }

    async fn sent(api: &MockServer, verb: &str) -> Vec<(String, Value)> {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.method.as_str() == verb)
            .filter(|request| request.url.path().starts_with("/v1/projects"))
            .map(|request| {
                let path = request.url.path().to_owned();
                (path, request.body_json().unwrap_or(Value::Null))
            })
            .collect()
    }

    #[gtk::test]
    fn a_picked_color_is_saved_at_once() {
        let api = prepare(async {
            let api = project_server(tickets()).await;
            Mock::given(method("PATCH"))
                .and(path(format!("/v1/projects/{PROJECT}")))
                .respond_with(ResponseTemplate::new(200).set_body_json(project()))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            let project = projects.find(PROJECT).expect("le projet est dans la liste");
            assert!(imp.planet.has_css_class("planet-blue"));
            assert_eq!(imp.colors.selected().as_deref(), Some("blue"));
            // Le projet ouvert ne se cite pas lui-même.
            assert_eq!(imp.colors.hint("blue").as_deref(), Some("Bleu"));

            imp.colors.pick("olive");
            until(async || project.color() == "olive").await;
            assert!(imp.planet.has_css_class("planet-olive"));
            assert!(!imp.planet.has_css_class("planet-blue"));
            until(async || !sent(&api, "PATCH").await.is_empty()).await;
            assert_eq!(
                sent(&api, "PATCH").await,
                [(
                    format!("/v1/projects/{PROJECT}"),
                    json!({ "color": "olive" })
                )]
            );
            assert_eq!(imp.colors.selected().as_deref(), Some("olive"));
        });
    }

    #[gtk::test]
    fn a_refused_color_comes_back() {
        // Ce serveur ne sait pas modifier un projet.
        let api = prepare(project_server(tickets()));
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            let project = projects.find(PROJECT).expect("le projet est dans la liste");

            imp.colors.pick("grey");
            // Un toast dit le refus, et le projet retrouve sa couleur.
            until(async || imp.toast.widget().is_visible()).await;
            assert_eq!(sent(&api, "PATCH").await.len(), 1);
            assert_eq!(project.color(), "blue");
            assert!(imp.planet.has_css_class("planet-blue"));
            assert_eq!(imp.colors.selected().as_deref(), Some("blue"));
        });
    }

    #[gtk::test]
    fn a_finished_project_opens_on_its_sheet() {
        let api = prepare(project_server(tickets()));
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let project = projects.find(PROJECT).expect("le projet est dans la liste");
            assert_eq!(page.tab(), "tickets");

            // Sa date de fin est passée : il n'a plus de ticket à faire avancer.
            let yesterday = crate::dates::today().pred_opt().expect("un jour avant");
            project.update_span(|span| span.ended = Some(yesterday));
            page.open(&project);
            assert_eq!(page.tab(), "infos");

            // La date de fin retirée, il est de nouveau en cours.
            project.update_span(|span| span.ended = None);
            page.open(&project);
            assert_eq!(page.tab(), "tickets");
        });
    }

    #[gtk::test]
    fn the_tickets_tab_has_two_views() {
        let api = prepare(project_server(tickets()));
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            let shown = || imp.tabs.visible_child_name().unwrap_or_default();
            assert_eq!(shown(), "tickets");
            assert!(imp.views.is_visible() && !imp.more_button.is_visible());

            page.set_view("timeline");
            assert_eq!(shown(), "timeline");
            // Un autre onglet n'a ni les deux affichages ni « Terminés ».
            page.set_tab("infos");
            assert_eq!(shown(), "infos");
            assert!(!imp.views.is_visible() && !imp.history_button.is_visible());
            assert!(imp.more_button.is_visible());
            page.set_tab("tickets");
            assert_eq!(shown(), "timeline");

            // Un nouveau ticket se saisit dans la liste.
            page.start_new_ticket();
            assert_eq!(shown(), "tickets");
        });
    }

    #[gtk::test]
    fn a_finished_ticket_is_shown_on_the_timeline() {
        let api = prepare(project_server(tickets()));
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            page.set_tab("infos");
            let ended = chrono::NaiveDate::from_ymd_opt(2026, 3, 4);
            page.show_finished(
                "Schéma de la base",
                ended,
                None,
                &crate::services::board::tests::id(6),
            );
            assert_eq!(page.tab(), "tickets");
            assert_eq!(page.view(), "timeline");
            assert_eq!(
                imp.tabs.visible_child_name().unwrap_or_default(),
                "timeline"
            );
        });
    }

    #[gtk::test]
    fn managing_features_from_a_ticket_leads_to_the_sheet() {
        let api = prepare(project_server(tickets()));
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            assert_eq!(page.tab(), "tickets");

            // La dernière ligne du menu « Feature » d'un ticket.
            WidgetExt::activate_action(&*imp.tickets, "tickets.manage-features", None)
                .expect("l'action existe");
            assert_eq!(page.tab(), "infos");
            assert_eq!(imp.tabs.visible_child_name().as_deref(), Some("infos"));
        });
    }

    #[gtk::test]
    fn the_name_is_edited_in_place() {
        let api = prepare(project_server(tickets()));
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            let editing = || imp.name_stack.visible_child_name().as_deref() == Some("edit");

            WidgetExt::activate_action(&page, "project.rename", None).unwrap();
            assert!(editing());
            assert_eq!(imp.name_entry.text(), "Overkill");
            // Un nom inchangé referme le champ, un nom vide le laisse ouvert.
            imp.name_entry.emit_activate();
            assert!(!editing());
            WidgetExt::activate_action(&page, "project.rename", None).unwrap();
            imp.name_entry.set_text("  ");
            imp.name_entry.emit_activate();
            assert!(editing());

            imp.name_entry.set_text(" Dashboard Overkill ");
            imp.name_entry.emit_activate();
            until(async || !editing()).await;
            assert_eq!(page.title(), "Dashboard Overkill");
            assert_eq!(
                projects
                    .find(PROJECT)
                    .map(|project| project.name())
                    .as_deref(),
                Some("Dashboard Overkill")
            );
            // Le nom change là où il était encore le titre : l'anglais garde le sien.
            let page_of = |language: &str, slug: &str, meta: Value| {
                (
                    format!("/v1/projects/{PROJECT}/translations/{language}"),
                    json!({
                        "slug": slug,
                        "title": "Dashboard Overkill",
                        "metaTitle": meta,
                        "metaDescription": null,
                    }),
                )
            };
            assert_eq!(
                sent(&api, "PUT").await,
                [
                    page_of("de", "overkill", Value::Null),
                    page_of("fr", "overkill", json!("Un titre")),
                ]
            );
        });
    }

    #[gtk::test]
    fn the_service_counts_what_leaves_with_a_project() {
        let api = prepare(project_server(tickets()));
        on_gtk_loop(async {
            let (_, projects) = page(&api).await;
            let all = tickets();
            let all = all.as_array().expect("une liste de tickets");
            let subtickets = all
                .iter()
                .filter(|ticket| !ticket["parentId"].is_null())
                .count();
            assert!(subtickets > 0);
            let features = labels().as_array().map(Vec::len).unwrap_or_default();
            assert_eq!(
                projects.contents(PROJECT).await,
                Some(crate::models::ProjectContents {
                    tickets: all.len() - subtickets,
                    subtickets,
                    features,
                    blocs: 0,
                    github: false,
                })
            );
        });
    }

    #[gtk::test]
    fn a_project_is_deleted_with_its_tickets() {
        let api = prepare(project_server(tickets()));
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            let told = std::rc::Rc::new(RefCell::new(Vec::new()));
            projects.connect_deleted({
                let told = told.clone();
                move |id, name| told.borrow_mut().push((id.to_owned(), name.to_owned()))
            });

            // La ligne du menu est active, tickets ou non.
            imp.delete(PROJECT.to_owned());
            until(async || !told.borrow().is_empty()).await;
            assert_eq!(
                sent(&api, "DELETE").await,
                [(format!("/v1/projects/{PROJECT}"), Value::Null)]
            );
            // La liste des projets le dira, avec de quoi annuler.
            assert_eq!(
                *told.borrow(),
                [(PROJECT.to_owned(), "Overkill".to_owned())]
            );
            assert!(imp.project.borrow().is_none());
        });
    }
}
