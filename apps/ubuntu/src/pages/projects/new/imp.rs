use std::cell::{Cell, OnceCell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use chrono::NaiveDate;
use gtk::glib;

use crate::dates;
use crate::models::{NewProject, Stack};
use crate::services::projects::{Projects, matching_stacks, web_address};
use crate::ui;
use crate::ui::form::tell;

const NO_NAME: &str = "Le nom est obligatoire";
const INCOMPLETE_ADDRESS: &str = "Adresse incomplète : elle commence par https://";
pub(super) const FAILURE: &str = "Le projet n'a pas pu être créé";
/// Ce que le champ du début montre sans jour choisi.
const NO_START: &str = "Choisir";

/// Les champs à corriger avant de créer le projet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub name: bool,
    pub github: bool,
}

/// Vérifie une saisie avant de l'envoyer. Seul le nom est obligatoire ;
/// l'adresse du dépôt est complète ou absente.
pub fn check(
    name: &str,
    color: &str,
    github: &str,
    stacks: &[Stack],
    started: Option<NaiveDate>,
) -> Result<NewProject, Refusal> {
    let name = name.trim();
    match web_address(github) {
        Ok(github) if !name.is_empty() => Ok(NewProject {
            name: name.to_owned(),
            color: color.to_owned(),
            github,
            stacks: stacks.iter().map(|stack| stack.id.clone()).collect(),
            started,
        }),
        address => Err(Refusal {
            name: name.is_empty(),
            github: address.is_err(),
        }),
    }
}

type Created = Box<dyn Fn(&str)>;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/new_project_dialog.ui")]
pub struct NewProjectDialog {
    #[template_child]
    pub(super) name_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) name_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) colors: TemplateChild<ui::Planets>,
    #[template_child]
    pub(super) github_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) github_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) stacks: TemplateChild<adw::WrapBox>,
    #[template_child]
    stacks_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    stacks_panel: TemplateChild<gtk::Popover>,
    #[template_child]
    pub(super) stack_search: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) stack_rows: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) start_value: TemplateChild<gtk::Label>,
    #[template_child]
    start_panel: TemplateChild<gtk::Popover>,
    #[template_child]
    pub(super) month: TemplateChild<ui::Month>,
    #[template_child]
    pub(super) status: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) create_button: TemplateChild<gtk::Button>,

    projects: OnceCell<Projects>,
    /// Les technologies connues, et celles choisies, dans l'ordre du choix.
    pub(super) catalog: RefCell<Vec<Stack>>,
    pub(super) chosen: RefCell<Vec<Stack>>,
    pub(super) started: Cell<Option<NaiveDate>>,
    /// La création est partie : un second « Créer » ne fait rien.
    creating: Cell<bool>,
    pub(super) created: RefCell<Option<Created>>,
}

#[glib::object_subclass]
impl ObjectSubclass for NewProjectDialog {
    const NAME: &'static str = "OverkillNewProjectDialog";
    type Type = super::NewProjectDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        ui::Month::ensure_type();
        ui::Planets::ensure_type();
        klass.bind_template();
        // La croix et « Annuler », comme Échap, ferment sans rien créer.
        klass.install_action("new-project.close", None, |dialog, _, _| {
            dialog.imp().dismiss();
        });
        klass.install_action("new-project.create", None, |dialog, _, _| {
            dialog.imp().create();
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for NewProjectDialog {}
impl WidgetImpl for NewProjectDialog {}
impl AdwDialogImpl for NewProjectDialog {}

impl NewProjectDialog {
    pub(super) fn setup(&self, projects: &Projects) {
        self.projects
            .set(projects.clone())
            .expect("la fenêtre n'est configurée qu'une fois");
        self.start_value.set_label(NO_START);
        // La première couleur libre est déjà choisie.
        self.colors
            .show(&projects.colors(None), projects.free_color());

        // Une erreur s'efface dès que son champ est repris. Entrée crée.
        for (entry, error) in [
            (&*self.name_entry, &*self.name_error),
            (&*self.github_entry, &*self.github_error),
        ] {
            let error = error.clone();
            entry.connect_changed(move |_| tell(&error, None));
            entry.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.create()
            ));
        }
        self.setup_stacks();
        self.setup_start();
        self.fill_stacks();

        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[strong]
            projects,
            async move {
                if let Some(catalog) = projects.catalog().await {
                    imp.catalog.replace(catalog);
                    imp.fill_picker();
                }
            }
        ));
        // La saisie commence par le nom.
        self.obj().set_focus(Some(&*self.name_entry));
    }

    fn dismiss(&self) {
        if self.obj().root().is_some() {
            self.obj().close();
        }
    }

    /// Crée le projet si la saisie est complète. Sinon, l'erreur s'écrit
    /// sous son champ et la modale reste ouverte.
    pub(super) fn create(&self) {
        if self.creating.get() {
            return;
        }
        let checked = check(
            &self.name_entry.text(),
            &self.colors.selected().unwrap_or_default(),
            &self.github_entry.text(),
            &self.chosen.borrow(),
            self.started.get(),
        );
        let new = match checked {
            Ok(new) => new,
            Err(refusal) => {
                tell(&self.name_error, refusal.name.then_some(NO_NAME));
                tell(
                    &self.github_error,
                    refusal.github.then_some(INCOMPLETE_ADDRESS),
                );
                if refusal.name {
                    self.name_entry.grab_focus();
                } else {
                    self.github_entry.grab_focus();
                }
                return;
            }
        };
        let Some(projects) = self.projects.get().cloned() else {
            return;
        };
        self.set_creating(true);
        tell(&self.status, None);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                match projects.create(new).await {
                    Ok(id) => {
                        imp.dismiss();
                        let created = imp.created.take();
                        if let Some(created) = created {
                            created(&id);
                        }
                    }
                    Err(_) => {
                        imp.set_creating(false);
                        tell(&imp.status, Some(FAILURE));
                    }
                }
            }
        ));
    }

    fn set_creating(&self, creating: bool) {
        self.creating.set(creating);
        self.create_button.set_sensitive(!creating);
    }

    fn setup_stacks(&self) {
        self.stacks_panel.connect_show(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                imp.stack_search.set_text("");
                imp.fill_picker();
                imp.stack_search.grab_focus();
            }
        ));
        self.stack_search.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.fill_picker()
        ));
        // Entrée crée la technologie cherchée, ou coche la seule trouvée.
        self.stack_search.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                let query = imp.stack_search.text();
                let (only, create) = {
                    let catalog = imp.catalog.borrow();
                    let (found, create) = matching_stacks(&catalog, &query);
                    let only = match found.as_slice() {
                        [only] => Some((*only).clone()),
                        _ => None,
                    };
                    (only, create)
                };
                if create {
                    imp.create_stack();
                } else if let Some(only) = only {
                    let chosen = imp.has_stack(&only.id);
                    imp.set_stack(&only.id, !chosen);
                    imp.fill_picker();
                }
            }
        ));
    }

    fn has_stack(&self, id: &str) -> bool {
        self.chosen.borrow().iter().any(|stack| stack.id == id)
    }

    /// Ajoute ou retire une technologie du futur projet.
    pub(super) fn set_stack(&self, id: &str, chosen: bool) {
        let known = self
            .catalog
            .borrow()
            .iter()
            .find(|stack| stack.id == id)
            .cloned();
        {
            let mut stacks = self.chosen.borrow_mut();
            stacks.retain(|stack| stack.id != id);
            if let (true, Some(stack)) = (chosen, known) {
                stacks.push(stack);
            }
        }
        self.fill_stacks();
    }

    /// Crée la technologie cherchée et l'ajoute au futur projet.
    pub(super) fn create_stack(&self) {
        let Some(projects) = self.projects.get().cloned() else {
            return;
        };
        let title = self.stack_search.text().trim().to_owned();
        if title.is_empty() {
            return;
        }
        self.stack_search.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let created = projects.create_stack(&title).await;
                imp.stack_search.set_sensitive(true);
                let Some(stack) = created else {
                    tell(&imp.status, Some("La technologie n'a pas pu être créée"));
                    return;
                };
                {
                    let mut catalog = imp.catalog.borrow_mut();
                    catalog.push(stack.clone());
                    catalog.sort_by_key(|stack| stack.title.to_lowercase());
                }
                tell(&imp.status, None);
                imp.set_stack(&stack.id, true);
                imp.stack_search.set_text("");
                imp.fill_picker();
                imp.stack_search.grab_focus();
            }
        ));
    }

    /// Les étiquettes des technologies choisies, avant « Ajouter ».
    fn fill_stacks(&self) {
        let button: gtk::Widget = self.stacks_button.get().upcast();
        let mut chips = Vec::new();
        let mut child = self.stacks.first_child();
        while let Some(current) = child {
            child = current.next_sibling();
            if current != button {
                chips.push(current);
            }
        }
        for chip in chips {
            self.stacks.remove(&chip);
        }
        let mut last: Option<gtk::Widget> = None;
        for stack in self.chosen.borrow().iter() {
            let remove = gtk::Button::builder()
                .icon_name("ph-x-symbolic")
                .tooltip_text(format!("Retirer {}", stack.title))
                .valign(gtk::Align::Center)
                .build();
            remove.set_widget_name(&stack.id);
            remove.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |remove| {
                    imp.set_stack(&remove.widget_name(), false);
                    imp.fill_picker();
                }
            ));
            let chip = gtk::Box::default();
            chip.add_css_class("stack-chip");
            chip.append(&gtk::Label::new(Some(&stack.title)));
            chip.append(&remove);
            self.stacks.insert_child_after(&chip, last.as_ref());
            last = Some(chip.upcast());
        }
    }

    /// La liste à cocher du panneau, selon la recherche.
    pub(super) fn fill_picker(&self) {
        while let Some(row) = self.stack_rows.first_child() {
            self.stack_rows.remove(&row);
        }
        let catalog = self.catalog.borrow().clone();
        let query = self.stack_search.text();
        let (found, create) = matching_stacks(&catalog, &query);
        for stack in found {
            let name = gtk::Label::builder()
                .label(&stack.title)
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            let check = gtk::Image::from_icon_name("ph-check-symbolic");
            check.add_css_class("check");
            let content = gtk::Box::default();
            content.append(&ui::dot(&stack.color, 10));
            content.append(&name);
            content.append(&check);
            let row = gtk::ToggleButton::builder()
                .child(&content)
                .active(self.has_stack(&stack.id))
                .build();
            row.add_css_class("menu-row");
            row.set_widget_name(&stack.id);
            row.connect_toggled(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |row| imp.set_stack(&row.widget_name(), row.is_active())
            ));
            self.stack_rows.append(&row);
        }
        if create {
            let content = gtk::Box::default();
            content.append(&gtk::Image::from_icon_name("ph-plus-symbolic"));
            content.append(&gtk::Label::new(Some(&format!(
                "Créer « {} »",
                query.trim()
            ))));
            let row = gtk::Button::builder().child(&content).build();
            row.add_css_class("menu-row");
            row.add_css_class("create");
            row.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.create_stack()
            ));
            self.stack_rows.append(&row);
        }
        if self.stack_rows.first_child().is_none() {
            let none = gtk::Label::builder()
                .label("Aucune technologie")
                .xalign(0.0)
                .build();
            none.add_css_class("muted");
            none.add_css_class("none");
            self.stack_rows.append(&none);
        }
    }

    fn setup_start(&self) {
        self.start_panel.connect_show(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                let today = dates::today();
                imp.month.show(imp.started.get(), None, today, today);
            }
        ));
        self.month.connect_picked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |day| {
                imp.set_started(day);
                imp.start_panel.popdown();
            }
        ));
    }

    /// Le jour où le projet commence.
    pub(super) fn set_started(&self, day: NaiveDate) {
        self.started.set(Some(day));
        self.start_value.set_label(&dates::short_dated(day));
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const CREATED: &str = "00000000-0000-4000-8000-0000000000f1";
    const RUST: &str = "00000000-0000-4000-8000-0000000000e3";
    const GTK: &str = "00000000-0000-4000-8000-0000000000e4";
    const ZIG: &str = "00000000-0000-4000-8000-0000000000e5";

    fn stack(id: &str, title: &str) -> Value {
        json!({ "id": id, "title": title, "slug": title.to_lowercase(), "color": "#CE7B4A" })
    }

    /// Un catalogue de deux technologies. Créer un projet répond `created`.
    async fn creation_server(created: u16) -> MockServer {
        let api = server().await;
        let project = json!({
            "id": CREATED,
            "color": "copper",
            "position": 0,
            "coverUrl": null,
            "githubUrl": null,
            "prodUrl": null,
            "startDate": null,
            "endDate": null,
            "isPublic": false,
            "isFeatured": false,
            "stackIds": [],
            "translations": [
                { "languageCode": "fr", "slug": "atlas", "title": "Atlas", "metaTitle": null, "metaDescription": null },
            ],
            "createdAt": "2026-12-31T00:00:00.000Z",
            "updatedAt": "2026-12-31T00:00:00.000Z",
        });
        for (route, body) in [
            (
                "/v1/stacks",
                json!([stack(RUST, "Rust"), stack(GTK, "GTK 4")]),
            ),
            ("/v1/projects", json!([project.clone()])),
            ("/v1/statuses", json!([])),
        ] {
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(&api)
                .await;
        }
        for route in ["tickets", "labels"] {
            Mock::given(method("GET"))
                .and(path(format!("/v1/projects/{CREATED}/{route}")))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
                .mount(&api)
                .await;
        }
        Mock::given(method("POST"))
            .and(path("/v1/projects"))
            .respond_with(ResponseTemplate::new(created).set_body_json(project))
            .mount(&api)
            .await;
        Mock::given(method("POST"))
            .and(path("/v1/stacks"))
            .respond_with(ResponseTemplate::new(201).set_body_json(stack(ZIG, "Zig")))
            .mount(&api)
            .await;
        api
    }

    /// La modale, une fois le catalogue lu.
    async fn dialog(api: &MockServer) -> (super::super::NewProjectDialog, Projects) {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let projects = Projects::new(&session);
        let dialog = super::super::NewProjectDialog::new(&projects);
        until(|| !dialog.imp().catalog.borrow().is_empty()).await;
        (dialog, projects)
    }

    async fn until(done: impl Fn() -> bool) {
        for _ in 0..200 {
            if done() {
                return;
            }
            glib::timeout_future(std::time::Duration::from_millis(10)).await;
        }
        panic!("la modale n'a pas abouti");
    }

    fn texts(root: &impl IsA<gtk::Widget>) -> Vec<String> {
        let mut found = Vec::new();
        let mut stack = vec![root.as_ref().clone()];
        while let Some(widget) = stack.pop() {
            if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                found.push(label.label().to_string());
            }
            let mut children = Vec::new();
            let mut child = widget.first_child();
            while let Some(current) = child {
                child = current.next_sibling();
                children.push(current);
            }
            stack.extend(children.into_iter().rev());
        }
        found
    }

    /// Le nom des technologies choisies, dans l'ordre de leurs étiquettes.
    fn chips(imp: &NewProjectDialog) -> Vec<String> {
        let mut found = Vec::new();
        let mut child = imp.stacks.first_child();
        while let Some(current) = child {
            if current.has_css_class("stack-chip") {
                found.extend(texts(&current));
            }
            child = current.next_sibling();
        }
        found
    }

    /// Le corps de la demande de création envoyée à l'API.
    async fn sent(api: &MockServer) -> Vec<Value> {
        api.received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .filter(|request| {
                request.method.as_str() == "POST" && request.url.path() == "/v1/projects"
            })
            .map(|request| request.body_json::<Value>().unwrap_or(Value::Null))
            .collect()
    }

    #[test]
    fn only_the_name_is_required() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 1);
        let rust = Stack {
            id: RUST.to_owned(),
            title: "Rust".to_owned(),
            color: "#CE7B4A".to_owned(),
        };
        let new = check("  Atlas ", "olive", "", &[], None).expect("un nom suffit");
        assert_eq!(
            (new.name.as_str(), new.github, new.started),
            ("Atlas", None, None)
        );
        let new = check(
            "Atlas",
            "blue",
            " https://github.com/moi/atlas ",
            &[rust],
            day,
        )
        .expect("une fiche complète");
        assert_eq!(
            new.github.map(|address| address.to_string()).as_deref(),
            Some("https://github.com/moi/atlas")
        );
        assert_eq!((new.stacks, new.started), (vec![RUST.to_owned()], day));

        let refused = |name, github| check(name, "blue", github, &[], None).expect_err("un refus");
        assert_eq!(
            refused("  ", ""),
            Refusal {
                name: true,
                github: false
            }
        );
        assert_eq!(
            refused("Atlas", "github.com/moi"),
            Refusal {
                name: false,
                github: true
            }
        );
        assert_eq!(
            refused("", "ftp://x"),
            Refusal {
                name: true,
                github: true
            }
        );
    }

    #[gtk::test]
    fn an_error_is_written_under_its_field() {
        let api = prepare(creation_server(201));
        on_gtk_loop(async {
            let (dialog, _) = dialog(&api).await;
            let imp = dialog.imp();
            imp.github_entry.set_text("github.com/moi");
            imp.create();
            assert!(imp.name_error.is_visible() && imp.github_error.is_visible());
            assert_eq!(imp.name_error.label(), NO_NAME);
            assert_eq!(imp.github_error.label(), INCOMPLETE_ADDRESS);
            assert!(sent(&api).await.is_empty());

            // Reprendre un champ efface son erreur.
            imp.name_entry.set_text("Atlas");
            assert!(!imp.name_error.is_visible() && imp.github_error.is_visible());
            imp.github_entry.set_text("");
            assert!(!imp.github_error.is_visible());
        });
    }

    #[gtk::test]
    fn the_first_free_color_is_already_chosen() {
        let api = prepare(creation_server(201));
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let projects = Projects::new(&session);
            // Un projet cuivre existe déjà : le bleu, premier de la rangée,
            // est libre.
            projects.load().await;
            let dialog = super::super::NewProjectDialog::new(&projects);
            let imp = dialog.imp();
            assert_eq!(imp.colors.selected().as_deref(), Some("blue"));
            assert_eq!(imp.colors.hint("blue").as_deref(), Some("Bleu"));
            assert_eq!(
                imp.colors.hint("copper").as_deref(),
                Some("Cuivre, déjà pris par Atlas")
            );

            // Sans autre choix, c'est elle qui part avec le projet.
            imp.name_entry.set_text("Boussole");
            imp.create();
            let mut posted = Vec::new();
            for _ in 0..200 {
                posted = sent(&api).await;
                if !posted.is_empty() {
                    break;
                }
                glib::timeout_future(std::time::Duration::from_millis(10)).await;
            }
            assert_eq!(posted, [json!({ "name": "Boussole", "color": "blue" })]);
        });
    }

    #[gtk::test]
    fn a_project_is_created_with_what_is_filled() {
        let api = prepare(creation_server(201));
        on_gtk_loop(async {
            let (dialog, projects) = dialog(&api).await;
            let imp = dialog.imp();
            let created = std::rc::Rc::new(RefCell::new(None));
            dialog.connect_created(glib::clone!(
                #[strong]
                created,
                move |id| {
                    created.replace(Some(id.to_owned()));
                }
            ));

            imp.name_entry.set_text(" Atlas ");
            imp.colors.pick("olive");
            imp.github_entry.set_text("https://github.com/moi/atlas");
            // Le catalogue, par ordre alphabétique, puis deux choix.
            assert_eq!(texts(&*imp.stack_rows), ["GTK 4", "Rust"]);
            imp.set_stack(RUST, true);
            imp.set_stack(GTK, true);
            assert_eq!(chips(imp), ["Rust", "GTK 4"]);
            imp.set_stack(RUST, false);
            assert_eq!(chips(imp), ["GTK 4"]);
            assert_eq!(imp.start_value.label(), NO_START);
            imp.month
                .pick(NaiveDate::from_ymd_opt(2026, 12, 1).unwrap());
            assert_eq!(imp.start_value.label(), "1er déc. 2026");

            imp.create();
            until(|| created.borrow().is_some()).await;
            assert_eq!(created.borrow().as_deref(), Some(CREATED));
            assert_eq!(
                sent(&api).await,
                [json!({
                    "name": "Atlas",
                    "color": "olive",
                    "githubUrl": "https://github.com/moi/atlas",
                    "stackIds": [GTK],
                    "startDate": "2026-12-01",
                })]
            );
            // La liste est relue : le projet s'y trouve.
            assert!(projects.find(CREATED).is_some());
        });
    }

    #[gtk::test]
    fn a_searched_technology_is_created_and_chosen() {
        let api = prepare(creation_server(201));
        on_gtk_loop(async {
            let (dialog, _) = dialog(&api).await;
            let imp = dialog.imp();
            imp.stack_search.set_text("Zig");
            assert_eq!(texts(&*imp.stack_rows), ["Créer « Zig »"]);
            imp.create_stack();
            until(|| imp.chosen.borrow().len() == 1).await;
            assert_eq!(chips(imp), ["Zig"]);
            assert_eq!(imp.stack_search.text(), "");
            assert_eq!(texts(&*imp.stack_rows), ["GTK 4", "Rust", "Zig"]);
        });
    }

    #[gtk::test]
    fn a_refused_creation_keeps_the_dialog_open() {
        let api = prepare(creation_server(500));
        on_gtk_loop(async {
            let (dialog, _) = dialog(&api).await;
            let imp = dialog.imp();
            let created = std::rc::Rc::new(Cell::new(false));
            dialog.connect_created(glib::clone!(
                #[strong]
                created,
                move |_| created.set(true)
            ));
            imp.name_entry.set_text("Atlas");
            imp.create();
            assert!(!imp.create_button.is_sensitive());
            until(|| imp.status.is_visible()).await;
            assert_eq!(imp.status.label(), FAILURE);
            // Le nom saisi reste, « Créer » se propose de nouveau.
            assert!(imp.create_button.is_sensitive() && !created.get());
            assert_eq!(imp.name_entry.text(), "Atlas");
        });
    }
}
