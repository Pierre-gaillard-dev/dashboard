use std::cell::{Cell, OnceCell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

use crate::models::{BlocDraft, BlocText, ProjectBloc};
use crate::services::projects::{Projects, web_address};
use crate::ui;
use crate::ui::form::tell;

const NO_TITLE: &str = "Le titre est obligatoire";
const NO_CONTENT: &str = "Le contenu est obligatoire";
const INCOMPLETE_ADDRESS: &str = "Adresse incomplète : elle commence par https://";
pub(super) const FAILURE: &str = "L'enregistrement n'a pas abouti";
/// Ce qu'un bouton pose quand rien n'est sélectionné.
const PLACEHOLDER: &str = "texte";

/// Pourquoi un bloc ne peut pas être enregistré, et dans quelle langue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// La langue à montrer : celle où il manque quelque chose.
    pub language: String,
    pub title: bool,
    pub content: bool,
    pub url: bool,
}

/// Vérifie une saisie avant de l'envoyer. Une langue commencée doit avoir
/// son titre et son contenu ; si aucune ne l'est, c'est la langue montrée
/// qui doit être écrite. Une démo ou une vidéo a une adresse complète.
pub fn check(draft: &BlocDraft, shown: &str) -> Option<Refusal> {
    let started: Vec<&BlocText> = draft.texts.iter().filter(|text| text.started()).collect();
    let unfinished = match started.iter().find(|text| !text.complete()) {
        Some(text) => Some(text.language.clone()),
        None if started.is_empty() => Some(shown.to_owned()),
        None => None,
    };
    let missing = |field: fn(&BlocText) -> &String| {
        unfinished
            .as_deref()
            .and_then(|language| draft.text(language))
            .is_some_and(|text| field(text).trim().is_empty())
    };
    let url = draft.embeds() && !matches!(web_address(&draft.url), Ok(Some(_)));
    if unfinished.is_none() && !url {
        return None;
    }
    Some(Refusal {
        title: missing(|text| &text.title),
        content: missing(|text| &text.content),
        language: unfinished.unwrap_or_else(|| shown.to_owned()),
        url,
    })
}

/// Ce qu'un bouton de mise en forme pose : au début de la ligne, ou autour
/// de la sélection.
fn tool(name: &str) -> Option<(&'static str, &'static str, bool)> {
    Some(match name {
        "heading" => ("## ", "", true),
        "list" => ("- ", "", true),
        "bold" => ("**", "**", false),
        "italic" => ("*", "*", false),
        "link" => ("[", "](https://)", false),
        "code" => ("`", "`", false),
        _ => return None,
    })
}

type Changed = Box<dyn Fn(&BlocDraft, bool)>;
type Done = Box<dyn Fn(bool)>;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/bloc_dialog.ui")]
pub struct BlocDialog {
    #[template_child]
    pub(super) title_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) languages: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) title_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) url_field: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) url_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) url_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) content_view: TemplateChild<gtk::TextView>,
    #[template_child]
    content_hint: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) embed: TemplateChild<gtk::Box>,
    #[template_child]
    embed_icon: TemplateChild<gtk::Image>,
    #[template_child]
    pub(super) embed_address: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) preview: TemplateChild<ui::Markdown>,
    #[template_child]
    pub(super) preview_none: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) content_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) status: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) save_button: TemplateChild<gtk::Button>,

    projects: OnceCell<Projects>,
    project: RefCell<String>,
    /// Ce qui est saisi, et le bloc tel que l'API le garde.
    pub(super) draft: RefCell<Option<BlocDraft>>,
    saved: RefCell<Option<ProjectBloc>>,
    /// La langue montrée.
    pub(super) language: RefCell<String>,
    /// Le code pose des valeurs : leurs signaux ne sont pas une saisie.
    filling: Cell<bool>,
    saving: Cell<bool>,
    pub(super) changed: RefCell<Option<Changed>>,
    pub(super) done: RefCell<Option<Done>>,
}

#[glib::object_subclass]
impl ObjectSubclass for BlocDialog {
    const NAME: &'static str = "OverkillBlocDialog";
    type Type = super::BlocDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        ui::Markdown::ensure_type();
        klass.bind_template();
        // La croix, comme Échap, garde la saisie.
        klass.install_action("bloc.close", None, |dialog, _, _| dialog.imp().dismiss());
        klass.install_action("bloc.cancel", None, |dialog, _, _| dialog.imp().cancel());
        klass.install_action("bloc.save", None, |dialog, _, _| dialog.imp().save());
        klass.install_action(
            "bloc.format",
            Some(glib::VariantTy::STRING),
            |dialog, _, name| {
                if let Some(name) = name.and_then(glib::Variant::str) {
                    dialog.imp().format(name);
                }
            },
        );
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for BlocDialog {}
impl WidgetImpl for BlocDialog {}
impl AdwDialogImpl for BlocDialog {}

impl BlocDialog {
    pub(super) fn setup(
        &self,
        projects: &Projects,
        project: &str,
        draft: BlocDraft,
        saved: Option<ProjectBloc>,
    ) {
        self.projects
            .set(projects.clone())
            .expect("la fenêtre n'est configurée qu'une fois");
        self.project.replace(project.to_owned());
        self.obj().set_title(&draft.title());

        self.url_field.set_visible(draft.embeds());
        self.embed.set_visible(draft.embeds());
        self.embed_icon.set_icon_name(Some(if draft.kind == "demo" {
            "ph-browser-symbolic"
        } else {
            "ph-play-symbolic"
        }));
        self.filling.set(true);
        self.url_entry.set_text(&draft.url);
        self.filling.set(false);

        let first = draft
            .texts
            .first()
            .map(|text| text.language.clone())
            .unwrap_or_default();
        let languages: Vec<String> = draft
            .texts
            .iter()
            .map(|text| text.language.clone())
            .collect();
        self.draft.replace(Some(draft));
        self.saved.replace(saved);
        self.fill_languages(&languages, &first);
        self.connect_fields();
        self.show_language(&first);
        self.show_address();
        self.show_status();
        self.title_entry.grab_focus();
    }

    /// Les onglets des langues : celle de `shown` est active.
    fn fill_languages(&self, languages: &[String], shown: &str) {
        let mut first: Option<gtk::ToggleButton> = None;
        for language in languages {
            let tab = gtk::ToggleButton::with_label(&language.to_uppercase());
            tab.add_css_class("tab");
            tab.set_widget_name(language);
            tab.set_group(first.as_ref());
            tab.set_active(language == shown);
            let language = language.clone();
            tab.connect_toggled(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |tab| {
                    if tab.is_active() {
                        imp.show_language(&language);
                    }
                }
            ));
            self.languages.append(&tab);
            first.get_or_insert(tab);
        }
    }

    fn connect_fields(&self) {
        self.title_entry.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |entry| {
                let title = entry.text().to_string();
                imp.write(&imp.title_error, |text| text.title = title);
            }
        ));
        self.url_entry.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |entry| {
                if imp.filling.get() {
                    return;
                }
                if let Some(draft) = imp.draft.borrow_mut().as_mut() {
                    draft.url = entry.text().to_string();
                }
                tell(&imp.url_error, None);
                imp.show_address();
                imp.typed();
            }
        ));
        self.content_view.buffer().connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |buffer| {
                // Le texte en trop est retiré après coup : le modifier ici
                // invaliderait l'insertion en cours.
                if buffer.char_count() > BlocText::CONTENT_MAX {
                    let buffer = buffer.clone();
                    glib::idle_add_local_once(move || {
                        let mut from = buffer.iter_at_offset(BlocText::CONTENT_MAX);
                        buffer.delete(&mut from, &mut buffer.end_iter());
                    });
                    return;
                }
                let content = buffer
                    .text(&buffer.start_iter(), &buffer.end_iter(), false)
                    .to_string();
                imp.show_preview(&content);
                imp.write(&imp.content_error, |text| text.content = content);
            }
        ));

        // Entrée enregistre depuis un champ d'une ligne, Ctrl Entrée depuis
        // le texte. Échap ferme en gardant la saisie.
        for entry in [&*self.title_entry, &*self.url_entry] {
            entry.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.save()
            ));
        }
        ui::text_edit::connect_keys(
            &self.content_view,
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.save()
            ),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.dismiss()
            ),
        );
    }

    /// Une saisie dans la langue montrée : `change` l'écrit, l'erreur du
    /// champ s'efface.
    fn write(&self, error: &gtk::Label, change: impl FnOnce(&mut BlocText)) {
        if self.filling.get() {
            return;
        }
        let language = self.language.borrow().clone();
        if let Some(text) = self
            .draft
            .borrow_mut()
            .as_mut()
            .and_then(|draft| draft.text_mut(&language))
        {
            change(text);
        }
        tell(error, None);
        self.typed();
    }

    /// Après une saisie : l'état en bas, puis la fiche qui garde le brouillon.
    fn typed(&self) {
        self.show_status();
        let draft = self.draft.borrow().clone();
        if let (Some(draft), Some(changed)) = (draft, self.changed.borrow().as_ref()) {
            self.obj().set_title(&draft.title());
            changed(&draft, self.dirty());
        }
    }

    /// La saisie diffère de ce qui est enregistré.
    pub(super) fn dirty(&self) -> bool {
        let draft = self.draft.borrow();
        let Some(draft) = draft.as_ref() else {
            return false;
        };
        match self.saved.borrow().as_ref() {
            Some(saved) => {
                let languages: Vec<String> = draft
                    .texts
                    .iter()
                    .map(|text| text.language.clone())
                    .collect();
                *draft != BlocDraft::of(saved, &languages)
            }
            None => true,
        }
    }

    fn show_status(&self) {
        self.status.remove_css_class("failure");
        self.status.set_label(if self.dirty() {
            "Non enregistré"
        } else {
            "Enregistré"
        });
    }

    /// Montre le titre et le contenu d'une langue.
    pub(super) fn show_language(&self, language: &str) {
        self.language.replace(language.to_owned());
        let text = self
            .draft
            .borrow()
            .as_ref()
            .and_then(|draft| draft.text(language).cloned());
        let Some(text) = text else {
            return;
        };
        self.filling.set(true);
        self.title_entry.set_text(&text.title);
        self.content_view.buffer().set_text(&text.content);
        self.filling.set(false);
        self.show_preview(&text.content);
        for error in [&*self.title_error, &*self.content_error] {
            tell(error, None);
        }
        // L'onglet suit quand la langue change sans clic.
        let mut tab = self.languages.first_child();
        while let Some(widget) = tab {
            tab = widget.next_sibling();
            if let Some(toggle) = widget.downcast_ref::<gtk::ToggleButton>()
                && widget.widget_name() == language
                && !toggle.is_active()
            {
                toggle.set_active(true);
            }
        }
    }

    fn show_preview(&self, content: &str) {
        self.preview.show(content);
        let empty = content.trim().is_empty();
        self.preview_none.set_visible(empty);
        self.content_hint.set_visible(content.is_empty());
    }

    /// L'emplacement de la page intégrée : son adresse, sans la charger.
    fn show_address(&self) {
        let address = self.url_entry.text();
        let address = address.trim();
        self.embed_address.set_label(if address.is_empty() {
            "Adresse à renseigner"
        } else {
            address
        });
    }

    /// Pose la mise en forme d'un bouton : au début de la ligne du curseur,
    /// ou autour de la sélection. Sans sélection, un mot à remplacer est
    /// posé et sélectionné.
    pub(super) fn format(&self, name: &str) {
        let Some((before, after, line)) = tool(name) else {
            return;
        };
        let buffer = self.content_view.buffer();
        let (mut start, mut end) = buffer.selection_bounds().unwrap_or_else(|| {
            let cursor = buffer.iter_at_mark(&buffer.get_insert());
            (cursor, cursor)
        });
        buffer.begin_user_action();
        if line {
            let Some(mut at) = buffer.iter_at_line(start.line()) else {
                buffer.end_user_action();
                return;
            };
            buffer.insert(&mut at, before);
        } else {
            let from = start.offset();
            let selected = buffer.text(&start, &end, false).to_string();
            let inner = if selected.is_empty() {
                PLACEHOLDER
            } else {
                &selected
            };
            buffer.delete(&mut start, &mut end);
            buffer.insert(&mut start, &format!("{before}{inner}{after}"));
            let inner_start = from + before.chars().count() as i32;
            let inner_end = inner_start + inner.chars().count() as i32;
            if selected.is_empty() {
                buffer.select_range(
                    &buffer.iter_at_offset(inner_start),
                    &buffer.iter_at_offset(inner_end),
                );
            } else {
                buffer.place_cursor(&buffer.iter_at_offset(inner_end));
            }
        }
        buffer.end_user_action();
        self.content_view.grab_focus();
    }

    /// Ferme la fenêtre, si elle est affichée.
    fn dismiss(&self) {
        if self.obj().root().is_some() {
            self.obj().close();
        }
    }

    /// « Annuler » : la saisie est abandonnée.
    fn cancel(&self) {
        if let Some(done) = self.done.borrow().as_ref() {
            done(false);
        }
        self.dismiss();
    }

    /// Enregistre les langues écrites et ferme. Ce qui manque est dit sous
    /// son champ, dans la langue concernée.
    pub(super) fn save(&self) {
        if self.saving.get() {
            return;
        }
        let Some(draft) = self.draft.borrow().clone() else {
            return;
        };
        let shown = self.language.borrow().clone();
        if let Some(refusal) = check(&draft, &shown) {
            if refusal.language != shown {
                self.show_language(&refusal.language);
            }
            tell(&self.title_error, refusal.title.then_some(NO_TITLE));
            tell(&self.content_error, refusal.content.then_some(NO_CONTENT));
            tell(&self.url_error, refusal.url.then_some(INCOMPLETE_ADDRESS));
            return;
        }
        if !self.dirty() {
            self.dismiss();
            return;
        }
        let Some(projects) = self.projects.get().cloned() else {
            return;
        };
        let project = self.project.borrow().clone();
        let saved = self.saved.borrow().clone();
        self.saving.set(true);
        self.save_button.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let done = projects.save_bloc(&project, &draft, saved.as_ref()).await;
                imp.saving.set(false);
                imp.save_button.set_sensitive(true);
                if !done {
                    imp.status.set_label(FAILURE);
                    imp.status.add_css_class("failure");
                    imp.status
                        .announce(FAILURE, gtk::AccessibleAnnouncementPriority::Medium);
                    return;
                }
                if let Some(done) = imp.done.borrow().as_ref() {
                    done(true);
                }
                imp.dismiss();
            }
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const PROJECT: &str = "00000000-0000-4000-8000-0000000000a1";
    const BLOC: &str = "00000000-0000-4000-8000-0000000000c1";

    fn languages() -> Vec<String> {
        vec!["fr".to_owned(), "en".to_owned()]
    }

    fn text(language: &str, title: &str, content: &str) -> BlocText {
        BlocText {
            language: language.to_owned(),
            title: title.to_owned(),
            content: content.to_owned(),
        }
    }

    /// Un bloc enregistré, écrit en français seulement.
    fn saved(kind: &str) -> ProjectBloc {
        ProjectBloc {
            id: BLOC.to_owned(),
            title: "Pourquoi".to_owned(),
            kind: kind.to_owned(),
            integration_url: (kind != "text").then(|| "https://exemple.fr/demo".to_owned()),
            texts: vec![text("fr", "Pourquoi", "Un **texte**.")],
        }
    }

    /// Un faux serveur qui accepte tout appel sur un bloc.
    async fn bloc_server(status: u16) -> MockServer {
        let api = server().await;
        let bloc = json!({
            "id": BLOC,
            "projectId": PROJECT,
            "kind": "text",
            "position": 0,
            "integrationUrl": null,
            "translations": [{ "languageCode": "fr", "title": "Pourquoi", "content": "Un texte." }],
            "createdAt": "2026-01-01T00:00:00.000Z",
            "updatedAt": "2026-01-01T00:00:00.000Z",
        });
        for verb in ["POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .and(path_regex("^/v1/(blocs|projects)/.*"))
                .respond_with(ResponseTemplate::new(status).set_body_json(bloc.clone()))
                .mount(&api)
                .await;
        }
        api
    }

    async fn dialog(
        api: &MockServer,
        draft: BlocDraft,
        saved: Option<ProjectBloc>,
    ) -> super::super::BlocDialog {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        super::super::BlocDialog::new(&Projects::new(&session), PROJECT, draft, saved)
    }

    /// Ce que l'app a envoyé : le verbe, le chemin, puis le corps.
    async fn sent(api: &MockServer) -> Vec<(String, String, Value)> {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| !request.url.path().starts_with("/v1/auth"))
            .map(|request| {
                (
                    request.method.to_string(),
                    request.url.path().trim_start_matches("/v1").to_owned(),
                    request.body_json().unwrap_or(Value::Null),
                )
            })
            .collect()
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

    fn act(dialog: &super::super::BlocDialog, action: &str) {
        WidgetExt::activate_action(dialog, action, None).expect("l'action existe");
    }

    fn content(dialog: &super::super::BlocDialog) -> String {
        let buffer = dialog.imp().content_view.buffer();
        buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), false)
            .to_string()
    }

    fn english(dialog: &super::super::BlocDialog) -> gtk::ToggleButton {
        dialog
            .imp()
            .languages
            .last_child()
            .and_downcast()
            .expect("l'anglais est le second onglet")
    }

    #[test]
    fn a_started_language_needs_its_title_and_its_content() {
        let mut draft = BlocDraft::new("nouveau-1", "text", &languages());
        let refusal = |language: &str, title, content, url| {
            Some(Refusal {
                language: language.to_owned(),
                title,
                content,
                url,
            })
        };
        // Rien d'écrit : c'est la langue montrée qui est demandée.
        assert_eq!(check(&draft, "en"), refusal("en", true, true, false));

        // Une seule langue suffit, l'autre peut rester vide.
        draft.texts[0] = text("fr", "Titre", "Contenu");
        assert_eq!(check(&draft, "en"), None);

        // Une langue commencée doit être finie, même si elle n'est pas montrée.
        draft.texts[1] = text("en", "  ", "Content");
        assert_eq!(check(&draft, "fr"), refusal("en", true, false, false));
        draft.texts[1] = text("en", "Title", "");
        assert_eq!(check(&draft, "fr"), refusal("en", false, true, false));
        draft.texts[1] = text("en", "Title", "Content");
        assert_eq!(check(&draft, "fr"), None);

        // Une démo a une adresse complète.
        draft.kind = "demo".to_owned();
        assert_eq!(check(&draft, "fr"), refusal("fr", false, false, true));
        draft.url = "exemple.fr".to_owned();
        assert_eq!(check(&draft, "fr"), refusal("fr", false, false, true));
        draft.url = "https://exemple.fr/demo".to_owned();
        assert_eq!(check(&draft, "fr"), None);
    }

    #[gtk::test]
    fn the_preview_follows_what_is_typed() {
        let api = prepare(bloc_server(200));
        on_gtk_loop(async {
            let saved = saved("text");
            let dialog = dialog(&api, BlocDraft::of(&saved, &languages()), Some(saved)).await;
            let imp = dialog.imp();
            let heard = std::rc::Rc::new(RefCell::new(Vec::new()));
            dialog.connect_draft_changed(glib::clone!(
                #[strong]
                heard,
                move |draft, dirty| heard
                    .borrow_mut()
                    .push((draft.texts[0].content.clone(), dirty))
            ));
            let blocks = || {
                let mut count = 0;
                let mut child = imp.preview.first_child();
                while let Some(widget) = child {
                    child = widget.next_sibling();
                    count += 1;
                }
                count
            };

            assert_eq!(imp.title_entry.text(), "Pourquoi");
            assert_eq!(content(&dialog), "Un **texte**.");
            assert_eq!(imp.status.label(), "Enregistré");
            assert!(!imp.url_field.get_visible() && !imp.embed.get_visible());
            assert_eq!(blocks(), 1);
            assert!(!imp.preview_none.get_visible());

            imp.content_view
                .buffer()
                .set_text("## Titre\n\n- Un\n- Deux");
            assert_eq!(blocks(), 3);
            assert_eq!(imp.status.label(), "Non enregistré");
            // Revenir à ce qui est enregistré n'est plus une saisie à garder.
            assert_eq!(
                heard.borrow().last(),
                Some(&("## Titre\n\n- Un\n- Deux".to_owned(), true))
            );
            imp.content_view.buffer().set_text("Un **texte**.");
            assert_eq!(imp.status.label(), "Enregistré");
            // Poser un texte d'un coup le vide d'abord : seule la fin compte.
            assert_eq!(
                heard.borrow().last(),
                Some(&("Un **texte**.".to_owned(), false))
            );
            let calls = heard.borrow().len();

            // L'autre langue a son titre et son contenu, encore vides.
            english(&dialog).set_active(true);
            assert_eq!(imp.title_entry.text(), "");
            assert_eq!(content(&dialog), "");
            assert!(imp.preview_none.get_visible() && imp.content_hint.get_visible());
            assert_eq!(blocks(), 0);
            // Changer de langue n'est pas une saisie.
            assert_eq!(heard.borrow().len(), calls);
            assert_eq!(imp.status.label(), "Enregistré");
        });
    }

    #[gtk::test]
    fn the_buttons_write_markdown_around_the_selection() {
        let api = prepare(bloc_server(200));
        on_gtk_loop(async {
            let draft = BlocDraft::new("nouveau-1", "text", &languages());
            let dialog = dialog(&api, draft, None).await;
            let buffer = dialog.imp().content_view.buffer();
            let format = |name: &str| {
                WidgetExt::activate_action(&dialog, "bloc.format", Some(&name.to_variant()))
                    .expect("l'action existe");
            };
            let select = |from: i32, to: i32| {
                buffer.select_range(&buffer.iter_at_offset(from), &buffer.iter_at_offset(to));
            };
            let selected = || {
                buffer
                    .selection_bounds()
                    .map(|(start, end)| buffer.text(&start, &end, false).to_string())
            };

            // Autour de la sélection, le curseur après elle.
            buffer.set_text("Les projets été");
            select(4, 11);
            format("bold");
            assert_eq!(content(&dialog), "Les **projets** été");
            assert_eq!(selected(), None);
            assert_eq!(buffer.cursor_position(), 13);
            select(16, 19);
            format("link");
            assert_eq!(content(&dialog), "Les **projets** [été](https://)");

            // Sans sélection, un mot à remplacer est posé et sélectionné.
            buffer.set_text("");
            format("italic");
            assert_eq!(content(&dialog), "*texte*");
            assert_eq!(selected().as_deref(), Some("texte"));
            buffer.set_text("");
            format("code");
            assert_eq!(content(&dialog), "`texte`");

            // Un titre ou une liste se posent au début de la ligne du curseur.
            buffer.set_text("Un\nDeux");
            buffer.place_cursor(&buffer.iter_at_offset(6));
            format("heading");
            assert_eq!(content(&dialog), "Un\n## Deux");
            buffer.place_cursor(&buffer.iter_at_offset(1));
            format("list");
            assert_eq!(content(&dialog), "- Un\n## Deux");
        });
    }

    #[gtk::test]
    fn a_new_bloc_is_created_with_the_languages_written() {
        let api = prepare(bloc_server(201));
        on_gtk_loop(async {
            let draft = BlocDraft::new("nouveau-1", "demo", &languages());
            let dialog = dialog(&api, draft, None).await;
            let imp = dialog.imp();
            let done = std::rc::Rc::new(Cell::new(None));
            dialog.connect_done(glib::clone!(
                #[strong]
                done,
                move |saved| done.set(Some(saved))
            ));
            assert_eq!(imp.status.label(), "Non enregistré");
            assert!(imp.url_field.get_visible() && imp.embed.get_visible());
            assert_eq!(imp.embed_address.label(), "Adresse à renseigner");

            // Rien n'est écrit : chaque manque est dit sous son champ.
            act(&dialog, "bloc.save");
            assert_eq!(imp.title_error.label(), NO_TITLE);
            assert_eq!(imp.content_error.label(), NO_CONTENT);
            assert_eq!(imp.url_error.label(), INCOMPLETE_ADDRESS);
            assert!(sent(&api).await.is_empty());

            // Écrire dans un champ efface son erreur.
            imp.title_entry.set_text(" Essai ");
            assert!(!imp.title_error.get_visible() && imp.content_error.get_visible());
            imp.content_view.buffer().set_text("Une démo.\n");
            imp.url_entry.set_text("https://exemple.fr/demo");
            assert!(!imp.url_error.get_visible());
            assert_eq!(imp.embed_address.label(), "https://exemple.fr/demo");

            // Une langue commencée sans contenu : la fenêtre la montre.
            english(&dialog).set_active(true);
            imp.title_entry.set_text("Trial");
            dialog.imp().show_language("fr");
            act(&dialog, "bloc.save");
            assert_eq!(*imp.language.borrow(), "en");
            assert!(english(&dialog).is_active());
            assert_eq!(imp.content_error.label(), NO_CONTENT);
            assert!(!imp.title_error.get_visible());
            assert!(sent(&api).await.is_empty());
            imp.title_entry.set_text("");

            // Entrée dans le titre enregistre : seul le français est écrit.
            imp.title_entry.emit_activate();
            until(async || done.get().is_some()).await;
            assert_eq!(done.get(), Some(true));
            assert_eq!(
                sent(&api).await,
                [(
                    "POST".to_owned(),
                    format!("/projects/{PROJECT}/blocs"),
                    json!({
                        "kind": "demo",
                        "integrationUrl": "https://exemple.fr/demo",
                        "translations": [
                            { "languageCode": "fr", "title": "Essai", "content": "Une démo." }
                        ],
                    })
                )]
            );
        });
    }

    #[gtk::test]
    fn a_saved_bloc_sends_one_call_per_change() {
        let api = prepare(bloc_server(200));
        on_gtk_loop(async {
            let saved = saved("video");
            let dialog = dialog(&api, BlocDraft::of(&saved, &languages()), Some(saved)).await;
            let imp = dialog.imp();
            let done = std::rc::Rc::new(Cell::new(None));
            dialog.connect_done(glib::clone!(
                #[strong]
                done,
                move |saved| done.set(Some(saved))
            ));
            assert_eq!(imp.url_entry.text(), "https://exemple.fr/demo");

            // Rien n'a changé : rien ne part.
            act(&dialog, "bloc.save");
            assert!(sent(&api).await.is_empty());
            assert_eq!(done.get(), None);

            // L'adresse change, l'anglais est écrit, le français est vidé.
            imp.url_entry.set_text("https://exemple.fr/video");
            imp.title_entry.set_text("");
            imp.content_view.buffer().set_text("");
            english(&dialog).set_active(true);
            imp.title_entry.set_text("Why");
            imp.content_view.buffer().set_text("A text.");
            act(&dialog, "bloc.save");
            until(async || done.get().is_some()).await;
            assert_eq!(
                sent(&api).await,
                [
                    (
                        "PATCH".to_owned(),
                        format!("/blocs/{BLOC}"),
                        json!({ "integrationUrl": "https://exemple.fr/video" })
                    ),
                    (
                        "PUT".to_owned(),
                        format!("/blocs/{BLOC}/translations/en"),
                        json!({ "title": "Why", "content": "A text." })
                    ),
                    (
                        "DELETE".to_owned(),
                        format!("/blocs/{BLOC}/translations/fr"),
                        Value::Null
                    ),
                ]
            );
        });
    }

    #[gtk::test]
    fn a_refused_bloc_stays_open_and_cancel_drops_it() {
        let api = prepare(bloc_server(500));
        on_gtk_loop(async {
            let saved = saved("text");
            let dialog = dialog(&api, BlocDraft::of(&saved, &languages()), Some(saved)).await;
            let imp = dialog.imp();
            let done = std::rc::Rc::new(Cell::new(None));
            dialog.connect_done(glib::clone!(
                #[strong]
                done,
                move |saved| done.set(Some(saved))
            ));

            imp.content_view.buffer().set_text("Refusé.");
            // Ctrl Entrée dans le texte enregistre.
            act(&dialog, "bloc.save");
            assert!(!imp.save_button.is_sensitive());
            until(async || imp.status.label() == FAILURE).await;
            assert!(imp.status.has_css_class("failure") && imp.save_button.is_sensitive());
            assert_eq!(content(&dialog), "Refusé.");
            assert_eq!(done.get(), None);

            // Reprendre la saisie efface le rappel de l'échec.
            imp.content_view.buffer().set_text("Refusé encore.");
            assert_eq!(imp.status.label(), "Non enregistré");

            act(&dialog, "bloc.cancel");
            assert_eq!(done.get(), Some(false));
        });
    }
}
