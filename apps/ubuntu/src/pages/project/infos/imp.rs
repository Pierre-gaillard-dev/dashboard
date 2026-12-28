use std::cell::{Cell, OnceCell, RefCell};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use crate::dates;
use crate::models::{Project, ProjectInfo, ProjectText};
use crate::services::projects::Projects;
use crate::ui;

/// Ce que la zone de texte de la présentation rappelle sous elle.
const HINT: &str = "Ctrl Entrée enregistre, Échap annule";
const FAILURE: &str = "L'enregistrement n'a pas abouti";

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/infos_tab.ui")]
pub struct InfosTab {
    #[template_child]
    cover: TemplateChild<gtk::Overlay>,
    #[template_child]
    cover_planet: TemplateChild<gtk::Box>,
    #[template_child]
    languages: TemplateChild<gtk::Box>,
    #[template_child]
    description_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    description: TemplateChild<gtk::Label>,
    #[template_child]
    description_edit: TemplateChild<gtk::Box>,
    #[template_child]
    description_view: TemplateChild<gtk::TextView>,
    #[template_child]
    description_hint: TemplateChild<gtk::Label>,
    #[template_child]
    blocs_block: TemplateChild<gtk::Box>,
    #[template_child]
    blocs: TemplateChild<gtk::Box>,
    #[template_child]
    public: TemplateChild<gtk::Switch>,
    #[template_child]
    completeness: TemplateChild<gtk::Label>,
    #[template_child]
    links: TemplateChild<gtk::Box>,
    #[template_child]
    stacks_block: TemplateChild<gtk::Box>,
    #[template_child]
    stacks: TemplateChild<adw::WrapBox>,
    #[template_child]
    started: TemplateChild<gtk::Label>,
    #[template_child]
    ended: TemplateChild<gtk::Label>,

    projects: OnceCell<Projects>,
    project: RefCell<Option<String>>,
    /// La fiche du projet affiché a été lue.
    loaded: Cell<bool>,
    /// La fiche affichée, et la langue de la présentation montrée.
    info: RefCell<ProjectInfo>,
    language: RefCell<Option<String>>,
}

#[glib::object_subclass]
impl ObjectSubclass for InfosTab {
    const NAME: &'static str = "OverkillInfosTab";
    type Type = super::InfosTab;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("infos-tab");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for InfosTab {}
impl WidgetImpl for InfosTab {}
impl BoxImpl for InfosTab {}

fn language_name(code: &str) -> &str {
    match code {
        "fr" => "français",
        "en" => "anglais",
        other => other,
    }
}

/// « Français complet · anglais à compléter ».
fn completeness(texts: &[ProjectText]) -> String {
    let mut text = texts
        .iter()
        .map(|text| {
            let state = if text.complete() {
                "complet"
            } else {
                "à compléter"
            };
            format!("{} {state}", language_name(&text.language))
        })
        .collect::<Vec<_>>()
        .join(" · ");
    if let Some(first) = text.chars().next() {
        text.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
    }
    text
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

impl InfosTab {
    pub(super) fn setup(&self, projects: &Projects) {
        self.projects
            .set(projects.clone())
            .expect("l'onglet n'est configuré qu'une fois");
        self.install_actions();
        self.setup_description_view();
    }

    fn install_actions(&self) {
        let actions = gio::SimpleActionGroup::new();
        let plain = |name: &str, run: fn(&Self)| {
            let action = gio::SimpleAction::new(name, None);
            action.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, _| run(&imp)
            ));
            actions.add_action(&action);
        };
        plain("edit-description", Self::edit_description);
        plain("save-description", Self::save_description);
        plain("cancel-description", Self::close_description);
        self.obj().insert_action_group("infos", Some(&actions));
    }

    /* ───────────── Présentation modifiée sur place ───────────── */

    /// La page de portfolio dans la langue montrée.
    fn shown_text(&self) -> Option<ProjectText> {
        let language = self.language.borrow();
        let info = self.info.borrow();
        info.texts
            .iter()
            .find(|text| Some(&text.language) == language.as_ref())
            .cloned()
    }

    fn edit_description(&self) {
        let Some(text) = self.shown_text() else {
            return;
        };
        self.description_view
            .buffer()
            .set_text(text.description.as_deref().unwrap_or_default());
        self.show_hint(false);
        self.description_stack.set_visible_child_name("edit");
        self.description_view.grab_focus();
    }

    fn close_description(&self) {
        self.description_stack.set_visible_child_name("read");
    }

    fn show_hint(&self, failed: bool) {
        self.description_hint
            .set_label(if failed { FAILURE } else { HINT });
        if failed {
            self.description_hint.add_css_class("failure");
            self.description_hint.remove_css_class("muted");
            self.description_hint
                .announce(FAILURE, gtk::AccessibleAnnouncementPriority::Medium);
        } else {
            self.description_hint.remove_css_class("failure");
            self.description_hint.add_css_class("muted");
        }
    }

    /// Enregistre la présentation dans la langue montrée. Un échec laisse la
    /// zone de texte ouverte : rien de ce qui a été saisi n'est perdu.
    fn save_description(&self) {
        let (Some(projects), Some(id), Some(text)) = (
            self.projects.get().cloned(),
            self.project.borrow().clone(),
            self.shown_text(),
        ) else {
            return;
        };
        let description = ui::text_edit::content(&self.description_view);
        if text.description.as_deref().unwrap_or_default() == description {
            self.close_description();
            return;
        }
        self.description_edit.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let saved = projects.set_description(&id, &text, &description).await;
                imp.description_edit.set_sensitive(true);
                // Un autre projet a pu s'ouvrir pendant l'enregistrement.
                if imp.project.borrow().as_deref() != Some(id.as_str()) {
                    return;
                }
                if !saved {
                    imp.show_hint(true);
                    imp.description_view.grab_focus();
                    return;
                }
                // Le nouveau texte est montré tout de suite, puis la fiche relue.
                let mut info = imp.info.borrow().clone();
                if let Some(page) = info
                    .texts
                    .iter_mut()
                    .find(|page| page.language == text.language)
                {
                    page.description = Some(description).filter(|text| !text.is_empty());
                }
                imp.close_description();
                imp.fill(&info);
                imp.loaded.set(false);
                imp.load();
            }
        ));
    }

    /// Ctrl Entrée enregistre, Échap annule. La saisie s'arrête à la longueur
    /// que l'API accepte, et efface le rappel d'un échec.
    fn setup_description_view(&self) {
        ui::text_edit::connect_keys(
            &self.description_view,
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.save_description()
            ),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.close_description()
            ),
        );
        self.description_view.buffer().connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |buffer| {
                // Le texte en trop est retiré après coup : le modifier ici
                // invaliderait l'insertion en cours.
                if buffer.char_count() > ProjectText::DESCRIPTION_MAX {
                    let buffer = buffer.clone();
                    glib::idle_add_local_once(move || {
                        let mut from = buffer.iter_at_offset(ProjectText::DESCRIPTION_MAX);
                        buffer.delete(&mut from, &mut buffer.end_iter());
                    });
                }
                if imp.description_hint.has_css_class("failure") {
                    imp.show_hint(false);
                }
            }
        ));
    }

    pub(super) fn show(&self, project: &Project) {
        self.project.replace(Some(project.id()));
        self.loaded.set(false);
        self.language.replace(None);
        self.close_description();
        for color in ["blue", "copper", "teal"] {
            self.cover.remove_css_class(&format!("cover-{color}"));
            self.cover_planet
                .remove_css_class(&format!("planet-{color}"));
        }
        self.cover
            .add_css_class(&format!("cover-{}", project.color()));
        self.cover_planet
            .add_css_class(&format!("planet-{}", project.color()));
        self.fill(&ProjectInfo::default());
    }

    pub(super) fn load(&self) {
        let (Some(projects), Some(id)) = (self.projects.get(), self.project.borrow().clone())
        else {
            return;
        };
        if self.loaded.replace(true) {
            return;
        }
        let projects = projects.clone();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let info = projects.info(&id).await;
                // Un autre projet a pu s'ouvrir pendant la lecture.
                if imp.project.borrow().as_deref() != Some(id.as_str()) {
                    return;
                }
                match info {
                    Some(info) => imp.fill(&info),
                    None => imp.loaded.set(false),
                }
            }
        ));
    }

    fn fill(&self, info: &ProjectInfo) {
        // Le français d'abord : c'est la langue par défaut.
        let mut texts = info.texts.clone();
        texts.sort_by_key(|text| text.language != "fr");
        self.info.replace(ProjectInfo {
            texts: texts.clone(),
            ..info.clone()
        });
        self.fill_texts(&texts);
        self.public.set_active(info.public);
        self.completeness.set_label(&completeness(&texts));

        clear(&self.blocs);
        for bloc in &info.blocs {
            let (icon, kind) = match bloc.kind.as_str() {
                "video" => ("ph-play-symbolic", "Vidéo"),
                "demo" => ("ph-globe-symbolic", "Démo"),
                "carousel" => ("ph-image-symbolic", "Images"),
                _ => ("ph-text-align-left-symbolic", "Texte"),
            };
            let name = gtk::Label::builder()
                .label(&bloc.title)
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            name.add_css_class("name");
            let kind = gtk::Label::new(Some(kind));
            kind.add_css_class("t-caption");
            kind.add_css_class("muted");
            let row = gtk::Box::default();
            row.add_css_class("bloc");
            row.append(&gtk::Image::from_icon_name(icon));
            row.append(&name);
            row.append(&kind);
            self.blocs.append(&row);
        }
        self.blocs_block.set_visible(!info.blocs.is_empty());

        clear(&self.links);
        self.links.append(&link(
            "ph-github-logo-symbolic",
            "Ouvrir le dépôt GitHub",
            "Aucun dépôt GitHub",
            info.github_url.as_deref(),
        ));
        self.links.append(&link(
            "ph-globe-symbolic",
            "Ouvrir le site",
            "Aucun lien vers le site",
            info.site_url.as_deref(),
        ));

        while let Some(chip) = self.stacks.first_child() {
            self.stacks.remove(&chip);
        }
        for stack in &info.stacks {
            let chip = gtk::Label::new(Some(stack));
            chip.add_css_class("stack-chip");
            self.stacks.append(&chip);
        }
        self.stacks_block.set_visible(!info.stacks.is_empty());

        let today = dates::today();
        let day = |day: Option<chrono::NaiveDate>, none: &str| {
            day.map(|day| dates::long(day, today))
                .unwrap_or_else(|| none.to_owned())
        };
        self.started.set_label(&day(info.started, "Non renseigné"));
        self.ended.set_label(&day(info.ended, "En cours"));
    }

    /// Un onglet par langue, qui montre la présentation dans cette langue.
    /// La langue déjà montrée le reste quand la fiche est relue.
    fn fill_texts(&self, texts: &[ProjectText]) {
        clear(&self.languages);
        let kept = self.language.borrow().clone();
        let chosen = texts
            .iter()
            .find(|text| Some(&text.language) == kept.as_ref())
            .or(texts.first())
            .map(|text| text.language.clone());

        let mut first: Option<gtk::ToggleButton> = None;
        for text in texts {
            let tab = gtk::ToggleButton::with_label(&text.language.to_uppercase());
            tab.add_css_class("tab");
            tab.set_group(first.as_ref());
            tab.set_active(Some(&text.language) == chosen.as_ref());
            let language = text.language.clone();
            tab.connect_toggled(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |tab| {
                    if tab.is_active() {
                        // Une autre langue : la saisie en cours est abandonnée.
                        imp.close_description();
                        imp.show_language(Some(&language));
                    }
                }
            ));
            self.languages.append(&tab);
            first.get_or_insert(tab);
        }
        self.show_language(chosen.as_deref());
    }

    fn show_language(&self, language: Option<&str>) {
        self.language.replace(language.map(str::to_owned));
        match self.shown_text().and_then(|text| text.description) {
            Some(description) => {
                self.description.set_label(&description);
                self.description.remove_css_class("none");
            }
            None => {
                self.description.set_label("Pas encore de description.");
                self.description.add_css_class("none");
            }
        }
    }
}

/// Un lien du projet : un bouton carré, son icône seule, qui l'ouvre. Son
/// nom est dans l'infobulle et pour les lecteurs d'écran. Sans adresse, un
/// « + » en pointillés tient sa place : rien n'ajoute encore un lien.
fn link(icon: &str, open: &str, missing: &str, url: Option<&str>) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(if url.is_some() {
            icon
        } else {
            "ph-plus-symbolic"
        })
        .tooltip_text(if url.is_some() { open } else { missing })
        .sensitive(url.is_some())
        .build();
    button.add_css_class("link-tile");
    button.update_property(&[gtk::accessible::Property::Label(if url.is_some() {
        open
    } else {
        missing
    })]);
    let Some(url) = url else {
        button.add_css_class("missing");
        return button;
    };
    let url = url.to_owned();
    button.connect_clicked(move |button| {
        let window = button.root().and_downcast::<gtk::Window>();
        gtk::UriLauncher::new(&url).launch(window.as_ref(), gtk::gio::Cancellable::NONE, |_| {});
    });
    button
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::PROJECT;
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const FRENCH: &str = "Un tableau de bord.";

    /// Un projet dont seule la page française a une présentation. L'API rend
    /// l'anglais en premier : l'onglet montre quand même le français.
    fn project(french: &str) -> Value {
        json!({
            "id": PROJECT,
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
                { "languageCode": "en", "slug": "overkill", "title": "Overkill", "metaTitle": null, "metaDescription": null },
                { "languageCode": "fr", "slug": "overkill", "title": "Overkill", "metaTitle": "Overkill, le tableau de bord", "metaDescription": french },
            ],
            "createdAt": "2026-01-01T00:00:00.000Z",
            "updatedAt": "2026-01-01T00:00:00.000Z",
            "blocs": [],
        })
    }

    /// Un faux serveur qui rend le projet, puis `after` une fois la fiche lue
    /// une première fois.
    async fn project_server(after: &str) -> MockServer {
        let api = server().await;
        Mock::given(method("GET"))
            .and(path("/v1/stacks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&api)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/v1/projects/{PROJECT}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(project(FRENCH)))
            .up_to_n_times(1)
            .mount(&api)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/v1/projects/{PROJECT}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(project(after)))
            .mount(&api)
            .await;
        api
    }

    async fn accept_saves(api: &MockServer, language: &str) {
        Mock::given(method("PUT"))
            .and(path(format!(
                "/v1/projects/{PROJECT}/translations/{language}"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(project(FRENCH)))
            .mount(api)
            .await;
    }

    /// Laisse tourner la boucle jusqu'à ce que `done` soit vrai.
    async fn until(done: impl AsyncFn() -> bool) {
        for _ in 0..200 {
            if done().await {
                return;
            }
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        panic!("l'attente a expiré");
    }

    /// L'onglet du projet, sa fiche lue.
    async fn tab(api: &MockServer) -> super::super::InfosTab {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let tab: super::super::InfosTab = glib::Object::new();
        tab.setup(&Projects::new(&session));
        tab.show(&Project::new(PROJECT, "Overkill", "blue"));
        tab.load();
        until(async || tab.imp().description.label() == FRENCH).await;
        tab
    }

    /// Les pages enregistrées : la langue, puis le corps envoyé.
    async fn saves(api: &MockServer) -> Vec<(String, Value)> {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.method.as_str() == "PUT")
            .filter_map(|request| {
                let language = request.url.path().rsplit('/').next()?.to_owned();
                Some((language, request.body_json().ok()?))
            })
            .collect()
    }

    fn act(tab: &super::super::InfosTab, action: &str) {
        WidgetExt::activate_action(tab, action, None).expect("l'action existe");
    }

    fn page(tab: &super::super::InfosTab) -> Option<glib::GString> {
        tab.imp().description_stack.visible_child_name()
    }

    #[gtk::test]
    fn the_presentation_is_saved_with_the_rest_of_its_page() {
        let api = prepare(async {
            let api = project_server("Un tableau de bord personnel.").await;
            accept_saves(&api, "fr").await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert_eq!(page(&tab).as_deref(), Some("read"));

            act(&tab, "infos.edit-description");
            assert_eq!(page(&tab).as_deref(), Some("edit"));
            assert_eq!(ui::text_edit::content(&imp.description_view), FRENCH);

            // Un texte inchangé n'est pas envoyé, un texte annulé non plus.
            act(&tab, "infos.save-description");
            assert_eq!(page(&tab).as_deref(), Some("read"));
            act(&tab, "infos.edit-description");
            imp.description_view.buffer().set_text("Abandonné.");
            act(&tab, "infos.cancel-description");
            assert_eq!(imp.description.label(), FRENCH);

            act(&tab, "infos.edit-description");
            imp.description_view
                .buffer()
                .set_text(" Un tableau de bord personnel.\n");
            act(&tab, "infos.save-description");
            until(async || page(&tab).as_deref() == Some("read")).await;
            assert_eq!(imp.description.label(), "Un tableau de bord personnel.");
            assert_eq!(
                saves(&api).await,
                [(
                    "fr".to_owned(),
                    json!({
                        "slug": "overkill",
                        "title": "Overkill",
                        "metaTitle": "Overkill, le tableau de bord",
                        "metaDescription": "Un tableau de bord personnel.",
                    })
                )]
            );
        });
    }

    #[gtk::test]
    fn a_failed_save_keeps_what_was_typed() {
        // Aucune route n'accepte l'enregistrement.
        let api = prepare(project_server(FRENCH));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            act(&tab, "infos.edit-description");
            assert_eq!(imp.description_hint.label(), HINT);
            imp.description_view.buffer().set_text("Refusé.");
            act(&tab, "infos.save-description");
            until(async || imp.description_hint.label() == FAILURE).await;
            assert_eq!(page(&tab).as_deref(), Some("edit"));
            assert_eq!(ui::text_edit::content(&imp.description_view), "Refusé.");

            // Reprendre la saisie efface le rappel de l'échec.
            imp.description_view.buffer().set_text("Refusé encore.");
            assert_eq!(imp.description_hint.label(), HINT);
        });
    }

    #[gtk::test]
    fn each_language_has_its_own_presentation() {
        let api = prepare(async {
            let api = project_server(FRENCH).await;
            accept_saves(&api, "en").await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // Changer de langue abandonne la saisie en cours.
            act(&tab, "infos.edit-description");
            let english = imp
                .languages
                .last_child()
                .and_downcast::<gtk::ToggleButton>()
                .expect("l'anglais est le second onglet");
            english.set_active(true);
            assert_eq!(page(&tab).as_deref(), Some("read"));
            assert_eq!(imp.description.label(), "Pas encore de description.");

            // La saisie s'arrête à la longueur que l'API accepte.
            act(&tab, "infos.edit-description");
            imp.description_view.buffer().set_text(&"é".repeat(600));
            until(async || imp.description_view.buffer().char_count() == 500).await;

            imp.description_view.buffer().set_text("A dashboard.");
            act(&tab, "infos.save-description");
            until(async || !saves(&api).await.is_empty()).await;
            assert_eq!(
                saves(&api).await,
                [(
                    "en".to_owned(),
                    json!({
                        "slug": "overkill",
                        "title": "Overkill",
                        "metaTitle": null,
                        "metaDescription": "A dashboard.",
                    })
                )]
            );
        });
    }
}
