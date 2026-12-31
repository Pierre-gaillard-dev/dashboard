use std::cell::{OnceCell, RefCell};

use chrono::NaiveDate;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, pango};

use super::curve::Curve;
use super::plan::{self, Figure, Known, Listed};
use super::system::System;
use crate::dates;
use crate::models::{Priority, Project};
use crate::pages::attempt::attempt;
use crate::services::board::LoadState;
use crate::services::projects::Projects;
use crate::ui;

/// Ce que dit le toast quand l'API refuse une action.
const FINISH_REFUSED: &str = "Le ticket n'a pas été terminé";
const UNDO_REFUSED: &str = "L'action n'a pas été annulée";
/// La largeur d'une planète avec son nom : au-delà, le nom est coupé.
const PLANET_WIDTH: i32 = 176;

/// Ce que la page montre : elle n'est refaite que si cela change.
#[derive(Debug, PartialEq)]
struct Shown {
    active: Vec<Known>,
    ended: Vec<NaiveDate>,
    today: NaiveDate,
}

/// Les trois textes d'un chiffre.
struct FigureLabels {
    number: gtk::Label,
    label: gtk::Label,
    detail: gtk::Label,
}

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/home_page.ui")]
pub struct HomePage {
    #[template_child]
    title: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) stack: TemplateChild<gtk::Stack>,
    #[template_child]
    contours: TemplateChild<ui::Skeleton>,
    #[template_child]
    eclipse: TemplateChild<ui::Eclipse>,
    #[template_child]
    content: TemplateChild<gtk::Overlay>,
    #[template_child]
    figures: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) system: TemplateChild<System>,
    #[template_child]
    pub(super) caption: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) chart: TemplateChild<gtk::Stack>,
    #[template_child]
    pub(super) curve: TemplateChild<Curve>,
    #[template_child]
    tickets_title: TemplateChild<gtk::Label>,
    #[template_child]
    tickets_count: TemplateChild<gtk::Label>,
    #[template_child]
    no_ticket: TemplateChild<gtk::Label>,
    #[template_child]
    tickets_scroll: TemplateChild<gtk::ScrolledWindow>,
    #[template_child]
    pub(super) tickets: TemplateChild<gtk::Box>,

    projects: OnceCell<Projects>,
    figure_labels: RefCell<Vec<FigureLabels>>,
    shown: RefCell<Option<Shown>>,
    /// Chaque planète et chaque ticket, avec l'identifiant de son projet :
    /// le survol de l'un désigne les autres.
    planets: RefCell<Vec<(String, gtk::Button)>>,
    rows: RefCell<Vec<(String, gtk::Box)>>,
    pub(super) toast: ui::Toast,
}

#[glib::object_subclass]
impl ObjectSubclass for HomePage {
    const NAME: &'static str = "OverkillHomePage";
    type Type = super::HomePage;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        ui::Skeleton::ensure_type();
        ui::Eclipse::ensure_type();
        System::ensure_type();
        Curve::ensure_type();
        klass.bind_template();
        klass.set_css_name("home-page");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for HomePage {
    fn constructed(&self) {
        self.parent_constructed();
        for _ in 0..3 {
            let number = gtk::Label::new(None);
            number.add_css_class("number");
            let label = gtk::Label::builder().xalign(0.0).build();
            label.add_css_class("label");
            let detail = gtk::Label::builder().xalign(0.0).build();
            detail.add_css_class("t-caption");
            detail.add_css_class("muted");
            let texts = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .valign(gtk::Align::Center)
                .build();
            texts.append(&label);
            texts.append(&detail);
            let card = gtk::Box::default();
            card.add_css_class("glass-card");
            card.add_css_class("figure");
            card.append(&number);
            card.append(&texts);
            self.figures.append(&card);
            self.figure_labels.borrow_mut().push(FigureLabels {
                number,
                label,
                detail,
            });
        }
        // À droite du titre de la courbe : ce qu'elle couvre, ou la période
        // survolée.
        self.curve
            .bind_property("caption", &*self.caption, "label")
            .sync_create()
            .build();
    }
}

impl WidgetImpl for HomePage {
    fn map(&self) {
        // Le titre est la date du jour : elle a pu changer depuis hier.
        self.refresh();
        self.parent_map();
    }
}

impl BoxImpl for HomePage {}

impl HomePage {
    pub(super) fn setup(&self, projects: &Projects) {
        self.projects
            .set(projects.clone())
            .expect("la page n'est configurée qu'une fois");

        self.content.add_overlay(self.toast.widget());
        // Une action refusée s'efface quand la suivante part.
        let toast = self.toast.clone();
        projects
            .link()
            .connect_called(move || toast.dismiss_refusal());
        self.toast.connect_undo(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || imp.undo()
        ));

        let refresh = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || imp.refresh()
        );
        for property in ["state", "summary"] {
            let refresh = refresh.clone();
            projects.connect_notify_local(Some(property), move |_, _| refresh());
        }
        projects.connect_changed(move |_| refresh());

        self.contours.fill(&super::contours::contours());
        projects
            .link()
            .bind_property("retrying", &*self.eclipse, "retrying")
            .sync_create()
            .build();
        self.refresh();
    }

    /// Choisit entre l'attente, l'éclipse, l'invitation à créer un projet et
    /// les cartes. Les cartes attendent les tickets de tous les projets.
    fn refresh(&self) {
        let Some(projects) = self.projects.get() else {
            return;
        };
        let today = dates::today();
        self.title.set_label(&dates::day_title(today));

        let empty = projects.list().n_items() == 0;
        let page = match (projects.state(), projects.summary()) {
            (LoadState::Failed, _) if empty => "failed",
            (LoadState::Ready, _) if empty => "empty",
            (_, LoadState::Ready) if !empty => "content",
            (_, LoadState::Failed) if !empty => "failed",
            _ => "loading",
        };
        if page == "content" {
            self.fill(projects, today);
        } else {
            self.shown.replace(None);
        }
        ui::skeleton::show(&self.stack, page);
    }

    fn fill(&self, projects: &Projects, today: NaiveDate) {
        let active: Vec<Known> = projects
            .active()
            .iter::<Project>()
            .flatten()
            .map(|project| Known::of(&project))
            .collect();
        // Les tickets d'un projet terminé comptent encore dans la courbe.
        let ended: Vec<NaiveDate> = projects
            .list()
            .iter::<Project>()
            .flatten()
            .flat_map(|project| project.ended())
            .collect();
        let shown = Shown {
            active,
            ended,
            today,
        };
        if self.shown.borrow().as_ref() == Some(&shown) {
            return;
        }

        let figures = plan::figures(&shown.active, &shown.ended, today);
        for (labels, figure) in self.figure_labels.borrow().iter().zip(&figures) {
            let Figure {
                number,
                label,
                detail,
            } = figure;
            labels.number.set_label(&number.to_string());
            labels.label.set_label(label);
            labels.detail.set_label(detail);
        }

        self.system.clear();
        let mut planets = Vec::new();
        // Au-delà de la septième place, le projet n'est que dans la page
        // Projets.
        for (rank, known) in shown.active.iter().take(plan::SHOWN).enumerate() {
            let Some(at) = plan::place(rank) else {
                break;
            };
            let size = plan::planet_size(known.doing.len());
            let planet = self.planet(known, size);
            self.system.place(&planet, at, size);
            planets.push((known.id.clone(), planet));
        }
        self.planets.replace(planets);

        match plan::curve(&shown.ended, today) {
            Some(curve) => {
                self.curve.show(curve);
                self.chart.set_visible_child_name("curve");
                self.caption.set_visible(true);
            }
            None => {
                self.chart.set_visible_child_name("none");
                self.caption.set_visible(false);
            }
        }

        let (title, listed) = plan::listed(&shown.active);
        self.tickets_title.set_label(title);
        self.tickets_count.set_label(&match listed.len() {
            0 => String::new(),
            count => count.to_string(),
        });
        self.no_ticket.set_visible(listed.is_empty());
        self.tickets_scroll.set_visible(!listed.is_empty());
        while let Some(row) = self.tickets.first_child() {
            self.tickets.remove(&row);
        }
        let mut rows = Vec::new();
        for Listed { project, ticket } in &listed {
            let known = &shown.active[*project];
            let row = self.ticket_row(known, ticket);
            self.tickets.append(&row);
            rows.push((known.id.clone(), row));
        }
        self.rows.replace(rows);
        self.shown.replace(Some(shown));
    }

    /// Désigne un projet : sa planète est entourée, et les tickets des
    /// autres projets s'atténuent.
    fn point(&self, project: Option<&str>) {
        for (id, planet) in self.planets.borrow().iter() {
            set_class(planet, "ringed", project == Some(id.as_str()));
        }
        for (id, row) in self.rows.borrow().iter() {
            let other = project.is_some_and(|project| project != id);
            set_class(row, "dimmed", other);
        }
    }

    /// Suit le pointeur et le focus sur `widget`, qui désigne `project`.
    fn follow(&self, widget: &impl IsA<gtk::Widget>, project: &str) {
        let pointer = gtk::EventControllerMotion::new();
        pointer.connect_enter(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[to_owned]
            project,
            move |_, _, _| imp.point(Some(&project))
        ));
        pointer.connect_leave(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.point(None)
        ));
        widget.add_controller(pointer);
        let focus = gtk::EventControllerFocus::new();
        focus.connect_enter(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[to_owned]
            project,
            move |_| imp.point(Some(&project))
        ));
        focus.connect_leave(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.point(None)
        ));
        widget.add_controller(focus);
    }

    /// La planète d'un projet, son nom et son état. Un clic ouvre le projet.
    fn planet(&self, known: &Known, size: i32) -> gtk::Button {
        let body = gtk::Box::builder()
            .halign(gtk::Align::Center)
            .width_request(size)
            .height_request(size)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        body.add_css_class("planet");
        ui::tint(&body, "planet", &known.color);

        let state = plan::state(known.doing.len(), known.todo.len());
        // La largeur vient de la planète, pas du nom : un nom long est coupé.
        let name = gtk::Label::builder()
            .label(&known.name)
            .ellipsize(pango::EllipsizeMode::End)
            .max_width_chars(1)
            .build();
        name.add_css_class("name");
        let state_label = gtk::Label::new(Some(&state));
        state_label.add_css_class("state");
        let texts = gtk::Box::new(gtk::Orientation::Vertical, 0);
        texts.append(&name);
        texts.append(&state_label);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&body);
        content.append(&texts);

        let planet = gtk::Button::builder()
            .child(&content)
            .width_request(PLANET_WIDTH)
            .action_name("win.navigate")
            .action_target(&format!("project/{}", known.id).to_variant())
            .build();
        planet.update_property(&[gtk::accessible::Property::Label(&format!(
            "Ouvrir {}, {state}",
            known.name
        ))]);
        self.follow(&planet, &known.id);
        planet
    }

    /// Un ticket : le rond qui le termine, puis son titre, son projet, son
    /// drapeau d'urgence et l'avancement de ses sous-tickets. Un clic l'ouvre
    /// dans son projet.
    fn ticket_row(&self, known: &Known, ticket: &crate::models::TicketData) -> gtk::Box {
        let check = gtk::Button::builder()
            .icon_name("ph-circle-symbolic")
            .tooltip_text("Terminer")
            .valign(gtk::Align::Center)
            .build();
        check.add_css_class("check");
        check.update_property(&[gtk::accessible::Property::Label(&format!(
            "Terminer {}",
            ticket.name
        ))]);
        check.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[to_owned(rename_to = project)]
            known.id,
            #[to_owned(rename_to = id)]
            ticket.id,
            move |_| imp.finish(&project, &id)
        ));

        let title = gtk::Label::builder()
            .label(&ticket.name)
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::End)
            // La largeur vient de la carte, pas du titre.
            .max_width_chars(1)
            .hexpand(true)
            .build();
        title.add_css_class("title");
        let planet = gtk::Box::builder()
            .valign(gtk::Align::Center)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        planet.add_css_class("planet");
        ui::tint(&planet, "planet", &known.color);
        let project_name = gtk::Label::builder()
            .label(&known.name)
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::End)
            .max_width_chars(1)
            .hexpand(true)
            .build();
        let project = gtk::Box::default();
        project.add_css_class("project");
        project.append(&planet);
        project.append(&project_name);
        let titles = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .hexpand(true)
            .build();
        titles.add_css_class("titles");
        titles.append(&title);
        titles.append(&project);

        let content = gtk::Box::default();
        content.append(&titles);
        if ticket.priority == Priority::Urgent {
            let urgent = gtk::Image::builder()
                .icon_name("ph-flag-symbolic")
                .tooltip_text("Urgent")
                .build();
            urgent.add_css_class("urgent");
            content.append(&urgent);
        }
        if !ticket.subs.is_empty() {
            let subs = gtk::Label::new(Some(&format!(
                "{}/{}",
                ticket.subs_done(),
                ticket.subs.len()
            )));
            subs.add_css_class("subs");
            content.append(&subs);
        }
        let open = gtk::Button::builder()
            .child(&content)
            .hexpand(true)
            .tooltip_text("Ouvrir le ticket")
            .action_name("win.open-ticket")
            .action_target(&format!("{}/{}", known.id, ticket.id).to_variant())
            .build();
        open.add_css_class("open");

        let row = gtk::Box::default();
        row.add_css_class("ticket");
        row.append(&check);
        row.append(&open);
        self.follow(&row, &known.id);
        row
    }

    /// Termine un ticket. Le toast le dit, et « Annuler » le remet à sa
    /// place ; les chiffres, la courbe et les planètes suivent.
    pub(super) fn finish(&self, project: &str, ticket: &str) {
        let Some(projects) = self.projects.get().cloned() else {
            return;
        };
        let (project, ticket) = (project.to_owned(), ticket.to_owned());
        attempt(
            &projects.link(),
            &self.toast,
            FINISH_REFUSED,
            move || {
                let (projects, project, ticket) =
                    (projects.clone(), project.clone(), ticket.clone());
                async move { projects.finish_ticket(&project, &ticket).await }
            },
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |done| {
                    if done {
                        imp.toast.show("Ticket terminé", true);
                    }
                }
            ),
        );
    }

    fn undo(&self) {
        let Some(projects) = self.projects.get().cloned() else {
            return;
        };
        self.toast.hide();
        attempt(
            &projects.link(),
            &self.toast,
            UNDO_REFUSED,
            move || {
                let projects = projects.clone();
                async move { projects.reopen_ticket().await }
            },
            |_| {},
        );
    }
}

fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::{DOING, DONE, PROJECT, TODO, id, statuses, ticket};
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const PORTFOLIO: &str = "00000000-0000-4000-8000-0000000000d1";
    const EDITOR: &str = "00000000-0000-4000-8000-0000000000d2";
    const OLD: &str = "00000000-0000-4000-8000-0000000000d3";

    /// Un instant, `days` jours avant celui du test.
    fn ago(days: i64) -> String {
        (chrono::Utc::now() - chrono::Duration::days(days)).to_rfc3339()
    }

    /// Un projet. `ended` est sa date de fin : passée, il est terminé.
    fn project(id: &str, name: &str, position: u32, ended: Option<&str>) -> Value {
        let color = ["blue", "copper", "teal", "pink"][position as usize % 4];
        json!({
            "id": id,
            "color": color,
            "coverUrl": null,
            "githubUrl": null,
            "prodUrl": null,
            "isPublic": false,
            "isFeatured": false,
            "position": position,
            "startDate": null,
            "endDate": ended,
            "stackIds": [],
            "translations": [
                { "languageCode": "fr", "slug": "page", "title": name, "metaTitle": null, "metaDescription": null },
            ],
            "createdAt": "2026-01-01T00:00:00.000Z",
            "updatedAt": "2026-01-01T00:00:00.000Z",
        })
    }

    async fn mount(api: &MockServer, route: String, body: Value) {
        Mock::given(method("GET"))
            .and(path(route))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(api)
            .await;
    }

    /// Les tickets d'Overkill : deux en cours, dont un a deux sous-tickets
    /// (un coché), un à faire, un terminé hier.
    fn overkill() -> Vec<Value> {
        vec![
            ticket(1, "Routes des diagrammes", DOING, 0, json!({})),
            ticket(2, "Poser les routes", DONE, 0, json!({ "parentId": id(1) })),
            ticket(3, "Les documenter", TODO, 1, json!({ "parentId": id(1) })),
            ticket(
                4,
                "Brancher la palette",
                DOING,
                1,
                json!({ "priority": "urgent" }),
            ),
            ticket(5, "Pièces jointes", TODO, 0, json!({})),
            ticket(6, "Schéma", DONE, 0, json!({ "endDate": ago(1) })),
        ]
    }

    /// Trois projets en cours et un terminé. Portfolio a un ticket en cours
    /// et un terminé il y a quarante jours, l'éditeur un ticket à faire. Le
    /// projet terminé garde un ticket en cours et un terminé il y a dix jours.
    async fn home_server(overkill: Vec<Value>) -> MockServer {
        let api = server().await;
        let route = format!("/v1/projects/{PROJECT}/tickets");
        mount(&api, "/v1/statuses".to_owned(), statuses()).await;
        mount(&api, "/v1/stacks".to_owned(), json!([])).await;
        mount(
            &api,
            "/v1/projects".to_owned(),
            json!([
                project(PROJECT, "Overkill", 0, None),
                project(PORTFOLIO, "Portfolio", 1, None),
                project(EDITOR, "Éditeur", 2, None),
                project(OLD, "Ancien essai", 3, Some("2026-01-15")),
            ]),
        )
        .await;
        mount(&api, route, json!(overkill)).await;
        mount(
            &api,
            format!("/v1/projects/{PORTFOLIO}/tickets"),
            json!([
                ticket(7, "Image des projets", DOING, 0, json!({})),
                ticket(8, "Page d'accueil", DONE, 0, json!({ "endDate": ago(40) })),
            ]),
        )
        .await;
        mount(
            &api,
            format!("/v1/projects/{EDITOR}/tickets"),
            json!([ticket(9, "Choisir le moteur", TODO, 0, json!({}))]),
        )
        .await;
        mount(
            &api,
            format!("/v1/projects/{OLD}/tickets"),
            json!([
                ticket(10, "Resté ouvert", DOING, 0, json!({})),
                ticket(11, "Premier essai", DONE, 0, json!({ "endDate": ago(10) })),
            ]),
        )
        .await;
        for project in [PROJECT, PORTFOLIO, EDITOR, OLD] {
            mount(&api, format!("/v1/projects/{project}/labels"), json!([])).await;
        }
        api
    }

    async fn until(done: impl Fn() -> bool) {
        for _ in 0..200 {
            if done() {
                return;
            }
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        panic!("l'attente a expiré");
    }

    /// L'accueil, ses projets et leurs tickets lus.
    async fn page(api: &MockServer) -> (super::super::HomePage, Projects) {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let projects = Projects::new(&session);
        let page = super::super::HomePage::new(&projects);
        projects.load().await;
        (page, projects)
    }

    /// Les textes d'un widget et de ce qu'il contient, dans l'ordre.
    fn texts(widget: &impl IsA<gtk::Widget>) -> Vec<String> {
        let mut found = Vec::new();
        let mut child = widget.as_ref().first_child();
        while let Some(current) = child {
            match current.downcast_ref::<gtk::Label>() {
                Some(label) => found.push(label.label().to_string()),
                None => found.extend(texts(&current)),
            }
            child = current.next_sibling();
        }
        found
    }

    fn shown(page: &super::super::HomePage) -> Option<String> {
        page.imp().stack.visible_child_name().map(String::from)
    }

    /// Les planètes : le nom de leur projet et leur état.
    fn planets(page: &super::super::HomePage) -> Vec<Vec<String>> {
        let bodies = page.imp().system.bodies();
        bodies.iter().map(texts).collect()
    }

    /// Les tickets de la carte : leur titre et leur projet, puis
    /// l'avancement de leurs sous-tickets.
    fn rows(page: &super::super::HomePage) -> Vec<Vec<String>> {
        let mut rows = Vec::new();
        let mut row = page.imp().tickets.first_child();
        while let Some(current) = row {
            rows.push(texts(&current));
            row = current.next_sibling();
        }
        rows
    }

    fn check(page: &super::super::HomePage, rank: usize) -> gtk::Button {
        let rows = page.imp().rows.borrow();
        rows[rank]
            .1
            .first_child()
            .and_downcast::<gtk::Button>()
            .expect("le rond d'un ticket")
    }

    #[gtk::test]
    fn the_home_sums_up_every_project() {
        let api = prepare(home_server(overkill()));
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            assert_eq!(shown(&page).as_deref(), Some("content"));
            assert_eq!(imp.title.label(), dates::day_title(dates::today()));

            // Le projet terminé ne compte plus dans ce qui est ouvert, mais
            // son ticket terminé reste dans les trente jours.
            assert_eq!(
                texts(&*imp.figures),
                [
                    "3",
                    "en cours",
                    "dont 1 urgent",
                    "2",
                    "à faire",
                    "dans 2 projets",
                    "2",
                    "terminés en 30 jours",
                    "1 les 30 jours d'avant",
                ]
            );
            assert_eq!(
                planets(&page),
                [
                    ["Overkill", "2 en cours"],
                    ["Portfolio", "1 en cours"],
                    ["Éditeur", "1 à faire"],
                ]
            );
            // Une planète grossit avec ses tickets en cours.
            let sizes: Vec<i32> = imp
                .system
                .bodies()
                .iter()
                .filter_map(|planet| planet.first_child()?.first_child())
                .map(|body| body.width_request())
                .collect();
            assert_eq!(sizes, [72, 59, 46]);

            assert_eq!(imp.tickets_title.label(), "En cours");
            assert_eq!(imp.tickets_count.label(), "3");
            // Le ticket urgent passe devant.
            assert_eq!(
                rows(&page),
                [
                    vec!["Brancher la palette", "Overkill"],
                    vec!["Routes des diagrammes", "Overkill", "1/2"],
                    vec!["Image des projets", "Portfolio"],
                ]
            );
            assert_eq!(imp.chart.visible_child_name().as_deref(), Some("curve"));
        });
    }

    #[gtk::test]
    fn the_curve_names_the_point_under_the_pointer() {
        let api = prepare(home_server(overkill()));
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            let covered = imp.caption.label();
            assert!(covered == "12 derniers mois" || covered.starts_with("Depuis "));
            imp.curve.point_at(Some(0));
            assert_ne!(imp.caption.label(), covered);
            assert!(imp.caption.label().ends_with(char::is_numeric));
            imp.curve.point_at(None);
            assert_eq!(imp.caption.label(), covered);
        });
    }

    #[gtk::test]
    fn pointing_at_a_project_marks_its_planet_and_dims_the_other_tickets() {
        let api = prepare(home_server(overkill()));
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            let marked = || -> (Vec<bool>, Vec<bool>) {
                let planets = imp.planets.borrow();
                let rows = imp.rows.borrow();
                (
                    planets
                        .iter()
                        .map(|(_, planet)| planet.has_css_class("ringed"))
                        .collect(),
                    rows.iter()
                        .map(|(_, row)| row.has_css_class("dimmed"))
                        .collect(),
                )
            };
            imp.point(Some(PORTFOLIO));
            assert_eq!(
                marked(),
                (vec![false, true, false], vec![true, true, false])
            );
            imp.point(None);
            assert_eq!(marked(), (vec![false; 3], vec![false; 3]));
        });
    }

    #[gtk::test]
    fn a_finished_ticket_leaves_the_card_and_undo_brings_it_back() {
        let api = prepare(async {
            let api = server().await;
            // Les tickets sont lus trois fois : à l'ouverture, après la fin
            // d'un ticket, puis après son retour.
            let mut finished = overkill();
            finished[3] = ticket(
                4,
                "Brancher la palette",
                DONE,
                0,
                json!({ "endDate": ago(0) }),
            );
            for (body, times) in [(overkill(), 1), (finished, 1), (overkill(), 10)] {
                Mock::given(method("GET"))
                    .and(path(format!("/v1/projects/{PROJECT}/tickets")))
                    .respond_with(ResponseTemplate::new(200).set_body_json(body))
                    .up_to_n_times(times)
                    .mount(&api)
                    .await;
            }
            mount(&api, "/v1/statuses".to_owned(), statuses()).await;
            mount(
                &api,
                "/v1/projects".to_owned(),
                json!([project(PROJECT, "Overkill", 0, None)]),
            )
            .await;
            mount(&api, format!("/v1/projects/{PROJECT}/labels"), json!([])).await;
            for body in [
                json!({ "statusId": DONE }),
                // Annuler remet le ticket dans son statut, à sa place.
                json!({ "statusId": DOING, "position": 1 }),
            ] {
                let moved = ticket(4, "Brancher la palette", DONE, 0, json!({}));
                Mock::given(method("POST"))
                    .and(path(format!("/v1/tickets/{}/move", id(4))))
                    .and(body_json(body))
                    .respond_with(ResponseTemplate::new(200).set_body_json(moved))
                    .expect(1)
                    .mount(&api)
                    .await;
            }
            api
        });
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            assert_eq!(rows(&page)[0][0], "Brancher la palette");

            check(&page, 0).emit_clicked();
            until(|| imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Ticket terminé");
            assert!(imp.toast.offers_undo());
            // Les chiffres, la planète et la liste suivent.
            let figures = texts(&*imp.figures);
            assert_eq!(figures[..3], ["1", "en cours", "aucun urgent"]);
            assert_eq!(figures[6..8], ["2", "terminés en 30 jours"]);
            assert_eq!(planets(&page), [["Overkill", "1 en cours"]]);
            assert_eq!(rows(&page).len(), 1);

            imp.toast.undo();
            until(|| rows(&page).len() == 2).await;
            assert_eq!(
                texts(&*imp.figures)[..3],
                ["2", "en cours", "dont 1 urgent"]
            );
            assert!(!imp.toast.is_shown());
        });
        prepare(api.verify());
    }

    #[gtk::test]
    fn a_refused_finish_is_told_and_changes_nothing() {
        // Le faux serveur ne connaît pas la route qui déplace un ticket.
        let api = prepare(home_server(overkill()));
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            check(&page, 0).emit_clicked();
            until(|| imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), FINISH_REFUSED);
            assert!(imp.toast.refuses());
            assert_eq!(rows(&page).len(), 3);
        });
    }

    #[gtk::test]
    fn with_nothing_in_progress_the_card_lists_what_comes_next() {
        let api = prepare(async {
            let api = server().await;
            mount(&api, "/v1/statuses".to_owned(), statuses()).await;
            mount(&api, "/v1/stacks".to_owned(), json!([])).await;
            mount(
                &api,
                "/v1/projects".to_owned(),
                json!([
                    project(PROJECT, "Overkill", 0, None),
                    project(EDITOR, "Éditeur", 1, None),
                ]),
            )
            .await;
            mount(
                &api,
                format!("/v1/projects/{PROJECT}/tickets"),
                json!([
                    ticket(1, "Pièces jointes", TODO, 0, json!({})),
                    ticket(2, "Version 1.0", TODO, 1, json!({})),
                ]),
            )
            .await;
            mount(&api, format!("/v1/projects/{EDITOR}/tickets"), json!([])).await;
            for project in [PROJECT, EDITOR] {
                mount(&api, format!("/v1/projects/{project}/labels"), json!([])).await;
            }
            api
        });
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            assert_eq!(imp.tickets_title.label(), "À faire ensuite");
            assert_eq!(rows(&page), [["Pièces jointes", "Overkill"]]);
            assert_eq!(
                planets(&page),
                [["Overkill", "2 à faire"], ["Éditeur", "Aucun ticket"]]
            );
            // Aucun ticket terminé : une phrase tient la place de la courbe.
            assert_eq!(imp.chart.visible_child_name().as_deref(), Some("none"));
            assert!(!imp.caption.is_visible());
            assert_eq!(
                texts(&*imp.figures)[6..],
                ["0", "terminé en 30 jours", "aucun pour l'instant"]
            );
        });
    }

    #[gtk::test]
    fn without_a_project_the_home_invites_to_create_one() {
        let api = prepare(async {
            let api = server().await;
            mount(&api, "/v1/projects".to_owned(), json!([])).await;
            api
        });
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            assert_eq!(shown(&page).as_deref(), Some("empty"));
            let invite = page.imp().stack.visible_child().expect("une invitation");
            assert!(texts(&invite).contains(&"Créer un projet".to_owned()));
        });
    }

    #[gtk::test]
    fn a_home_never_read_shows_the_eclipse() {
        // Le faux serveur ne connaît pas la liste des projets.
        let api = prepare(server());
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            assert_eq!(shown(&page).as_deref(), Some("failed"));
        });
    }

    #[gtk::test]
    fn tickets_never_read_show_the_eclipse_and_read_ones_stay() {
        let api = prepare(async {
            let api = server().await;
            // Les projets sont lus, mais pas leurs tickets.
            mount(&api, "/v1/statuses".to_owned(), statuses()).await;
            mount(
                &api,
                "/v1/projects".to_owned(),
                json!([project(PROJECT, "Overkill", 0, None)]),
            )
            .await;
            api
        });
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            assert_eq!(shown(&page).as_deref(), Some("failed"));

            // Le serveur les connaît enfin : la page se remplit.
            prepare(async {
                mount(
                    &api,
                    format!("/v1/projects/{PROJECT}/tickets"),
                    json!(overkill()),
                )
                .await;
                mount(&api, format!("/v1/projects/{PROJECT}/labels"), json!([])).await;
            });
            projects.load().await;
            assert_eq!(shown(&page).as_deref(), Some("content"));
            assert_eq!(rows(&page).len(), 2);

            // Le faux serveur oublie tout : ce qui était lu reste.
            prepare(api.reset());
            projects.load().await;
            assert_eq!(shown(&page).as_deref(), Some("content"));
            assert_eq!(rows(&page).len(), 2);
        });
    }
}
