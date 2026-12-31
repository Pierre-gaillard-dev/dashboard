use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, VecDeque};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gio, glib};

use super::super::finish::FinishProjectDialog;
use crate::models::{BlocDraft, Change, Project, ProjectBloc, ProjectInfo, ProjectText};
use crate::pages::attempt::refuse;
use crate::services::board::Board;
use crate::services::projects::{Projects, SaveError, valid_slug, web_address};
use crate::ui;

/// Ce que la saisie de la présentation rappelle sous elle.
const HINT: &str = "Ctrl Entrée enregistre, Échap annule";
pub(super) const FAILURE: &str = "L'enregistrement n'a pas abouti";
pub(super) const INCOMPLETE_ADDRESS: &str = "Adresse incomplète : elle commence par https://";
const INVALID_SLUG: &str = "Minuscules, chiffres et tirets seulement";
const TAKEN_SLUG: &str = "Cette adresse est déjà prise";
const STILL_PUBLIC: &str = "Visible en ligne, le projet garde une langue complète";

/// Un enregistrement qui attend son tour.
#[derive(Clone)]
pub(super) enum Job {
    Change(Change),
    /// Pose un bloc à un rang de la page.
    MoveBloc {
        bloc: String,
        to: usize,
    },
    /// Termine le projet à `end`. `before` est sa date de fin d'avant.
    Finish {
        end: chrono::NaiveDate,
        archive: bool,
        before: Option<chrono::NaiveDate>,
    },
    /// Défait la fin du projet : sa date d'avant, ses tickets désarchivés.
    Reopen {
        end: Option<chrono::NaiveDate>,
        tickets: Vec<String>,
    },
}

impl Job {
    /// Ce que dit le toast quand l'API le refuse.
    fn refusal(&self) -> &'static str {
        match self {
            Self::Change(Change::Public(_)) => "La visibilité n'a pas été enregistrée",
            Self::Change(Change::Featured(_)) => "La mise en avant n'a pas été enregistrée",
            Self::Change(Change::Cover(_)) => "L'image n'a pas été enregistrée",
            Self::Change(Change::Links { .. }) => "Les liens n'ont pas été enregistrés",
            Self::Change(Change::Stacks(_)) => "Les technologies n'ont pas été enregistrées",
            Self::Change(Change::Period { .. }) => "La période n'a pas été enregistrée",
            Self::MoveBloc { .. } => "Le bloc n'a pas été déplacé",
            Self::Finish { .. } => "Le projet n'a pas été terminé",
            Self::Reopen { .. } => "La fin du projet n'a pas été annulée",
        }
    }
}

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/infos_tab.ui")]
pub struct InfosTab {
    #[template_child]
    frame: TemplateChild<gtk::Overlay>,
    #[template_child]
    views: TemplateChild<gtk::Stack>,
    #[template_child]
    eclipse: TemplateChild<ui::Eclipse>,
    #[template_child]
    contours: TemplateChild<ui::Skeleton>,
    #[template_child]
    cover: TemplateChild<gtk::Overlay>,
    #[template_child]
    cover_picture: TemplateChild<gtk::Picture>,
    #[template_child]
    cover_planet: TemplateChild<gtk::Box>,
    #[template_child]
    image_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) image_panel: TemplateChild<gtk::Popover>,
    #[template_child]
    pub(super) image_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) image_error: TemplateChild<gtk::Label>,
    #[template_child]
    languages: TemplateChild<gtk::Box>,
    #[template_child]
    page_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    meta_title: TemplateChild<gtk::Label>,
    #[template_child]
    description: TemplateChild<gtk::Label>,
    #[template_child]
    slug: TemplateChild<gtk::Label>,
    #[template_child]
    page_edit: TemplateChild<gtk::Box>,
    #[template_child]
    meta_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    description_count: TemplateChild<gtk::Label>,
    #[template_child]
    description_view: TemplateChild<gtk::TextView>,
    #[template_child]
    slug_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    slug_error: TemplateChild<gtk::Label>,
    #[template_child]
    page_hint: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) blocs_block: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) blocs: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) add_bloc_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    public: TemplateChild<gtk::Switch>,
    #[template_child]
    featured: TemplateChild<gtk::Switch>,
    #[template_child]
    completeness: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) links_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    pub(super) links_panel: TemplateChild<gtk::Popover>,
    #[template_child]
    pub(super) github_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) github_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) site_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) site_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) links: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) stacks_panel: TemplateChild<gtk::Popover>,
    #[template_child]
    pub(super) stack_search: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) stack_rows: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) stacks: TemplateChild<adw::WrapBox>,
    #[template_child]
    pub(super) features_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    pub(super) features_panel: TemplateChild<gtk::Popover>,
    #[template_child]
    pub(super) feature_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    pub(super) feature_search: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) feature_search_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) feature_rows: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) feature_form: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) feature_name: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) feature_error: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) feature_colors: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) delete_title: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) delete_text: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) keep_feature: TemplateChild<gtk::Button>,
    #[template_child]
    pub(super) features: TemplateChild<adw::WrapBox>,
    #[template_child]
    pub(super) period_panel: TemplateChild<gtk::Popover>,
    #[template_child]
    pub(super) start_field: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub(super) start_value: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) end_field: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    pub(super) end_value: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) month: TemplateChild<ui::Month>,
    #[template_child]
    pub(super) ongoing: TemplateChild<gtk::Button>,
    #[template_child]
    pub(super) started: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) ended: TemplateChild<gtk::Label>,

    pub(super) projects: OnceCell<Projects>,
    /// Les tickets du projet : ses features sont leurs labels.
    pub(super) board: OnceCell<Board>,
    /// La feature ouverte dans le panneau, et la couleur choisie pour elle.
    pub(super) feature_edited: RefCell<Option<(String, String)>>,
    /// La feature sur laquelle le panneau s'ouvre : sa pastille a été cliquée.
    pub(super) feature_wanted: RefCell<Option<String>>,
    pub(super) project: RefCell<Option<String>>,
    /// La fiche du projet affiché a été lue.
    loaded: Cell<bool>,
    /// La fiche montrée a été lue : une relecture qui échoue la laisse.
    read: Cell<bool>,
    /// La fiche enregistrée de chaque projet déjà lu : un projet rouvert la
    /// montre sans attendre, et un choix refusé y revient.
    known: RefCell<HashMap<String, ProjectInfo>>,
    /// La fiche affichée, et la langue de la présentation montrée.
    pub(super) info: RefCell<ProjectInfo>,
    language: RefCell<Option<String>>,
    /// Le code pose des valeurs : leurs signaux ne doivent rien enregistrer.
    pub(super) filling: Cell<bool>,
    /// Les blocs en cours d'écriture, avec leur projet : une fenêtre fermée
    /// sans enregistrer garde sa saisie ici.
    pub(super) drafts: RefCell<Vec<(String, BlocDraft)>>,
    /// Le numéro du prochain bloc ajouté, pour son identifiant de passage.
    pub(super) added: Cell<u32>,
    /// Les choix à enregistrer, avec leur projet. Ils partent un par un,
    /// dans l'ordre : deux appels lancés ensemble pourraient se croiser.
    queue: RefCell<VecDeque<(String, Job)>>,
    saving: Cell<bool>,
    /// L'adresse de l'image affichée, ou en cours de chargement.
    picture: RefCell<Option<String>>,
    pub(super) toast: ui::Toast,
    /// Le bloc supprimé qu'« Annuler » recrée, et son rang.
    pub(super) removed: RefCell<Option<(ProjectBloc, usize)>>,
    /// La fin du projet qu'« Annuler » défait : la date de fin d'avant, et
    /// les tickets archivés avec elle.
    pub(super) finish_undo: RefCell<Option<(Option<chrono::NaiveDate>, Vec<String>)>>,
    /// La fenêtre « Terminer le projet ? », tant qu'elle attend sa réponse.
    pub(super) question: RefCell<Option<FinishProjectDialog>>,
    /// Le jour tenu pour aujourd'hui, dans un test.
    pub(super) today: Cell<Option<chrono::NaiveDate>>,
}

#[glib::object_subclass]
impl ObjectSubclass for InfosTab {
    const NAME: &'static str = "OverkillInfosTab";
    type Type = super::InfosTab;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        ui::Month::ensure_type();
        ui::Eclipse::ensure_type();
        ui::Skeleton::ensure_type();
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

/// « Français complet · anglais à compléter ». Sans langue complète, la
/// phrase dit pourquoi le projet ne peut pas être rendu visible.
fn completeness(info: &ProjectInfo) -> String {
    let mut text = info
        .texts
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
    if !text.is_empty() && !info.publishable() {
        text.push_str(". Il faut une langue complète pour publier.");
    }
    text
}

pub(super) fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

pub(super) use crate::ui::form::tell;

impl InfosTab {
    pub(super) fn setup(&self, projects: &Projects, board: &Board) {
        self.projects
            .set(projects.clone())
            .expect("l'onglet n'est configuré qu'une fois");
        self.frame.add_overlay(self.toast.widget());
        // Une action refusée s'efface quand la suivante part.
        let toast = self.toast.clone();
        projects
            .link()
            .connect_called(move || toast.dismiss_refusal());
        self.contours.fill(&super::contours::contours());
        projects
            .link()
            .bind_property("retrying", &*self.eclipse, "retrying")
            .sync_create()
            .build();
        self.toast.connect_undo(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || {
                if !imp.undo_finish() {
                    imp.restore_bloc();
                }
            }
        ));
        // La couleur du projet change depuis le titre de la page.
        projects.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.paint()
        ));
        self.install_actions();
        self.setup_page_edit();
        self.setup_portfolio();
        self.setup_image();
        self.setup_links();
        self.setup_stacks();
        self.setup_features(board);
        self.setup_period();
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
        plain("edit-page", Self::edit_page);
        plain("save-page", Self::save_page);
        plain("cancel-page", Self::close_page);
        plain("save-image", Self::save_image);
        plain("save-links", Self::save_links);
        plain("close-panels", Self::close_panels);
        plain("ongoing", Self::set_ongoing);
        plain("list-features", Self::list_features);
        plain("save-feature", Self::save_feature);
        plain("keep-feature", Self::keep_feature);
        plain("ask-delete-feature", Self::ask_delete_feature);
        plain("delete-feature", Self::delete_feature);
        let named = |name: &str, run: fn(&Self, &str)| {
            let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
            action.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, target| {
                    if let Some(target) = target.and_then(glib::Variant::str) {
                        run(&imp, target);
                    }
                }
            ));
            actions.add_action(&action);
        };
        named("add-bloc", Self::add_bloc);
        named("open-bloc", Self::open_bloc);
        named("edit-feature", Self::show_feature);
        self.obj().insert_action_group("infos", Some(&actions));
    }

    pub(super) fn today(&self) -> chrono::NaiveDate {
        self.today.get().unwrap_or_else(crate::dates::today)
    }

    /// Le service et le projet affiché.
    pub(super) fn target(&self) -> Option<(Projects, String)> {
        Some((self.projects.get()?.clone(), self.project.borrow().clone()?))
    }

    /// Le projet `id` est encore celui affiché : un autre a pu s'ouvrir
    /// pendant un appel.
    pub(super) fn shows(&self, id: &str) -> bool {
        self.project.borrow().as_deref() == Some(id)
    }

    pub(super) fn close_panels(&self) {
        self.image_panel.popdown();
        self.links_panel.popdown();
        self.stacks_panel.popdown();
        self.features_panel.popdown();
        self.period_panel.popdown();
    }

    /// Applique un choix tout de suite : la fiche le montre, puis l'API
    /// l'enregistre. Un refus le dit et relit la fiche.
    pub(super) fn apply(&self, change: Change) {
        let mut info = self.info.borrow().clone();
        change.show(&mut info);
        self.fill(&info);
        self.enqueue(Job::Change(change));
    }

    /// Enregistre `job` après ceux qui attendent déjà.
    pub(super) fn enqueue(&self, job: Job) {
        let Some((projects, id)) = self.target() else {
            return;
        };
        self.queue.borrow_mut().push_back((id, job));
        if self.saving.replace(true) {
            return;
        }
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                loop {
                    let next = imp.queue.borrow_mut().pop_front();
                    let Some((id, job)) = next else {
                        break;
                    };
                    let saved = match job.clone() {
                        Job::Change(change) => projects.change(&id, change).await,
                        Job::MoveBloc { bloc, to } => projects.move_bloc(&bloc, to).await,
                        Job::Finish {
                            end,
                            archive,
                            before,
                        } => match projects.finish(&id, end, archive).await {
                            Some(tickets) => {
                                imp.finished(&id, before, tickets).await;
                                true
                            }
                            None => false,
                        },
                        Job::Reopen { end, tickets } => {
                            let archived = !tickets.is_empty();
                            let reopened = projects.reopen(&id, end, tickets).await;
                            if reopened && archived {
                                imp.refresh_board(&id).await;
                            }
                            reopened
                        }
                    };
                    if saved {
                        if imp.shows(&id) {
                            imp.settled();
                        }
                    } else {
                        // Ce qui suivait partait d'un état que l'API n'a pas.
                        imp.queue.borrow_mut().clear();
                        if imp.shows(&id) {
                            // La fiche retrouve ce qui est enregistré, et
                            // « Réessayer » refait le même choix.
                            let again = glib::clone!(
                                #[weak]
                                imp,
                                #[strong]
                                job,
                                move || imp.redo(job.clone())
                            );
                            refuse(&projects.link(), &imp.toast, job.refusal(), again);
                            imp.revert();
                            imp.reload();
                        }
                    }
                }
                imp.saving.set(false);
            }
        ));
    }

    /// Refait un enregistrement refusé, comme le geste qui l'avait lancé.
    fn redo(&self, job: Job) {
        match job {
            Job::Change(change) => self.apply(change),
            Job::MoveBloc { bloc, to } => self.move_bloc(&bloc, to),
            Job::Finish { end, archive, .. } => self.finish(end, archive),
            Job::Reopen { end, tickets } => {
                self.finish_undo.replace(Some((end, tickets)));
                self.undo_finish();
            }
        }
    }

    /// Relit la fiche du projet.
    pub(super) fn reload(&self) {
        self.loaded.set(false);
        self.load();
    }

    /* ───────────── Page du portfolio modifiée sur place ───────────── */

    /// La page de portfolio dans la langue montrée.
    fn shown_text(&self) -> Option<ProjectText> {
        let language = self.language.borrow();
        let info = self.info.borrow();
        info.texts
            .iter()
            .find(|text| Some(&text.language) == language.as_ref())
            .cloned()
    }

    fn edit_page(&self) {
        let Some(text) = self.shown_text() else {
            return;
        };
        self.meta_entry
            .set_text(text.meta_title.as_deref().unwrap_or_default());
        self.description_view
            .buffer()
            .set_text(text.description.as_deref().unwrap_or_default());
        self.slug_entry.set_text(&text.slug);
        tell(&self.slug_error, None);
        self.show_hint(None);
        self.page_stack.set_visible_child_name("edit");
        self.meta_entry.grab_focus();
    }

    fn close_page(&self) {
        self.page_stack.set_visible_child_name("read");
    }

    /// Rappelle les touches sous la saisie, ou dit ce qui n'a pas abouti.
    fn show_hint(&self, failure: Option<&str>) {
        self.page_hint.set_label(failure.unwrap_or(HINT));
        if let Some(failure) = failure {
            self.page_hint.add_css_class("failure");
            self.page_hint.remove_css_class("muted");
            self.page_hint
                .announce(failure, gtk::AccessibleAnnouncementPriority::Medium);
        } else {
            self.page_hint.remove_css_class("failure");
            self.page_hint.add_css_class("muted");
        }
    }

    /// Enregistre la page dans la langue montrée. Un refus laisse la saisie
    /// ouverte : rien de ce qui a été écrit n'est perdu.
    fn save_page(&self) {
        let (Some((projects, id)), Some(text)) = (self.target(), self.shown_text()) else {
            return;
        };
        let filled = |text: String| Some(text.trim().to_owned()).filter(|text| !text.is_empty());
        let edited = ProjectText {
            meta_title: filled(self.meta_entry.text().into()),
            description: filled(ui::text_edit::content(&self.description_view)),
            slug: self.slug_entry.text().trim().to_owned(),
            ..text.clone()
        };
        if !valid_slug(&edited.slug) {
            tell(&self.slug_error, Some(INVALID_SLUG));
            self.slug_entry.grab_focus();
            return;
        }
        if edited == text {
            self.close_page();
            return;
        }
        // L'API refuserait : un projet visible garde une langue complète.
        let mut info = self.info.borrow().clone();
        if let Some(page) = info
            .texts
            .iter_mut()
            .find(|page| page.language == edited.language)
        {
            *page = edited.clone();
        }
        if info.public && !info.publishable() {
            self.show_hint(Some(STILL_PUBLIC));
            return;
        }
        self.page_edit.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let saved = projects.set_page(&id, &edited).await;
                imp.page_edit.set_sensitive(true);
                if !imp.shows(&id) {
                    return;
                }
                match saved {
                    Ok(()) => {
                        // La page est montrée tout de suite, puis la fiche relue.
                        imp.close_page();
                        imp.fill(&info);
                        imp.reload();
                    }
                    Err(SaveError::Taken) => {
                        tell(&imp.slug_error, Some(TAKEN_SLUG));
                        imp.slug_entry.grab_focus();
                    }
                    Err(_) => {
                        imp.show_hint(Some(FAILURE));
                        imp.description_view.grab_focus();
                    }
                }
            }
        ));
    }

    /// Entrée enregistre depuis un champ d'une ligne, Ctrl Entrée depuis la
    /// présentation, Échap annule. La présentation s'arrête à la longueur
    /// que l'API accepte, et reprendre la saisie efface un refus.
    fn setup_page_edit(&self) {
        ui::text_edit::connect_keys(
            &self.description_view,
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.save_page()
            ),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.close_page()
            ),
        );
        for entry in [&*self.meta_entry, &*self.slug_entry] {
            entry.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.save_page()
            ));
            entry.connect_changed(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.forget_refusal()
            ));
        }
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    imp.close_page();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        ));
        self.page_edit.add_controller(keys);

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
                let written = buffer.char_count().min(ProjectText::DESCRIPTION_MAX);
                imp.description_count
                    .set_label(&format!("{written} / {}", ProjectText::DESCRIPTION_MAX));
                imp.forget_refusal();
            }
        ));
    }

    fn forget_refusal(&self) {
        if self.page_hint.has_css_class("failure") {
            self.show_hint(None);
        }
        if self.slug_error.is_visible() {
            tell(&self.slug_error, None);
        }
    }

    /* ───────────── Portfolio : deux interrupteurs ───────────── */

    fn setup_portfolio(&self) {
        self.public.connect_active_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |switch| {
                if !imp.filling.get() {
                    imp.apply(Change::Public(switch.is_active()));
                }
            }
        ));
        self.featured.connect_active_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |switch| {
                if !imp.filling.get() {
                    imp.apply(Change::Featured(switch.is_active()));
                }
            }
        ));
    }

    /* ───────────── Image principale ───────────── */

    fn setup_image(&self) {
        self.image_panel.connect_show(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                let address = imp.info.borrow().cover_url.clone().unwrap_or_default();
                imp.image_entry.set_text(&address);
                tell(&imp.image_error, None);
                imp.image_entry.grab_focus();
            }
        ));
        self.image_entry.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.save_image()
        ));
        self.image_entry.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| tell(&imp.image_error, None)
        ));
    }

    /// Enregistre l'adresse de l'image. Une adresse refusée garde le
    /// panneau ouvert, avec ce qui a été saisi.
    fn save_image(&self) {
        let Some((projects, id)) = self.target() else {
            return;
        };
        let Ok(address) = web_address(&self.image_entry.text()) else {
            tell(&self.image_error, Some(INCOMPLETE_ADDRESS));
            return;
        };
        let change = Change::Cover(address);
        let mut info = self.info.borrow().clone();
        change.show(&mut info);
        if info == *self.info.borrow() {
            self.image_panel.popdown();
            return;
        }
        self.image_entry.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let saved = projects.change(&id, change).await;
                imp.image_entry.set_sensitive(true);
                if !imp.shows(&id) {
                    return;
                }
                if saved {
                    imp.image_panel.popdown();
                    imp.fill(&info);
                    imp.settled();
                } else {
                    tell(&imp.image_error, Some(FAILURE));
                    imp.image_entry.grab_focus();
                }
            }
        ));
    }

    /// Montre l'image du projet à la place de sa planète. Tant qu'elle n'est
    /// pas lue, ou si son adresse ne répond pas, la planète reste.
    fn fill_cover(&self, info: &ProjectInfo) {
        self.image_label.set_label(if info.cover_url.is_some() {
            "Changer l'image"
        } else {
            "Ajouter une image"
        });
        if *self.picture.borrow() == info.cover_url {
            return;
        }
        self.picture.replace(info.cover_url.clone());
        self.cover_picture.set_paintable(gdk::Paintable::NONE);
        self.cover_planet.set_visible(true);
        let (Some(projects), Some(address)) =
            (self.projects.get().cloned(), info.cover_url.clone())
        else {
            return;
        };
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let bytes = projects.picture(&address).await;
                // Une autre image a pu être choisie pendant le chargement.
                if imp.picture.borrow().as_deref() != Some(address.as_str()) {
                    return;
                }
                if let Some(texture) = bytes.and_then(|bytes| gdk::Texture::from_bytes(&bytes).ok())
                {
                    imp.cover_picture.set_paintable(Some(&texture));
                    imp.cover_planet.set_visible(false);
                }
            }
        ));
    }

    /* ───────────── Affichage de la fiche ───────────── */

    pub(super) fn show(&self, project: &Project) {
        self.project.replace(Some(project.id()));
        self.loaded.set(false);
        self.language.replace(None);
        self.removed.replace(None);
        self.finish_undo.replace(None);
        self.question.replace(None);
        self.toast.hide();
        self.close_page();
        self.close_panels();
        self.paint_as(&project.color());
        // Une fiche déjà lue se montre tout de suite, puis se relit.
        let known = self.known.borrow().get(&project.id()).cloned();
        self.read.set(known.is_some());
        self.views
            .set_visible_child_name(if known.is_some() { "sheet" } else { "loading" });
        self.fill(&known.unwrap_or_default());
        self.fill_features();
    }

    /// Ce que la fiche montre est enregistré : c'est ce qu'un choix refusé
    /// retrouvera. Rien n'est retenu tant qu'un enregistrement attend.
    pub(super) fn settled(&self) {
        let project = self.project.borrow().clone();
        if let Some(project) = project
            && self.read.get()
            && self.queue.borrow().is_empty()
        {
            let info = self.info.borrow().clone();
            self.known.borrow_mut().insert(project, info);
        }
    }

    /// Remet la fiche enregistrée après un choix refusé.
    pub(super) fn revert(&self) {
        let project = self.project.borrow().clone();
        let known = project.and_then(|project| self.known.borrow().get(&project).cloned());
        if let Some(known) = known {
            self.fill(&known);
        }
    }

    /// Oublie les fiches lues : la session est fermée.
    pub(super) fn forget(&self) {
        self.known.borrow_mut().clear();
    }

    /// Met le fond de l'image et sa planète à la couleur du projet.
    fn paint(&self) {
        let shown = self.target().and_then(|(projects, id)| projects.find(&id));
        if let Some(project) = shown {
            self.paint_as(&project.color());
        }
    }

    fn paint_as(&self, color: &str) {
        ui::tint(&*self.cover, "cover", color);
        ui::tint(&*self.cover_planet, "planet", color);
    }

    pub(super) fn load(&self) {
        let Some((projects, id)) = self.target() else {
            return;
        };
        if self.loaded.replace(true) {
            return;
        }
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let info = projects.info(&id).await;
                if !imp.shows(&id) {
                    return;
                }
                match info {
                    Some(info) => {
                        imp.fill(&info);
                        imp.read.set(true);
                        imp.settled();
                        ui::skeleton::show(&imp.views, "sheet");
                    }
                    None => {
                        imp.loaded.set(false);
                        if imp.read.get() {
                            // La fiche affichée reste : le lien dit la coupure.
                            projects.link().reading_failed();
                        } else {
                            ui::skeleton::show(&imp.views, "failed");
                        }
                    }
                }
            }
        ));
    }

    pub(super) fn fill(&self, info: &ProjectInfo) {
        // Le français d'abord : c'est la langue par défaut.
        let mut texts = info.texts.clone();
        texts.sort_by_key(|text| text.language != "fr");
        let info = ProjectInfo {
            texts,
            ..info.clone()
        };
        self.info.replace(info.clone());

        self.filling.set(true);
        self.fill_cover(&info);
        self.fill_texts(&info.texts);
        self.public.set_active(info.public);
        // Un projet ne devient visible qu'avec une langue complète.
        self.public.set_sensitive(info.public || info.publishable());
        self.featured.set_active(info.featured);
        self.featured.set_sensitive(!info.texts.is_empty());
        self.completeness.set_label(&completeness(&info));
        self.fill_blocs(&info);
        self.fill_links(&info);
        self.fill_stacks(&info);
        self.fill_period(&info);
        self.filling.set(false);
    }

    /// Un onglet par langue, qui montre la page dans cette langue. La langue
    /// déjà montrée le reste quand la fiche est relue.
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
                        imp.close_page();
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
        let text = self.shown_text();
        let written = |label: &gtk::Label, text: Option<String>, none: &str| {
            label.set_label(text.as_deref().unwrap_or(none));
            if text.is_some() {
                label.remove_css_class("none");
            } else {
                label.add_css_class("none");
            }
        };
        written(
            &self.meta_title,
            text.as_ref().and_then(|text| text.meta_title.clone()),
            "Ajouter un titre de page",
        );
        written(
            &self.description,
            text.as_ref().and_then(|text| text.description.clone()),
            "Ajouter une présentation",
        );
        self.slug
            .set_label(text.as_ref().map(|text| text.slug.as_str()).unwrap_or(""));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use chrono::NaiveDate;
    use serde_json::{Value, json};
    use wiremock::matchers::{method, path, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::PROJECT;
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const FRENCH: &str = "Un tableau de bord.";
    /// Un projet que le faux serveur ne connaît pas.
    const OTHER: &str = "78844650-e452-4b06-8d9b-e66828be14ab";
    const RUST: &str = "00000000-0000-4000-8000-0000000000b1";
    const HONO: &str = "00000000-0000-4000-8000-0000000000b2";
    const ZIG: &str = "00000000-0000-4000-8000-0000000000b3";

    fn bloc(n: u32, kind: &str, title: &str) -> Value {
        json!({
            "id": format!("00000000-0000-4000-8000-0000000000c{n}"),
            "projectId": PROJECT,
            "kind": kind,
            "position": n,
            "integrationUrl": (kind != "text").then_some("https://exemple.fr/video"),
            "translations": [{ "languageCode": "fr", "title": title, "content": "Contenu." }],
            "createdAt": "2026-01-01T00:00:00.000Z",
            "updatedAt": "2026-01-01T00:00:00.000Z",
        })
    }

    fn bloc_id(n: u32) -> String {
        format!("00000000-0000-4000-8000-0000000000c{n}")
    }

    /// Un projet dont seule la page française est complète. L'API rend
    /// l'anglais en premier : l'onglet montre quand même le français.
    fn project(french: &str) -> Value {
        json!({
            "id": PROJECT,
            "color": "blue",
            "coverUrl": null,
            "githubUrl": null,
            "prodUrl": null,
            "isPublic": false,
            "isFeatured": false,
            "position": 0,
            "startDate": "2026-11-02",
            "endDate": null,
            "stackIds": [RUST],
            "translations": [
                { "languageCode": "en", "slug": "overkill", "title": "Overkill", "metaTitle": null, "metaDescription": null },
                { "languageCode": "fr", "slug": "overkill", "title": "Overkill", "metaTitle": "Overkill, le tableau de bord", "metaDescription": french },
            ],
            "createdAt": "2026-01-01T00:00:00.000Z",
            "updatedAt": "2026-01-01T00:00:00.000Z",
            "blocs": [bloc(0, "text", "Pourquoi"), bloc(1, "video", "Visite"), bloc(2, "text", "Architecture")],
        })
    }

    fn stack(id: &str, title: &str) -> Value {
        json!({ "id": id, "title": title, "slug": title.to_lowercase(), "color": "#CE7B4A" })
    }

    /// Un faux serveur qui rend le projet, puis `after` une fois la fiche lue
    /// une première fois. Il accepte chaque appel de `accepted`.
    async fn project_server(after: Value, accepted: &[(&str, &str)]) -> MockServer {
        let api = server().await;
        Mock::given(method("GET"))
            .and(path("/v1/stacks"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!([stack(RUST, "Rust"), stack(HONO, "Hono")])),
            )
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
            .respond_with(ResponseTemplate::new(200).set_body_json(after))
            .mount(&api)
            .await;
        for (verb, route) in accepted {
            let answer = match (*verb, *route) {
                ("DELETE", _) => ResponseTemplate::new(204),
                ("POST", "/v1/stacks") => {
                    ResponseTemplate::new(201).set_body_json(stack(ZIG, "Zig"))
                }
                ("POST", route) if route.ends_with("/blocs") => {
                    ResponseTemplate::new(201).set_body_json(bloc(9, "text", "Pourquoi"))
                }
                ("PUT", route) if route.contains("/blocs/") => {
                    ResponseTemplate::new(200).set_body_json(bloc(0, "text", "Pourquoi"))
                }
                ("POST", _) => {
                    ResponseTemplate::new(200).set_body_json(bloc(2, "text", "Architecture"))
                }
                _ => ResponseTemplate::new(200).set_body_json(project(FRENCH)),
            };
            Mock::given(method(*verb))
                .and(path_regex(format!("^{route}$")))
                .respond_with(answer)
                .mount(&api)
                .await;
        }
        api
    }

    const PAGES: &str = "/v1/projects/[^/]+/translations/[a-z]+";
    const SHEET: &str = "/v1/projects/[^/]+";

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
        tab.imp().today.set(NaiveDate::from_ymd_opt(2026, 12, 28));
        tab.setup(&Projects::new(&session), &Board::new(&session));
        tab.show(&Project::new(PROJECT, "Overkill", "blue"));
        tab.load();
        until(async || tab.imp().description.label() == FRENCH).await;
        tab
    }

    /// Ce que l'app a envoyé avec ce verbe : le chemin, puis le corps.
    async fn sent(api: &MockServer, verb: &str) -> Vec<(String, Value)> {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.method.as_str() == verb)
            .filter(|request| request.url.path().starts_with("/v1/"))
            .filter(|request| !request.url.path().starts_with("/v1/auth"))
            .map(|request| {
                let path = request.url.path().trim_start_matches("/v1").to_owned();
                (path, request.body_json().unwrap_or(Value::Null))
            })
            .collect()
    }

    fn act(tab: &super::super::InfosTab, action: &str) {
        WidgetExt::activate_action(tab, action, None).expect("l'action existe");
    }

    fn page(tab: &super::super::InfosTab) -> Option<glib::GString> {
        tab.imp().page_stack.visible_child_name()
    }

    fn day(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    /// Les enfants d'un conteneur, par leur nom de widget.
    fn names(container: &gtk::Box) -> Vec<String> {
        let mut names = Vec::new();
        let mut child = container.first_child();
        while let Some(widget) = child {
            child = widget.next_sibling();
            names.push(widget.widget_name().to_string());
        }
        names
    }

    #[gtk::test]
    fn a_sheet_never_read_shows_the_eclipse_until_the_server_answers() {
        let api = prepare(server());
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let tab: super::super::InfosTab = glib::Object::new();
            tab.setup(&Projects::new(&session), &Board::new(&session));
            tab.show(&Project::new(PROJECT, "Overkill", "blue"));
            let imp = tab.imp();
            assert_eq!(imp.views.visible_child_name().as_deref(), Some("loading"));

            // Le faux serveur ne connaît pas encore le projet.
            tab.load();
            until(async || imp.views.visible_child_name().as_deref() == Some("failed")).await;

            // Il répond : la fiche relue prend la place de l'éclipse.
            for (route, body) in [
                ("/v1/stacks".to_owned(), json!([stack(RUST, "Rust")])),
                (format!("/v1/projects/{PROJECT}"), project(FRENCH)),
            ] {
                Mock::given(method("GET"))
                    .and(path(route))
                    .respond_with(ResponseTemplate::new(200).set_body_json(body))
                    .mount(&api)
                    .await;
            }
            tab.load();
            until(async || imp.views.visible_child_name().as_deref() == Some("sheet")).await;
            assert_eq!(imp.description.label(), FRENCH);
        });
    }

    #[gtk::test]
    fn a_sheet_already_read_is_shown_again_without_the_server() {
        let api = prepare(project_server(project(FRENCH), &[]));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert_eq!(imp.views.visible_child_name().as_deref(), Some("sheet"));

            // Un autre projet, que le faux serveur ne connaît pas : rien à
            // montrer, donc l'éclipse.
            tab.show(&Project::new(OTHER, "Portfolio", "copper"));
            assert_eq!(imp.views.visible_child_name().as_deref(), Some("loading"));
            assert_ne!(imp.description.label(), FRENCH);
            tab.load();
            until(async || imp.views.visible_child_name().as_deref() == Some("failed")).await;

            // Le premier projet revient avec sa fiche, sans rien attendre,
            // même si le serveur ne la rend plus.
            api.reset().await;
            tab.show(&Project::new(PROJECT, "Overkill", "blue"));
            assert_eq!(imp.views.visible_child_name().as_deref(), Some("sheet"));
            assert_eq!(imp.description.label(), FRENCH);
            tab.load();
            until(async || !imp.loaded.get()).await;
            assert_eq!(imp.views.visible_child_name().as_deref(), Some("sheet"));
            assert_eq!(imp.description.label(), FRENCH);

            // Un choix refusé remet ce qui est enregistré.
            let public = imp.public.is_active();
            imp.apply(Change::Public(!public));
            assert_eq!(imp.public.is_active(), !public);
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "La visibilité n'a pas été enregistrée");
            assert_eq!(imp.public.is_active(), public);
        });
    }

    #[gtk::test]
    fn the_page_is_saved_whole_in_its_language() {
        // La fiche relue après l'enregistrement.
        let mut saved = project("Un tableau de bord personnel.");
        saved["translations"][1]["metaTitle"] = Value::Null;
        saved["translations"][1]["slug"] = json!("dashboard-overkill");
        let api = prepare(project_server(saved, &[("PUT", PAGES)]));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert_eq!(page(&tab).as_deref(), Some("read"));
            assert_eq!(imp.meta_title.label(), "Overkill, le tableau de bord");
            assert_eq!(imp.slug.label(), "overkill");

            act(&tab, "infos.edit-page");
            assert_eq!(page(&tab).as_deref(), Some("edit"));
            assert_eq!(imp.meta_entry.text(), "Overkill, le tableau de bord");
            assert_eq!(ui::text_edit::content(&imp.description_view), FRENCH);
            assert_eq!(imp.description_count.label(), "19 / 500");

            // Une page inchangée n'est pas envoyée, une page annulée non plus.
            act(&tab, "infos.save-page");
            assert_eq!(page(&tab).as_deref(), Some("read"));
            act(&tab, "infos.edit-page");
            imp.description_view.buffer().set_text("Abandonné.");
            act(&tab, "infos.cancel-page");
            assert_eq!(imp.description.label(), FRENCH);
            assert!(sent(&api, "PUT").await.is_empty());

            act(&tab, "infos.edit-page");
            imp.meta_entry.set_text("  ");
            imp.description_view
                .buffer()
                .set_text(" Un tableau de bord personnel.\n");
            imp.slug_entry.set_text("dashboard-overkill");
            imp.slug_entry.emit_activate();
            until(async || page(&tab).as_deref() == Some("read")).await;
            assert_eq!(imp.meta_title.label(), "Ajouter un titre de page");
            assert!(imp.meta_title.has_css_class("none"));
            assert_eq!(imp.description.label(), "Un tableau de bord personnel.");
            assert_eq!(imp.slug.label(), "dashboard-overkill");
            assert_eq!(
                sent(&api, "PUT").await,
                [(
                    format!("/projects/{PROJECT}/translations/fr"),
                    json!({
                        "slug": "dashboard-overkill",
                        "title": "Overkill",
                        "metaTitle": null,
                        "metaDescription": "Un tableau de bord personnel.",
                    })
                )]
            );
        });
    }

    #[gtk::test]
    fn a_refused_page_keeps_what_was_typed() {
        // Aucune route n'accepte l'enregistrement.
        let api = prepare(project_server(project(FRENCH), &[]));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // Une adresse mal écrite ne part pas.
            act(&tab, "infos.edit-page");
            imp.slug_entry.set_text("Mon Projet");
            act(&tab, "infos.save-page");
            assert_eq!(imp.slug_error.label(), INVALID_SLUG);
            assert!(imp.slug_error.is_visible());
            assert!(sent(&api, "PUT").await.is_empty());
            imp.slug_entry.set_text("overkill");
            assert!(!imp.slug_error.is_visible());

            assert_eq!(imp.page_hint.label(), HINT);
            imp.description_view.buffer().set_text("Refusé.");
            act(&tab, "infos.save-page");
            until(async || imp.page_hint.label() == FAILURE).await;
            assert_eq!(page(&tab).as_deref(), Some("edit"));
            assert_eq!(ui::text_edit::content(&imp.description_view), "Refusé.");

            // Reprendre la saisie efface le rappel de l'échec.
            imp.description_view.buffer().set_text("Refusé encore.");
            assert_eq!(imp.page_hint.label(), HINT);
        });
    }

    #[gtk::test]
    fn a_taken_address_is_told_under_its_field() {
        let api =
            prepare(async {
                let api = project_server(project(FRENCH), &[]).await;
                Mock::given(method("PUT"))
                    .and(path_regex(PAGES))
                    .respond_with(ResponseTemplate::new(409).set_body_json(
                        json!({ "error": { "code": "SLUG_TAKEN", "message": "Pris" } }),
                    ))
                    .mount(&api)
                    .await;
                api
            });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            act(&tab, "infos.edit-page");
            imp.slug_entry.set_text("portfolio");
            act(&tab, "infos.save-page");
            until(async || imp.slug_error.is_visible()).await;
            assert_eq!(imp.slug_error.label(), TAKEN_SLUG);
            assert_eq!(page(&tab).as_deref(), Some("edit"));
            assert_eq!(imp.slug_entry.text(), "portfolio");
        });
    }

    #[gtk::test]
    fn each_language_has_its_own_page() {
        let api = prepare(project_server(project(FRENCH), &[("PUT", PAGES)]));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // Changer de langue abandonne la saisie en cours.
            act(&tab, "infos.edit-page");
            let english = imp
                .languages
                .last_child()
                .and_downcast::<gtk::ToggleButton>()
                .expect("l'anglais est le second onglet");
            english.set_active(true);
            assert_eq!(page(&tab).as_deref(), Some("read"));
            assert_eq!(imp.description.label(), "Ajouter une présentation");

            // La saisie s'arrête à la longueur que l'API accepte.
            act(&tab, "infos.edit-page");
            imp.description_view.buffer().set_text(&"é".repeat(600));
            until(async || imp.description_view.buffer().char_count() == 500).await;
            assert_eq!(imp.description_count.label(), "500 / 500");

            imp.description_view.buffer().set_text("A dashboard.");
            act(&tab, "infos.save-page");
            until(async || !sent(&api, "PUT").await.is_empty()).await;
            assert_eq!(
                sent(&api, "PUT").await,
                [(
                    format!("/projects/{PROJECT}/translations/en"),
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

    #[gtk::test]
    fn a_choice_is_saved_at_once() {
        let api = prepare(project_server(project(FRENCH), &[("PATCH", SHEET)]));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert_eq!(
                imp.completeness.label(),
                "Français complet · anglais à compléter"
            );
            assert!(imp.public.is_sensitive());

            imp.featured.set_active(true);
            imp.public.set_active(true);
            until(async || sent(&api, "PATCH").await.len() == 2).await;

            // Un début, puis une fin : chaque jour choisi part tout de suite.
            assert_eq!(imp.started.label(), "2 novembre 2026");
            assert_eq!(imp.ended.label(), "En cours");
            imp.start_field.set_active(true);
            imp.pick_day(day(11, 9));
            imp.end_field.set_active(true);
            // Une fin ne précède pas le début.
            imp.pick_day(day(11, 3));
            imp.pick_day(day(12, 15));
            assert_eq!(imp.ended.label(), "15 décembre 2026");
            // Un début posé après la fin la retire.
            imp.start_field.set_active(true);
            imp.pick_day(day(12, 20));
            assert_eq!(imp.ended.label(), "En cours");
            act(&tab, "infos.ongoing");

            until(async || sent(&api, "PATCH").await.len() == 6).await;
            let path = format!("/projects/{PROJECT}");
            let expected = [
                json!({ "isFeatured": true }),
                json!({ "isPublic": true }),
                json!({ "startDate": "2026-11-09", "endDate": null }),
                json!({ "startDate": "2026-11-09", "endDate": "2026-12-15" }),
                json!({ "startDate": "2026-12-20", "endDate": null }),
                json!({ "startDate": "2026-12-20", "endDate": null }),
            ];
            assert_eq!(
                sent(&api, "PATCH").await,
                expected.map(|body| (path.clone(), body))
            );
        });
    }

    /// Un serveur qui connaît aussi les tickets du projet, et sait le
    /// terminer et le rouvrir.
    async fn finishing_server() -> MockServer {
        use crate::services::board::tests::{id, mount_project};
        let api = project_server(project(FRENCH), &[("PATCH", SHEET)]).await;
        mount_project(&api).await;
        Mock::given(method("GET"))
            .and(path("/v1/projects"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([project(FRENCH)])))
            .mount(&api)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/projects/{PROJECT}/finish")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "project": project(FRENCH),
                "archivedTicketIds": [id(1), id(2)],
            })))
            .mount(&api)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/projects/{PROJECT}/reopen")))
            .respond_with(ResponseTemplate::new(200).set_body_json(project(FRENCH)))
            .mount(&api)
            .await;
        api
    }

    #[gtk::test]
    fn finishing_a_project_asks_about_its_open_tickets() {
        use crate::services::board::tests::id;
        let api = prepare(finishing_server());
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let (projects, board) = (Projects::new(&session), Board::new(&session));
            projects.load().await;
            board.open(PROJECT).await;
            let tab: super::super::InfosTab = glib::Object::new();
            tab.imp().today.set(NaiveDate::from_ymd_opt(2026, 12, 28));
            tab.setup(&projects, &board);
            tab.show(&projects.find(PROJECT).expect("le projet est lu"));
            tab.load();
            until(async || tab.imp().description.label() == FRENCH).await;
            let imp = tab.imp();
            let (todo, doing) = (board.todo().n_items(), board.doing().n_items());
            assert!(todo + doing > 0);
            let finishes = async || {
                let posts = sent(&api, "POST").await;
                posts
                    .into_iter()
                    .filter(|(path, _)| path.ends_with("/finish") || path.ends_with("/reopen"))
                    .collect::<Vec<_>>()
            };

            // Une fin à venir s'enregistre sans question.
            imp.end_field.set_active(true);
            imp.pick_day(day(12, 29));
            until(async || sent(&api, "PATCH").await.len() == 1).await;
            assert!(imp.question.borrow().is_none());

            // Une fin passée attend la réponse : rien ne part, rien ne change.
            imp.pick_day(day(12, 20));
            let asked = imp
                .question
                .borrow()
                .clone()
                .expect("la question est posée");
            assert!(asked.text().contains("encore ouvert"));
            assert!(asked.text().contains(&format!("{todo} à faire")));
            assert_eq!(imp.ended.label(), "29 décembre 2026");
            assert_eq!(sent(&api, "PATCH").await.len(), 1);
            assert!(finishes().await.is_empty());

            // « Les archiver » : la date et les tickets partent d'un coup.
            let reads = sent(&api, "GET").await.len();
            asked.choose(true);
            asked.confirm();
            assert_eq!(imp.ended.label(), "20 décembre 2026");
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Projet terminé, 2 tickets archivés");
            assert!(imp.toast.offers_undo());
            let route = |end: &str| format!("/projects/{PROJECT}/{end}");
            assert_eq!(
                finishes().await,
                [(
                    route("finish"),
                    json!({ "endDate": "2026-12-20", "archiveOpenTickets": true })
                )]
            );
            // Les tickets sont relus : certains sont passés aux archives.
            assert!(sent(&api, "GET").await.len() > reads);
            assert!(
                projects
                    .find(PROJECT)
                    .is_some_and(|project| project.finished(day(12, 28)))
            );

            // « Annuler » remet la date d'avant et ressort ces tickets-là.
            imp.toast.undo();
            assert_eq!(imp.ended.label(), "29 décembre 2026");
            until(async || finishes().await.len() == 2).await;
            assert_eq!(
                finishes().await[1],
                (
                    route("reopen"),
                    json!({ "endDate": "2026-12-29", "ticketIds": [id(1), id(2)] })
                )
            );
            until(async || {
                projects
                    .find(PROJECT)
                    .is_some_and(|project| !project.finished(day(12, 28)))
            })
            .await;

            // « Les laisser ouverts », choisi au départ. Ensuite le projet est
            // terminé : sa date change sans question.
            imp.pick_day(day(12, 20));
            let asked = imp
                .question
                .borrow()
                .clone()
                .expect("la question est posée");
            asked.confirm();
            until(async || finishes().await.len() == 3).await;
            assert_eq!(
                finishes().await[2].1,
                json!({ "endDate": "2026-12-20", "archiveOpenTickets": false })
            );
            imp.pick_day(day(12, 22));
            assert!(imp.question.borrow().is_none());
            until(async || sent(&api, "PATCH").await.len() == 2).await;
            assert_eq!(imp.ended.label(), "22 décembre 2026");
        });
    }

    #[gtk::test]
    fn a_project_without_a_complete_language_cannot_be_published() {
        let mut incomplete = project(FRENCH);
        incomplete["translations"][1]["metaTitle"] = Value::Null;
        let api = prepare(async {
            let api = server().await;
            Mock::given(method("GET"))
                .and(path("/v1/stacks"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
                .mount(&api)
                .await;
            Mock::given(method("GET"))
                .and(path(format!("/v1/projects/{PROJECT}")))
                .respond_with(ResponseTemplate::new(200).set_body_json(incomplete))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert!(!imp.public.is_sensitive());
            assert_eq!(
                imp.completeness.label(),
                "Français à compléter · anglais à compléter. Il faut une langue complète pour publier."
            );
        });
    }

    #[gtk::test]
    fn links_are_saved_together() {
        let api = prepare(project_server(project(FRENCH), &[("PATCH", SHEET)]));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            // Aucun lien : seul le « + » est là.
            let add = imp
                .links
                .first_child()
                .expect("le bouton qui ajoute un lien");
            assert!(add.has_css_class("missing") && add.next_sibling().is_none());
            assert_eq!(add.tooltip_text().as_deref(), Some("Ajouter un lien"));

            // Une adresse incomplète reste dans son champ, l'erreur dessous.
            imp.github_entry.set_text("github.com/moi/depot");
            imp.site_entry.set_text("");
            act(&tab, "infos.save-links");
            assert_eq!(imp.github_error.label(), INCOMPLETE_ADDRESS);
            // Le panneau est fermé : seul le drapeau du libellé compte.
            assert!(imp.github_error.get_visible() && !imp.site_error.get_visible());
            assert!(sent(&api, "PATCH").await.is_empty());

            imp.github_entry.set_text("https://github.com/moi/depot");
            assert!(!imp.github_error.get_visible());
            imp.github_entry.emit_activate();
            until(async || !sent(&api, "PATCH").await.is_empty()).await;
            assert_eq!(
                sent(&api, "PATCH").await,
                [(
                    format!("/projects/{PROJECT}"),
                    json!({ "githubUrl": "https://github.com/moi/depot", "prodUrl": null })
                )]
            );
            until(async || {
                imp.links
                    .first_child()
                    .is_some_and(|tile| !tile.has_css_class("missing"))
            })
            .await;
            let github = imp.links.first_child().unwrap();
            assert_eq!(
                github.tooltip_text().as_deref(),
                Some("Ouvrir le dépôt GitHub")
            );
            assert!(
                github
                    .next_sibling()
                    .is_some_and(|add| add.has_css_class("missing"))
            );
        });
    }

    #[gtk::test]
    fn the_image_is_an_address() {
        let api = prepare(project_server(project(FRENCH), &[("PATCH", SHEET)]));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert_eq!(imp.image_label.label(), "Ajouter une image");

            imp.image_entry.set_text("image.png");
            act(&tab, "infos.save-image");
            assert_eq!(imp.image_error.label(), INCOMPLETE_ADDRESS);

            // Le faux serveur n'a pas d'image : la planète reste affichée.
            let address = format!("{}/image.png", api.uri());
            imp.image_entry.set_text(&address);
            act(&tab, "infos.save-image");
            until(async || imp.image_label.label() == "Changer l'image").await;
            assert_eq!(
                sent(&api, "PATCH").await,
                [(
                    format!("/projects/{PROJECT}"),
                    json!({ "coverUrl": address })
                )]
            );
            assert!(imp.cover_planet.is_visible());
        });
    }

    #[gtk::test]
    fn a_readable_image_replaces_the_planet() {
        use base64::Engine;
        // Un PNG d'un pixel.
        const PIXEL: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
        let api = prepare(async {
            let api = project_server(project(FRENCH), &[("PATCH", SHEET)]).await;
            let pixel = base64::engine::general_purpose::STANDARD
                .decode(PIXEL)
                .expect("l'image du test est lisible");
            Mock::given(method("GET"))
                .and(path("/cover.png"))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(pixel))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert!(imp.cover_picture.paintable().is_none());

            imp.image_entry
                .set_text(&format!("{}/cover.png", api.uri()));
            act(&tab, "infos.save-image");
            until(async || imp.cover_picture.paintable().is_some()).await;
            assert!(!imp.cover_planet.is_visible());

            // Sans adresse, la planète revient.
            imp.image_entry.set_text("");
            act(&tab, "infos.save-image");
            until(async || imp.cover_planet.is_visible()).await;
            assert!(imp.cover_picture.paintable().is_none());
            assert_eq!(
                sent(&api, "PATCH")
                    .await
                    .last()
                    .map(|(_, body)| body.clone()),
                Some(json!({ "coverUrl": null }))
            );
        });
    }

    #[gtk::test]
    fn technologies_are_checked_and_created() {
        let api = prepare(project_server(
            project(FRENCH),
            &[("PATCH", SHEET), ("POST", "/v1/stacks")],
        ));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            let chips = || {
                let mut titles = Vec::new();
                let mut chip = imp.stacks.first_child();
                while let Some(widget) = chip {
                    chip = widget.next_sibling();
                    if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                        titles.push(label.label().to_string());
                    }
                }
                titles
            };
            assert_eq!(chips(), ["Rust"]);

            // Le catalogue, par ordre alphabétique, celles du projet cochées.
            imp.fill_picker();
            assert_eq!(names(&imp.stack_rows), [HONO, RUST]);
            let row = |rank: usize| {
                let mut row = imp.stack_rows.first_child();
                for _ in 0..rank {
                    row = row.and_then(|row| row.next_sibling());
                }
                row.and_downcast::<gtk::ToggleButton>()
                    .expect("une ligne à cocher")
            };
            assert!(!row(0).is_active() && row(1).is_active());

            row(0).set_active(true);
            assert_eq!(chips(), ["Rust", "Hono"]);
            row(1).set_active(false);
            assert_eq!(chips(), ["Hono"]);

            // Une recherche filtre la liste. Sans technologie de ce nom, elle
            // propose de la créer.
            imp.stack_search.set_text("hono");
            assert_eq!(names(&imp.stack_rows), [HONO]);
            imp.stack_search.set_text("ho");
            assert_eq!(names(&imp.stack_rows), [HONO, "GtkButton"]);
            imp.stack_search.set_text(" Zig ");
            let create = imp.stack_rows.first_child().expect("la ligne qui crée");
            assert!(create.has_css_class("create") && create.next_sibling().is_none());
            imp.stack_search.emit_activate();
            until(async || chips() == ["Hono", "Zig"]).await;
            assert_eq!(imp.stack_search.text(), "");
            assert_eq!(names(&imp.stack_rows), [HONO, RUST, ZIG]);

            until(async || sent(&api, "PATCH").await.len() == 3).await;
            assert_eq!(
                sent(&api, "POST").await,
                [(
                    "/stacks".to_owned(),
                    json!({ "title": "Zig", "slug": "zig", "color": "#8A8FA3" })
                )]
            );
            let path = format!("/projects/{PROJECT}");
            assert_eq!(
                sent(&api, "PATCH").await,
                [
                    (path.clone(), json!({ "stackIds": [RUST, HONO] })),
                    (path.clone(), json!({ "stackIds": [HONO] })),
                    (path, json!({ "stackIds": [HONO, ZIG] })),
                ]
            );
        });
    }

    #[gtk::test]
    fn blocs_move_and_a_deleted_one_comes_back() {
        let api = prepare(project_server(
            project(FRENCH),
            &[
                ("POST", "/v1/blocs/[^/]+/move"),
                ("DELETE", "/v1/blocs/[^/]+"),
                ("POST", "/v1/projects/[^/]+/blocs"),
            ],
        ));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert_eq!(names(&imp.blocs), [bloc_id(0), bloc_id(1), bloc_id(2)]);

            // Le dernier bloc passe en tête.
            imp.move_bloc(&bloc_id(2), 0);
            assert_eq!(names(&imp.blocs), [bloc_id(2), bloc_id(0), bloc_id(1)]);
            until(async || !sent(&api, "POST").await.is_empty()).await;
            assert_eq!(
                sent(&api, "POST").await,
                [(
                    format!("/blocs/{}/move", bloc_id(2)),
                    json!({ "position": 0 })
                )]
            );

            // Supprimé, un bloc peut être recréé à son rang, avec ses textes.
            imp.delete_bloc(&bloc_id(0));
            assert_eq!(names(&imp.blocs), [bloc_id(2), bloc_id(1)]);
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Bloc supprimé");
            assert!(imp.toast.offers_undo());
            assert_eq!(
                sent(&api, "DELETE").await,
                [(format!("/blocs/{}", bloc_id(0)), Value::Null)]
            );

            imp.toast.undo();
            assert!(!imp.toast.is_shown());
            until(async || sent(&api, "POST").await.len() == 2).await;
            assert_eq!(
                sent(&api, "POST").await[1],
                (
                    format!("/projects/{PROJECT}/blocs"),
                    json!({
                        "kind": "text",
                        "position": 1,
                        "translations": [
                            { "languageCode": "fr", "title": "Pourquoi", "content": "Contenu." }
                        ],
                    })
                )
            );
        });
    }
    /// La ligne d'un bloc dans la liste.
    fn bloc_line(tab: &super::super::InfosTab, id: &str) -> Option<gtk::Widget> {
        let mut row = tab.imp().blocs.first_child();
        while let Some(widget) = row {
            if widget.widget_name() == id {
                return Some(widget);
            }
            row = widget.next_sibling();
        }
        None
    }

    /// Le titre affiché d'un bloc, et si un point le dit non enregistré.
    fn shown_bloc(tab: &super::super::InfosTab, id: &str) -> Option<(String, bool)> {
        let row = bloc_line(tab, id)?;
        let (mut title, mut unsaved) = (String::new(), false);
        let mut child = row.first_child();
        while let Some(widget) = child {
            child = widget.next_sibling();
            unsaved |= widget.has_css_class("unsaved");
            let label = widget
                .first_child()
                .and_downcast::<gtk::Button>()
                .and_then(|name| name.child())
                .and_downcast::<gtk::Label>();
            if let Some(label) = label {
                title = label.label().to_string();
            }
        }
        Some((title, unsaved))
    }

    #[gtk::test]
    fn a_bloc_keeps_what_was_typed_until_saved_or_cancelled() {
        let api = prepare(project_server(
            project(FRENCH),
            &[("PUT", "/v1/blocs/[^/]+/translations/[a-z]+")],
        ));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            let id = bloc_id(0);
            let refill = || imp.fill_blocs(&imp.info.borrow().clone());
            let shown = || shown_bloc(&tab, &id);
            assert_eq!(shown(), Some(("Pourquoi".to_owned(), false)));

            let dialog = imp.bloc_dialog(&id).expect("le bloc s'ouvre");
            assert_eq!(
                dialog.written(),
                ("Pourquoi".to_owned(), "Contenu.".to_owned())
            );
            assert_eq!(dialog.status(), "Enregistré");
            dialog.write("Pourquoi ce projet", "Contenu **neuf**.");

            // Fermée sans enregistrer, la fenêtre laisse sa saisie à la liste.
            refill();
            assert_eq!(shown(), Some(("Pourquoi ce projet".to_owned(), true)));
            let dialog = imp.bloc_dialog(&id).expect("le bloc se rouvre");
            assert_eq!(
                dialog.written(),
                (
                    "Pourquoi ce projet".to_owned(),
                    "Contenu **neuf**.".to_owned()
                )
            );
            assert_eq!(dialog.status(), "Non enregistré");

            // « Annuler » l'abandonne.
            WidgetExt::activate_action(&dialog, "bloc.cancel", None).unwrap();
            refill();
            assert_eq!(shown(), Some(("Pourquoi".to_owned(), false)));
            assert!(sent(&api, "PUT").await.is_empty());

            // Enregistrée, la saisie part dans sa langue et n'est plus gardée.
            let dialog = imp.bloc_dialog(&id).expect("le bloc se rouvre");
            dialog.write("Pourquoi", "Contenu neuf.");
            assert!(!imp.drafts.borrow().is_empty());
            WidgetExt::activate_action(&dialog, "bloc.save", None).unwrap();
            until(async || imp.drafts.borrow().is_empty()).await;
            assert_eq!(
                sent(&api, "PUT").await,
                [(
                    format!("/blocs/{id}/translations/fr"),
                    json!({ "title": "Pourquoi", "content": "Contenu neuf." })
                )]
            );
        });
    }

    #[gtk::test]
    fn an_added_bloc_is_created_when_it_is_saved() {
        let api = prepare(project_server(
            project(FRENCH),
            &[("POST", "/v1/projects/[^/]+/blocs")],
        ));
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // Un bloc ajouté est dans la liste, sans exister encore.
            let first = imp.new_bloc("video").expect("un projet est affiché");
            assert_eq!(first, "nouveau-1");
            assert_eq!(
                names(&imp.blocs),
                [bloc_id(0), bloc_id(1), bloc_id(2), first.clone()]
            );
            assert_eq!(
                shown_bloc(&tab, &first),
                Some(("Nouveau bloc".to_owned(), true))
            );
            assert!(bloc_line(&tab, &first).is_some_and(|row| row.has_css_class("added")));

            // Sa corbeille l'abandonne : l'API n'en a rien su.
            imp.remove_bloc(&first);
            assert_eq!(names(&imp.blocs), [bloc_id(0), bloc_id(1), bloc_id(2)]);
            assert!(sent(&api, "DELETE").await.is_empty());

            let second = imp.new_bloc("text").expect("un projet est affiché");
            let dialog = imp.bloc_dialog(&second).expect("le bloc s'ouvre");
            assert_eq!(dialog.status(), "Non enregistré");
            dialog.write("Essai", "Un texte.");
            imp.fill_blocs(&imp.info.borrow().clone());
            assert_eq!(shown_bloc(&tab, &second), Some(("Essai".to_owned(), true)));

            WidgetExt::activate_action(&dialog, "bloc.save", None).unwrap();
            until(async || imp.drafts.borrow().is_empty()).await;
            assert_eq!(
                sent(&api, "POST").await,
                [(
                    format!("/projects/{PROJECT}/blocs"),
                    json!({
                        "kind": "text",
                        "translations": [
                            { "languageCode": "fr", "title": "Essai", "content": "Un texte." }
                        ],
                    })
                )]
            );
            // La fiche relue ne montre plus que les blocs de l'API.
            until(async || names(&imp.blocs).len() == 3).await;
        });
    }
}
