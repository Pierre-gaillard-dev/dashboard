use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::plan::{self, Period};
use super::row::TimelineRow;
use crate::dates;
use crate::models::{Ticket, TicketData};
use crate::services::board::{Board, LoadState};
use crate::ui::{self, Rail};

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/timeline.ui")]
pub struct Timeline {
    #[template_child]
    views: TemplateChild<gtk::Stack>,
    #[template_child]
    contours: TemplateChild<ui::Skeleton>,
    #[template_child]
    eclipse: TemplateChild<ui::Eclipse>,
    #[template_child]
    frame: TemplateChild<gtk::Overlay>,
    #[template_child]
    content: TemplateChild<gtk::Box>,
    /// Un trait par lundi et la ligne du jour, derrière les lignes.
    #[template_child]
    lines: TemplateChild<Rail>,
    #[template_child]
    months: TemplateChild<Rail>,
    #[template_child]
    weeks: TemplateChild<Rail>,
    #[template_child]
    pub(super) rows: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) empty: TemplateChild<gtk::Label>,

    board: OnceCell<Board>,
    /// La période affichée. Sans elle : celle du jour.
    pub(super) period: Cell<Option<Period>>,
    /// Les tickets dépliés sur leurs sous-tickets terminés.
    pub(super) unfolded: RefCell<HashSet<String>>,
    /// Le jour tenu pour aujourd'hui, dans un test.
    today: Cell<Option<chrono::NaiveDate>>,
}

#[glib::object_subclass]
impl ObjectSubclass for Timeline {
    const NAME: &'static str = "OverkillTimeline";
    type Type = super::Timeline;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        Rail::ensure_type();
        ui::Eclipse::ensure_type();
        ui::Skeleton::ensure_type();
        klass.bind_template();
        klass.set_css_name("timeline");
        klass.install_action("timeline.earlier", None, |timeline, _, _| {
            timeline.imp().shift(-plan::STEP);
        });
        klass.install_action("timeline.later", None, |timeline, _, _| {
            timeline.imp().shift(plan::STEP);
        });
        klass.install_action("timeline.today", None, |timeline, _, _| {
            let imp = timeline.imp();
            imp.period.set(None);
            imp.render();
        });
        klass.install_action(
            "timeline.toggle",
            Some(glib::VariantTy::STRING),
            |timeline, _, id| {
                if let Some(id) = id.and_then(|id| id.get::<String>()) {
                    timeline.imp().toggle(id);
                }
            },
        );
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for Timeline {
    fn constructed(&self) {
        self.parent_constructed();
        // La frise prend la taille de son contenu, posé sur les traits.
        self.frame.set_measure_overlay(&*self.content, true);
    }
}

impl WidgetImpl for Timeline {}
impl BoxImpl for Timeline {}

impl Timeline {
    pub(super) fn setup(&self, board: &Board) {
        self.board
            .set(board.clone())
            .expect("la frise n'est configurée qu'une fois");
        board.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.render()
        ));
        self.contours.fill(&super::contours::contours());
        board
            .link()
            .bind_property("retrying", &*self.eclipse, "retrying")
            .sync_create()
            .build();
        board.connect_state_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.show_state()
        ));
        self.show_state();
        self.render();
    }

    /// Choisit entre les contours, l'éclipse et la frise.
    fn show_state(&self) {
        let Some(board) = self.board.get() else {
            return;
        };
        let page = match board.state() {
            LoadState::Idle | LoadState::Loading => "loading",
            LoadState::Failed => "failed",
            LoadState::Ready => "frise",
        };
        ui::skeleton::show(&self.views, page);
    }

    pub(super) fn reset(&self) {
        self.period.set(None);
        self.unfolded.borrow_mut().clear();
        self.render();
    }

    /// Montre la période de `day`, la carte `unfolded` dépliée sur ses
    /// sous-tickets.
    pub(super) fn show_day(&self, day: chrono::NaiveDate, unfolded: Option<&str>) {
        if !self.shown_period(self.today()).holds(day) {
            self.period.set(Some(Period::around(day)));
        }
        if let Some(card) = unfolded {
            self.unfolded.borrow_mut().insert(card.to_owned());
        }
        self.render();
    }

    fn today(&self) -> chrono::NaiveDate {
        self.today.get().unwrap_or_else(dates::today)
    }

    fn shift(&self, days: i64) {
        let period = self.shown_period(self.today()).shifted(days);
        self.period.set(Some(period));
        self.render();
    }

    fn toggle(&self, id: String) {
        {
            let mut unfolded = self.unfolded.borrow_mut();
            if !unfolded.remove(&id) {
                unfolded.insert(id.clone());
            }
        }
        self.render();
        // Le bouton a été refait : le clavier reste sur le même ticket.
        let mut child = self.rows.first_child();
        while let Some(widget) = child {
            child = widget.next_sibling();
            if let Some(row) = widget.downcast_ref::<TimelineRow>()
                && row.ticket_id() == id
                && let Some(title) = row.title()
            {
                title.grab_focus();
            }
        }
    }

    fn shown_period(&self, today: chrono::NaiveDate) -> Period {
        self.period.get().unwrap_or_else(|| Period::around(today))
    }

    /// Les tickets terminés du projet, sous-tickets compris.
    fn done(&self) -> Vec<TicketData> {
        let Some(board) = self.board.get() else {
            return Vec::new();
        };
        board
            .done()
            .iter::<Ticket>()
            .flatten()
            .map(|ticket| ticket.data().clone())
            .collect()
    }

    /// Redessine la frise : ses repères, puis une ligne par ticket.
    pub(super) fn render(&self) {
        let today = self.today();
        let period = self.shown_period(today);
        let now = period.today(today);

        self.months.clear();
        for (at, name) in period.months() {
            let label = gtk::Label::new(Some(&name));
            label.add_css_class("month");
            self.months.place(&label, at, false);
        }

        self.weeks.clear();
        self.lines.clear();
        for (at, number) in period.weeks(today) {
            if let Some(number) = number {
                let label = gtk::Label::new(Some(&number.to_string()));
                label.add_css_class("week");
                // Le numéro d'un lundi s'efface sous « Aujourd'hui ».
                self.weeks.place(&label, at, true);
            }
            let line = gtk::Box::default();
            line.add_css_class("week-line");
            self.lines.place(&line, at, false);
        }
        if let Some(at) = now {
            let label = gtk::Label::new(Some("Aujourd'hui"));
            label.add_css_class("week");
            label.add_css_class("today");
            self.weeks.place(&label, at, false);
            let line = gtk::Box::default();
            line.add_css_class("today-line");
            self.lines.place(&line, at, false);
        }

        while let Some(row) = self.rows.first_child() {
            self.rows.remove(&row);
        }
        let rows = plan::rows(&self.done(), period, &self.unfolded.borrow(), today);
        for row in &rows {
            self.rows.append(&TimelineRow::new(row, now));
        }
        self.empty.set_visible(rows.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::{DONE, PROJECT, TODO, id, labels, statuses, ticket};
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    /// Un projet dont un ticket terminé a deux sous-tickets terminés.
    async fn project() -> MockServer {
        let api = server().await;
        let days = |start: &str, end: &str| {
            json!({
                "startDate": format!("2026-{start}T11:00:00.000Z"),
                "endDate": format!("2026-{end}T11:00:00.000Z"),
            })
        };
        let under = |parent: u32, mut more: serde_json::Value| {
            more["parentId"] = json!(id(parent));
            more
        };
        let tickets = json!([
            ticket(1, "Design system", DONE, 1, days("12-01", "12-21")),
            ticket(2, "Schéma de la base", DONE, 0, days("11-03", "11-12")),
            ticket(3, "Composants", DONE, 1, under(1, days("12-11", "12-17"))),
            ticket(
                4,
                "Direction artistique",
                DONE,
                0,
                under(1, days("12-01", "12-10"))
            ),
            ticket(5, "Pas fini", TODO, 0, under(1, json!({}))),
            ticket(6, "À faire", TODO, 0, json!({})),
        ]);
        for (route, body) in [
            ("/v1/statuses".to_owned(), statuses()),
            (format!("/v1/projects/{PROJECT}/labels"), labels()),
            (format!("/v1/projects/{PROJECT}/tickets"), tickets),
        ] {
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(&api)
                .await;
        }
        api
    }

    /// Les tickets des lignes affichées, dans l'ordre.
    fn shown(imp: &Timeline) -> Vec<String> {
        let mut ids = Vec::new();
        let mut child = imp.rows.first_child();
        while let Some(widget) = child {
            child = widget.next_sibling();
            if let Some(row) = widget.downcast_ref::<TimelineRow>() {
                ids.push(row.ticket_id());
            }
        }
        ids
    }

    #[gtk::test]
    fn the_period_of_a_day_is_shown_on_request() {
        let api = prepare(project());
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            let timeline: super::super::Timeline = glib::Object::new();
            let imp = timeline.imp();
            let today = NaiveDate::from_ymd_opt(2026, 12, 28).expect("un jour qui existe");
            imp.today.set(Some(today));
            timeline.setup(&board);
            board.open(PROJECT).await;

            // Un jour déjà à l'écran : la période reste celle du jour.
            timeline.show_day(today, None);
            assert_eq!(imp.period.get(), None);
            assert_eq!(shown(imp), [id(2), id(1)]);

            // Un jour ancien : sa période, la carte dépliée sur ses
            // sous-tickets.
            let old = NaiveDate::from_ymd_opt(2026, 3, 4).expect("un jour qui existe");
            timeline.show_day(old, Some(&id(1)));
            let period = imp.period.get().expect("une autre période");
            assert!(period.holds(old));
            assert!(!period.holds(today));
            assert!(imp.unfolded.borrow().contains(&id(1)));
        });
    }

    #[gtk::test]
    fn the_timeline_shows_finished_tickets_in_their_period() {
        let api = prepare(project());
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            let timeline: super::super::Timeline = glib::Object::new();
            let imp = timeline.imp();
            imp.today.set(NaiveDate::from_ymd_opt(2026, 12, 28));
            timeline.setup(&board);
            // Rien n'est lu : les contours tiennent la place de la frise.
            assert_eq!(imp.views.visible_child_name().as_deref(), Some("loading"));
            assert!(imp.contours.first_child().is_some());
            board.open(PROJECT).await;
            assert_eq!(imp.views.visible_child_name().as_deref(), Some("frise"));

            // Du plus ancien au plus récent, sans ce qui reste à faire.
            assert_eq!(shown(imp), [id(2), id(1)]);
            assert!(!imp.empty.is_visible());

            // Déplié, un ticket montre ses sous-tickets terminés, dans le temps.
            let act = |name: &str, target: Option<&str>| {
                timeline
                    .activate_action(name, target.map(|id| id.to_variant()).as_ref())
                    .expect("la frise connaît cette action");
            };
            act("timeline.toggle", Some(&id(1)));
            assert_eq!(shown(imp), [id(2), id(1), id(4), id(3)]);
            act("timeline.toggle", Some(&id(1)));
            assert_eq!(shown(imp), [id(2), id(1)]);

            // Quatre semaines plus tôt : décembre est encore là. Douze : plus rien.
            act("timeline.earlier", None);
            assert_eq!(shown(imp), [id(2), id(1)]);
            act("timeline.earlier", None);
            act("timeline.earlier", None);
            assert!(shown(imp).is_empty() && imp.empty.is_visible());
            act("timeline.later", None);
            assert_eq!(shown(imp), [id(2)]);
            act("timeline.today", None);
            assert_eq!(shown(imp), [id(2), id(1)]);

            // Un autre projet repart de la période du jour, tout replié.
            act("timeline.toggle", Some(&id(1)));
            act("timeline.earlier", None);
            timeline.reset();
            assert_eq!(imp.period.get(), None);
            assert_eq!(shown(imp), [id(2), id(1)]);
        });
    }
}
