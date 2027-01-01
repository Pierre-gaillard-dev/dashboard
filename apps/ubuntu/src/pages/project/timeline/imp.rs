use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::panel::TimelinePanel;
use super::plan::{self, Period};
use super::row::TimelineRow;
use crate::dates;
use crate::models::{Ticket, TicketData};
use crate::pages::attempt::attempt;
use crate::services::board::{Board, LoadState};
use crate::ui::{self, Rail};

/// Ce qui suit l'ouverture d'un ticket, par son identifiant.
type Opened = Box<dyn Fn(&str)>;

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
    #[template_child]
    stage: TemplateChild<gtk::Overlay>,
    #[template_child]
    pub(super) panel: TemplateChild<TimelinePanel>,

    /// Dit une action faite, avec « Annuler », ou une action refusée.
    pub(super) toast: ui::Toast,
    /// Le ticket ouvert dans le panneau.
    pub(super) opened: RefCell<Option<String>>,
    pub(super) opened_run: RefCell<Option<Opened>>,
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
        TimelinePanel::ensure_type();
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
        // Un clic sur le ticket déjà ouvert referme le panneau.
        klass.install_action(
            "timeline.open",
            Some(glib::VariantTy::STRING),
            |timeline, _, id| {
                if let Some(id) = id.and_then(|id| id.get::<String>()) {
                    timeline.imp().open(id);
                }
            },
        );
        klass.install_action("timeline.close", None, |timeline, _, _| {
            timeline.imp().close();
        });
        klass.install_action("timeline.reopen", None, |timeline, _, _| {
            timeline.imp().reopen();
        });
        klass.install_action("timeline.archive", None, |timeline, _, _| {
            timeline.imp().archive();
        });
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

        // Échap ferme le panneau.
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, _| {
                if key == gtk::gdk::Key::Escape && imp.opened.borrow().is_some() {
                    imp.close();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        ));
        self.obj().add_controller(keys);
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
        // Le toast : « Annuler » défait la dernière action, et une action
        // refusée s'efface dès qu'une autre part.
        self.stage.add_overlay(self.toast.widget());
        self.toast.connect_undo(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || imp.undo()
        ));
        let toast = self.toast.clone();
        board.link().connect_called(move || toast.dismiss_refusal());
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
        self.opened.replace(None);
        self.toast.hide();
        self.render();
    }

    /// Montre la période de `day`, la carte `unfolded` dépliée sur ses
    /// sous-tickets, le ticket `opened` ouvert dans le panneau.
    pub(super) fn show_day(
        &self,
        day: chrono::NaiveDate,
        unfolded: Option<&str>,
        opened: Option<&str>,
    ) {
        if !self.shown_period(self.today()).holds(day) {
            self.period.set(Some(Period::around(day)));
        }
        if let Some(card) = unfolded {
            self.unfolded.borrow_mut().insert(card.to_owned());
        }
        if let Some(opened) = opened {
            self.opened.replace(Some(opened.to_owned()));
        }
        self.render();
    }

    /// Ouvre un ticket dans le panneau, ou le referme s'il y est déjà.
    fn open(&self, id: String) {
        if self.opened.borrow().as_deref() == Some(id.as_str()) {
            self.close();
            return;
        }
        self.opened.replace(Some(id.clone()));
        self.render();
        if self.opened.borrow().is_none() {
            return;
        }
        if let Some(run) = &*self.opened_run.borrow() {
            run(&id);
        }
        // La ligne a été refaite : le clavier reste sur le ticket, ou
        // arrive dans le panneau si sa ligne n'est pas à l'écran.
        if !self.focus_row(&id, false) {
            self.panel.focus();
        }
    }

    fn close(&self) {
        let Some(id) = self.opened.take() else {
            return;
        };
        self.render();
        self.focus_row(&id, false);
    }

    /// Rend le clavier à la ligne d'un ticket : à sa flèche (`fold`) ou à
    /// son nom. Faux si la ligne n'est pas affichée.
    fn focus_row(&self, id: &str, fold: bool) -> bool {
        let mut child = self.rows.first_child();
        while let Some(widget) = child {
            child = widget.next_sibling();
            if let Some(row) = widget.downcast_ref::<TimelineRow>()
                && row.ticket_id() == id
            {
                let button = if fold {
                    row.fold_button()
                } else {
                    row.name_button()
                };
                return button.is_some_and(|button| button.grab_focus());
            }
        }
        false
    }

    /// Lance une action sur le tableau. Refusée, le toast la nomme ;
    /// acceptée, il dit `told` et propose de l'annuler.
    fn act<Fut>(
        &self,
        refusal: &'static str,
        told: Option<&'static str>,
        action: impl Fn(Board) -> Fut + 'static,
    ) where
        Fut: Future<Output = bool> + 'static,
    {
        let Some(board) = self.board.get().cloned() else {
            return;
        };
        let toast = self.toast.clone();
        attempt(
            &board.link(),
            &self.toast,
            refusal,
            move || action(board.clone()),
            move |done| {
                if let (true, Some(told)) = (done, told) {
                    toast.show(told, true);
                }
            },
        );
    }

    /// Le rond coché : le ticket ouvert repart en cours et quitte la frise.
    fn reopen(&self) {
        let Some(id) = self.opened.borrow().clone() else {
            return;
        };
        self.act(
            "Le ticket n'a pas été remis en cours",
            Some("Ticket remis en cours"),
            move |board| {
                let id = id.clone();
                async move { board.reopen(&id).await }
            },
        );
    }

    fn archive(&self) {
        let Some(id) = self.opened.borrow().clone() else {
            return;
        };
        self.act(
            "Le ticket n'a pas été archivé",
            Some("Ticket archivé"),
            move |board| {
                let id = id.clone();
                async move { board.set_archived(&id, true).await }
            },
        );
    }

    /// Défait la dernière action : « Annuler », dans le toast.
    fn undo(&self) {
        self.toast.hide();
        self.act("L'action n'a pas été annulée", None, |board| async move {
            board.undo().await
        });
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
        self.focus_row(&id, true);
    }

    fn shown_period(&self, today: chrono::NaiveDate) -> Period {
        self.period.get().unwrap_or_else(|| Period::around(today))
    }

    /// Vrai une fois les tickets du projet lus.
    fn read(&self) -> bool {
        self.board
            .get()
            .is_some_and(|board| board.state() == LoadState::Ready)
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
        let done = self.done();
        // Le ticket ouvert a pu quitter la frise : le panneau se referme.
        let sheet = {
            let opened = self.opened.borrow();
            opened
                .as_deref()
                .and_then(|id| plan::sheet(&done, id, today))
        };
        match &sheet {
            Some(sheet) => self.panel.show(sheet, today),
            // Tant que les tickets ne sont pas lus, le ticket demandé attend.
            None if self.read() => {
                self.opened.replace(None);
            }
            None => {}
        }
        self.panel.set_visible(sheet.is_some());

        let opened = self.opened.borrow().clone();
        let rows = plan::rows(&done, period, &self.unfolded.borrow(), today);
        for row in &rows {
            self.rows
                .append(&TimelineRow::new(row, now, opened.as_deref()));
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
    use crate::services::board::tests::{DOING, DONE, PROJECT, TODO, id, labels, statuses, ticket};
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

    /// La frise du projet, ses tickets lus, au 28 décembre 2026.
    async fn frise(api: &MockServer) -> super::super::Timeline {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let board = Board::new(&session);
        let timeline: super::super::Timeline = glib::Object::new();
        timeline
            .imp()
            .today
            .set(NaiveDate::from_ymd_opt(2026, 12, 28));
        timeline.setup(&board);
        board.open(PROJECT).await;
        timeline
    }

    /// Les textes d'un widget et de ce qu'il contient, dans l'ordre, sans
    /// ce qui est caché.
    fn texts(widget: &impl IsA<gtk::Widget>) -> Vec<String> {
        let mut found = Vec::new();
        let mut child = widget.as_ref().first_child();
        while let Some(current) = child {
            child = current.next_sibling();
            if !current.get_visible() {
                continue;
            }
            match current.downcast_ref::<gtk::Label>() {
                Some(label) => found.push(label.label().to_string()),
                None => found.extend(texts(&current)),
            }
        }
        found
    }

    fn act(timeline: &super::super::Timeline, name: &str, target: Option<&str>) {
        timeline
            .activate_action(name, target.map(|id| id.to_variant()).as_ref())
            .expect("la frise connaît cette action");
    }

    async fn until(done: impl AsyncFn() -> bool) {
        for _ in 0..200 {
            if done().await {
                return;
            }
            glib::timeout_future(std::time::Duration::from_millis(10)).await;
        }
        panic!("l'attente a expiré");
    }

    #[gtk::test]
    fn a_finished_ticket_opens_in_the_panel() {
        let api = prepare(project());
        on_gtk_loop(async {
            let timeline = frise(&api).await;
            let imp = timeline.imp();
            let opened = std::rc::Rc::new(RefCell::new(Vec::new()));
            timeline.connect_opened({
                let opened = opened.clone();
                move |ticket| opened.borrow_mut().push(ticket.to_owned())
            });
            assert!(!imp.panel.get_visible());
            // Fermée, la frise date ses tickets.
            assert_eq!(
                texts(&*imp.rows),
                [
                    "Schéma de la base",
                    "3 – 12 nov.",
                    "Design system",
                    "1 – 21 déc."
                ]
            );

            act(&timeline, "timeline.open", Some(&id(1)));
            assert!(imp.panel.get_visible());
            assert_eq!(*opened.borrow(), [id(1)]);
            assert_eq!(
                texts(&*imp.panel),
                [
                    "Design system",
                    "Feature",
                    "Aucune",
                    "Début",
                    "1er décembre",
                    "Fin",
                    "21 décembre",
                    "Durée",
                    "21 jours",
                    "Sous-tickets",
                    "2",
                    "Direction artistique",
                    "1 – 10 déc.",
                    "Composants",
                    "11 – 17 déc.",
                ]
            );
            // Les dates quittent la frise, et la ligne garde sa sélection.
            assert_eq!(texts(&*imp.rows), ["Schéma de la base", "Design system"]);
            let selected = |id: &str| {
                let mut child = imp.rows.first_child();
                while let Some(widget) = child {
                    child = widget.next_sibling();
                    if let Some(row) = widget.downcast_ref::<TimelineRow>()
                        && row.ticket_id() == id
                    {
                        return row
                            .name_button()
                            .is_some_and(|name| name.has_css_class("selected"));
                    }
                }
                false
            };
            assert!(selected(&id(1)) && !selected(&id(2)));

            // Un sous-ticket s'ouvre dans le même panneau, et rappelle son
            // parent. Il ne s'archive pas seul.
            act(&timeline, "timeline.open", Some(&id(4)));
            assert_eq!(
                texts(&*imp.panel),
                [
                    "Design system",
                    "Direction artistique",
                    "Feature",
                    "Aucune",
                    "Début",
                    "1er décembre",
                    "Fin",
                    "10 décembre",
                    "Durée",
                    "10 jours",
                ]
            );
            assert!(!imp.panel.offers_archive());
            assert_eq!(*opened.borrow(), [id(1), id(4)]);

            // Un autre ticket change le panneau, le même le referme.
            act(&timeline, "timeline.open", Some(&id(2)));
            assert_eq!(texts(&*imp.panel)[0], "Schéma de la base");
            assert!(imp.panel.offers_archive());
            act(&timeline, "timeline.open", Some(&id(2)));
            assert!(!imp.panel.get_visible());
            assert_eq!(texts(&*imp.rows).len(), 4);

            // Un ticket que la frise n'a pas ne s'ouvre pas.
            act(&timeline, "timeline.open", Some(&id(6)));
            assert!(!imp.panel.get_visible());
            assert_eq!(opened.borrow().len(), 3);

            // La croix ferme, et un autre projet repart fermé.
            act(&timeline, "timeline.open", Some(&id(1)));
            act(&timeline, "timeline.close", None);
            assert!(!imp.panel.get_visible());
            act(&timeline, "timeline.open", Some(&id(1)));
            timeline.reset();
            assert!(!imp.panel.get_visible());
        });
    }

    #[gtk::test]
    fn the_opened_ticket_goes_back_in_progress_or_to_the_archives() {
        let api = prepare(async {
            let api = project().await;
            Mock::given(method("POST"))
                .and(path(format!("/v1/tickets/{}/move", id(2))))
                .and(wiremock::matchers::body_json(json!({ "statusId": DOING })))
                .respond_with(ResponseTemplate::new(200).set_body_json(ticket(
                    2,
                    "Schéma de la base",
                    DOING,
                    0,
                    json!({}),
                )))
                .expect(1)
                .mount(&api)
                .await;
            Mock::given(method("PATCH"))
                .and(path(format!("/v1/tickets/{}", id(1))))
                .and(wiremock::matchers::body_json(json!({ "isArchived": true })))
                .respond_with(ResponseTemplate::new(200).set_body_json(ticket(
                    1,
                    "Design system",
                    DONE,
                    1,
                    json!({ "isArchived": true }),
                )))
                .expect(1)
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let timeline = frise(&api).await;
            let imp = timeline.imp();
            // Sans ticket ouvert, le rond n'a rien à remettre en cours.
            act(&timeline, "timeline.reopen", None);

            act(&timeline, "timeline.open", Some(&id(2)));
            act(&timeline, "timeline.reopen", None);
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Ticket remis en cours");
            assert!(imp.toast.offers_undo());

            act(&timeline, "timeline.open", Some(&id(1)));
            act(&timeline, "timeline.archive", None);
            until(async || imp.toast.text() == "Ticket archivé").await;
            assert!(imp.toast.offers_undo());
        });
    }

    #[gtk::test]
    fn a_ticket_asked_before_the_reading_waits_for_it() {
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
            // La recherche demande un sous-ticket terminé avant la lecture.
            let day = NaiveDate::from_ymd_opt(2026, 12, 10).expect("un jour qui existe");
            timeline.show_day(day, Some(&id(1)), Some(&id(4)));
            assert!(!imp.panel.get_visible());
            board.open(PROJECT).await;
            assert!(imp.panel.get_visible());
            assert_eq!(texts(&*imp.panel)[1], "Direction artistique");
            assert_eq!(shown(imp), [id(2), id(1), id(4), id(3)]);
        });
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
            timeline.show_day(today, None, None);
            assert_eq!(imp.period.get(), None);
            assert_eq!(shown(imp), [id(2), id(1)]);

            // Un jour ancien : sa période, la carte dépliée sur ses
            // sous-tickets.
            let old = NaiveDate::from_ymd_opt(2026, 3, 4).expect("un jour qui existe");
            timeline.show_day(old, Some(&id(1)), None);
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
