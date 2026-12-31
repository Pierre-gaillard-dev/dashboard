//! Les projets du propriétaire, lus depuis l'API.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;

use gtk::glib::subclass::Signal;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::auth::CallError;
use super::board::{Arranged, LoadState, arrange, category, heard};
use super::link::Link;
use super::runtime;
use super::session::Session;
use crate::api;
use crate::dates;
use crate::models::{
    BlocDraft, BlocText, Category, Change, DeletedProject, NewProject, PROJECT_COLORS, Project,
    ProjectBloc, ProjectContents, ProjectInfo, ProjectText, Stack, Summary, color_hint, free_color,
};

/// La langue dans laquelle l'app nomme un projet.
const LANGUAGE: &str = "fr";

/// Le nom affiché : le titre en français, sinon le premier titre connu.
fn name(translations: &[api::ProjectTranslation]) -> String {
    translations
        .iter()
        .find(|translation| translation.language_code == LANGUAGE)
        .or_else(|| translations.first())
        .map(|translation| translation.title.clone())
        .unwrap_or_default()
}

/// « 6 à faire · 2 en cours », comme sur la carte d'un projet. Un compteur
/// à zéro ne s'écrit pas.
fn counts(todo: usize, doing: usize) -> String {
    match (todo, doing) {
        (0, 0) => "Aucun ticket".to_owned(),
        (todo, 0) => format!("{todo} à faire"),
        (0, doing) => format!("{doing} en cours"),
        (todo, doing) => format!("{todo} à faire · {doing} en cours"),
    }
}

/// Le jour du premier ticket d'un projet, créé ou commencé.
fn first_day(tickets: &[api::Ticket]) -> Option<chrono::NaiveDate> {
    tickets
        .iter()
        .map(|ticket| {
            let created = dates::local_day(ticket.created_at);
            ticket
                .start_date
                .map_or(created, |started| dates::local_day(started).min(created))
        })
        .min()
}

/// Ce qu'il faut pour remettre à sa place un ticket terminé depuis l'accueil.
#[derive(Debug, Clone)]
struct Reopen {
    project: String,
    ticket: String,
    status_id: uuid::Uuid,
    position: i64,
}

/// Le rang que prend un projet lâché sur un autre, avant ou après lui.
/// `None` s'il ne change pas de place.
pub fn slot(order: &[String], moved: &str, target: &str, after: bool) -> Option<usize> {
    let from = order.iter().position(|id| id == moved)?;
    let others: Vec<&String> = order.iter().filter(|id| *id != moved).collect();
    let to = others.iter().position(|id| *id == target)? + usize::from(after);
    (to != from).then_some(to)
}

/// Pourquoi un enregistrement n'a pas abouti.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// L'adresse ou le nom demandé est déjà pris.
    Taken,
    /// L'API n'a pas répondu, ou a refusé pour une autre raison.
    Failed,
}

/// Journalise un refus et dit de quelle sorte il est.
pub(super) fn refusal<E: std::fmt::Debug>(error: CallError<E>, conflict: SaveError) -> SaveError {
    glib::g_warning!("overkill", "données : {error:?}");
    match error {
        CallError::Api(answer) if answer.status == 409 => conflict,
        _ => SaveError::Failed,
    }
}

/// Une adresse lisible dans une URL : « GTK 4 » donne `gtk-4`.
pub fn slug(title: &str) -> String {
    let mut slug = String::new();
    for letter in title.to_lowercase().chars() {
        let plain = match letter {
            'à' | 'â' | 'ä' => 'a',
            'ç' => 'c',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            other => other,
        };
        if plain.is_ascii_alphanumeric() {
            slug.push(plain);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

/// Une adresse de page : des minuscules, des chiffres et des tirets seuls.
pub fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 120
        && slug.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit())
        })
}

/// Une adresse web, ou rien si le champ est vide. `Err` si elle est
/// incomplète.
pub fn web_address(text: &str) -> Result<Option<url::Url>, ()> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    match url::Url::parse(text) {
        Ok(address)
            if matches!(address.scheme(), "http" | "https")
                && address.host_str().is_some_and(|host| host.contains('.'))
                && text.len() <= 2048 =>
        {
            Ok(Some(address))
        }
        _ => Err(()),
    }
}

/// Les technologies dont le nom contient la recherche, et s'il faut
/// proposer de créer celle qui est cherchée : aucune ne porte déjà ce nom.
pub fn matching_stacks<'a>(catalog: &'a [Stack], query: &str) -> (Vec<&'a Stack>, bool) {
    let query = query.trim().to_lowercase();
    let found = catalog
        .iter()
        .filter(|stack| stack.title.to_lowercase().contains(&query))
        .collect();
    let known = catalog
        .iter()
        .any(|stack| stack.title.to_lowercase() == query);
    (found, !query.is_empty() && !known)
}

/// Une image principale ne dépasse pas ce poids, ni ce temps de chargement.
const PICTURE_MAX: usize = 8 * 1024 * 1024;
const PICTURE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

/// La couleur d'une technologie créée depuis l'app : l'API en demande une,
/// la fiche n'en choisit pas.
const NEW_STACK_COLOR: &str = "#8A8FA3";

/// La couleur de l'API qui porte ce nom.
fn project_color(name: &str) -> Option<api::ProjectColor> {
    use api::ProjectColor::{Blue, Copper, Grey, Olive, Pink, Purple, Teal};
    [Blue, Copper, Teal, Pink, Purple, Olive, Grey]
        .into_iter()
        .find(|color| color.as_str() == name)
}

fn stack(stack: &api::Stack) -> Stack {
    Stack {
        id: stack.id.to_string(),
        title: stack.title.clone(),
        color: stack.color.clone(),
    }
}

fn info(detail: api::ProjectDetail, stacks: &[api::Stack]) -> ProjectInfo {
    let mut blocs = detail.blocs;
    blocs.sort_by_key(|bloc| bloc.position);
    let mut catalog: Vec<Stack> = stacks.iter().map(stack).collect();
    catalog.sort_by_key(|stack| stack.title.to_lowercase());
    ProjectInfo {
        texts: detail
            .translations
            .iter()
            .map(|translation| ProjectText {
                language: translation.language_code.clone(),
                title: translation.title.clone(),
                slug: translation.slug.clone(),
                meta_title: translation.meta_title.clone(),
                description: translation.meta_description.clone(),
            })
            .collect(),
        public: detail.is_public,
        featured: detail.is_featured,
        cover_url: detail.cover_url.map(String::from),
        github_url: detail.github_url.map(String::from),
        site_url: detail.prod_url.map(String::from),
        stacks: detail
            .stack_ids
            .iter()
            .filter_map(|id| stacks.iter().find(|stack| &stack.id.to_string() == id))
            .map(stack)
            .collect(),
        catalog,
        started: detail.start_date,
        ended: detail.end_date,
        blocs: blocs
            .into_iter()
            .map(|bloc| ProjectBloc {
                id: bloc.id.to_string(),
                title: bloc
                    .translations
                    .iter()
                    .find(|translation| translation.language_code == LANGUAGE)
                    .or_else(|| bloc.translations.first())
                    .map(|translation| translation.title.clone())
                    .unwrap_or_default(),
                kind: bloc.kind.as_str().to_owned(),
                integration_url: bloc.integration_url.map(String::from),
                texts: bloc
                    .translations
                    .into_iter()
                    .map(|translation| BlocText {
                        language: translation.language_code,
                        title: translation.title,
                        content: translation.content,
                    })
                    .collect(),
            })
            .collect(),
    }
}

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Projects)]
    pub struct Projects {
        #[property(get, builder(LoadState::default()))]
        pub state: Cell<LoadState>,
        pub session: OnceCell<Session>,
        pub list: OnceCell<gio::ListStore>,
        pub active: OnceCell<gio::ListStore>,
        /// Les projets supprimés, le dernier en premier.
        pub deleted: RefCell<Vec<DeletedProject>>,
        /// Où en est la lecture des tickets de tous les projets : l'accueil
        /// n'a rien à montrer avant.
        #[property(get, builder(LoadState::default()))]
        pub summary: Cell<LoadState>,
        /// Les statuts, et les tickets de chaque projet tels que l'API les
        /// écrit : de quoi terminer un ticket hors de son projet.
        pub statuses: RefCell<Vec<api::Status>>,
        pub tickets: RefCell<HashMap<String, Vec<api::Ticket>>>,
        /// Les mêmes tickets, rangés : la recherche les lit tous.
        pub arranged: RefCell<HashMap<String, Rc<Arranged>>>,
        pub(super) reopen: RefCell<Option<Reopen>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Projects {
        const NAME: &'static str = "OverkillProjects";
        type Type = super::Projects;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Projects {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    Signal::builder("changed").build(),
                    // Un projet vient d'être supprimé : son identifiant, son nom.
                    Signal::builder("deleted")
                        .param_types([String::static_type(), String::static_type()])
                        .build(),
                ]
            })
        }
    }
}

glib::wrapper! {
    /// La liste des projets. Les widgets lisent [`Projects::list`].
    pub struct Projects(ObjectSubclass<imp::Projects>);
}

impl Projects {
    pub fn new(session: &Session) -> Self {
        let projects: Self = glib::Object::new();
        let imp = projects.imp();
        imp.session.set(session.clone()).ok();
        imp.list.set(gio::ListStore::new::<Project>()).ok();
        imp.active.set(gio::ListStore::new::<Project>()).ok();
        projects
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("le service est créé avec la session")
    }

    /// L'état du lien avec le serveur : une action refusée y lit si elle
    /// peut être refaite.
    pub fn link(&self) -> Link {
        self.session().link().clone()
    }

    /// Les projets, dans l'ordre choisi par le propriétaire.
    pub fn list(&self) -> &gio::ListStore {
        self.imp()
            .list
            .get()
            .expect("le service est créé avec sa liste")
    }

    /// Les projets en cours, dans le même ordre : ceux que montrent les
    /// cartes et le fil d'Ariane. Un projet terminé n'y est plus.
    pub fn active(&self) -> &gio::ListStore {
        self.imp()
            .active
            .get()
            .expect("le service est créé avec sa liste")
    }

    /// Prévient quand ce que la liste sait d'un projet a changé : ses dates,
    /// ses technologies, ses tickets, sa place.
    pub fn connect_changed<F: Fn(&Self) + 'static>(&self, callback: F) -> glib::SignalHandlerId {
        self.connect_local("changed", false, move |values| {
            let projects = values[0].get::<Self>().expect("l'émetteur est le service");
            callback(&projects);
            None
        })
    }

    /// Prévient qu'un projet vient d'être supprimé, avec son identifiant et
    /// son nom : de quoi le dire, et offrir de l'annuler.
    pub fn connect_deleted<F: Fn(&str, &str) + 'static>(
        &self,
        callback: F,
    ) -> glib::SignalHandlerId {
        self.connect_local("deleted", false, move |values| {
            let id = values[1].get::<String>().expect("un identifiant");
            let name = values[2].get::<String>().expect("un nom");
            callback(&id, &name);
            None
        })
    }

    /// Les projets supprimés, encore récupérables : le dernier supprimé en
    /// premier.
    pub fn deleted(&self) -> Vec<DeletedProject> {
        self.imp().deleted.borrow().clone()
    }

    /// Range les projets en cours d'après les dates lues, puis prévient.
    fn settle(&self) {
        let today = dates::today();
        let wanted: Vec<Project> = self
            .list()
            .iter::<Project>()
            .flatten()
            .filter(|project| !project.finished(today))
            .collect();
        let active = self.active();
        let same = active.n_items() as usize == wanted.len()
            && active
                .iter::<Project>()
                .flatten()
                .zip(&wanted)
                .all(|(shown, wanted)| shown == *wanted);
        if !same {
            active.splice(0, active.n_items(), &wanted);
        }
        self.emit_by_name::<()>("changed", &[]);
    }

    pub fn find(&self, id: &str) -> Option<Project> {
        self.list()
            .iter::<Project>()
            .flatten()
            .find(|project| project.id() == id)
    }

    fn set_state(&self, state: LoadState) {
        if self.imp().state.replace(state) != state {
            self.notify_state();
        }
    }

    fn set_summary(&self, summary: LoadState) {
        if self.imp().summary.replace(summary) != summary {
            self.notify_summary();
        }
    }

    /// Tous les tickets d'un projet, rangés par section. `None` tant qu'ils
    /// n'ont pas été lus.
    pub fn tickets_of(&self, project: &str) -> Option<Rc<Arranged>> {
        self.imp().arranged.borrow().get(project).cloned()
    }

    /// Vide la liste : la session est fermée.
    pub fn clear(&self) {
        let imp = self.imp();
        self.list().remove_all();
        self.active().remove_all();
        imp.deleted.borrow_mut().clear();
        imp.statuses.borrow_mut().clear();
        imp.tickets.borrow_mut().clear();
        imp.arranged.borrow_mut().clear();
        imp.reopen.replace(None);
        self.set_state(LoadState::Idle);
        self.set_summary(LoadState::Idle);
    }

    /// Lit les projets, puis le résumé de leurs tickets. Un projet déjà
    /// affiché garde son objet : seules ses propriétés changent. Une liste
    /// déjà lue reste affichée si sa relecture échoue.
    pub async fn load(&self) {
        if self.state() == LoadState::Loading {
            return;
        }
        // Une liste déjà lue reste pendant sa relecture, même vide.
        let read = self.state() == LoadState::Ready;
        if !read {
            self.set_state(LoadState::Loading);
        }
        let answer = self
            .session()
            .read(|client| async move { client.list_projects().await })
            .await;
        let Some(mut fetched) = heard(answer) else {
            if read {
                // La liste affichée reste : c'est le lien qui dit la coupure.
                self.link().reading_failed();
            } else {
                self.set_state(LoadState::Failed);
            }
            return;
        };
        // Sans réponse, la liste des supprimés reste celle d'avant.
        let deleted = self
            .session()
            .read(|client| async move { client.list_deleted_projects().await })
            .await;
        if let Some(deleted) = heard(deleted) {
            let deleted = deleted
                .iter()
                .map(|project| DeletedProject {
                    id: project.id.to_string(),
                    name: name(&project.translations),
                    color: project.color.as_str().to_owned(),
                    erased: dates::local_day(project.purge_at),
                })
                .collect();
            self.imp().deleted.replace(deleted);
        }
        fetched.sort_by_key(|project| project.position);
        // Le nom des technologies : la fenêtre des projets terminés les cite.
        let stacks = self
            .session()
            .read(|client| async move { client.list_stacks().await })
            .await;
        let stacks = heard(stacks).unwrap_or_default();

        let fresh: Vec<Project> = fetched
            .iter()
            .map(|project| {
                let id = project.id.to_string();
                let name = name(&project.translations);
                let shown = self.find(&id).unwrap_or_else(|| Project::new(&id, "", ""));
                shown.set_name(name);
                if shown.color() != project.color.as_str() {
                    shown.set_color(project.color.as_str());
                }
                let cover = project.cover_url.as_ref().map(url::Url::to_string);
                // La carte recharge l'image à chaque changement d'adresse.
                if shown.cover() != cover.clone().unwrap_or_default() {
                    shown.set_cover(cover.unwrap_or_default());
                }
                shown.update_span(|span| {
                    span.started = project.start_date;
                    span.ended = project.end_date;
                    span.created = Some(dates::local_day(project.created_at));
                    span.presentation = project
                        .translations
                        .iter()
                        .find(|translation| translation.language_code == LANGUAGE)
                        .and_then(|translation| translation.meta_description.clone());
                    span.stacks = project
                        .stack_ids
                        .iter()
                        .filter_map(|id| stacks.iter().find(|stack| &stack.id.to_string() == id))
                        .map(|stack| stack.title.clone())
                        .collect();
                });
                shown
            })
            .collect();
        let list = self.list();
        let same_order = list.n_items() as usize == fresh.len()
            && list
                .iter::<Project>()
                .flatten()
                .zip(&fresh)
                .all(|(shown, fresh)| shown == *fresh);
        if !same_order {
            list.splice(0, list.n_items(), &fresh);
        }
        self.settle();
        self.set_state(LoadState::Ready);

        self.load_summaries(&fresh).await;
    }

    /// Le résumé des tickets de chaque projet : ses compteurs, ses tickets
    /// en cours et à faire, les jours de fin de ses tickets terminés. Un
    /// résumé déjà lu reste si sa relecture échoue ; jamais lu, il n'est dit
    /// lu que si tous les projets l'ont été.
    async fn load_summaries(&self, projects: &[Project]) {
        let read = self.summary() == LoadState::Ready;
        if !read {
            self.set_summary(LoadState::Loading);
        }
        let session = self.session();
        let statuses = session
            .read(|client| async move { client.list_statuses().await })
            .await;
        let Some(statuses) = heard(statuses) else {
            if !read {
                self.set_summary(LoadState::Failed);
            }
            return;
        };
        self.imp().statuses.replace(statuses);
        let mut complete = true;
        for project in projects {
            complete &= self.read_summary(project).await;
        }
        if complete || read {
            self.set_summary(LoadState::Ready);
        } else {
            self.set_summary(LoadState::Failed);
        }
        // Les tickets terminés et le premier ticket de chaque projet sont lus.
        self.emit_by_name::<()>("changed", &[]);
    }

    /// Lit les tickets d'un projet et pose leur résumé. Renvoie `false` si
    /// l'API n'a pas répondu : le projet garde ce qui était lu de lui.
    async fn read_summary(&self, project: &Project) -> bool {
        let session = self.session();
        let id = project.id();
        let tickets = session
            .read(move |client| {
                let id = id.clone();
                async move { client.list_tickets(&id, None).await }
            })
            .await;
        let id = project.id();
        let labels = session
            .read(move |client| {
                let id = id.clone();
                async move { client.list_labels(&id).await }
            })
            .await;
        let (Some(tickets), Some(labels)) = (heard(tickets), heard(labels)) else {
            return false;
        };
        let arranged = arrange(&tickets, &self.imp().statuses.borrow(), &labels);
        project.update_span(|span| {
            span.done = arranged.done.len();
            span.first_ticket = first_day(&tickets);
        });
        let counts = counts(arranged.todo.len(), arranged.doing.len());
        let summary = Summary {
            ended: arranged
                .done
                .iter()
                .filter_map(|ticket| ticket.ended)
                .collect(),
            doing: arranged.doing.clone(),
            todo: arranged.todo.clone(),
        };
        let imp = self.imp();
        imp.tickets.borrow_mut().insert(project.id(), tickets);
        imp.arranged
            .borrow_mut()
            .insert(project.id(), Rc::new(arranged));
        project.summarize(&counts, summary);
        true
    }

    /// Termine un ticket hors de son projet, depuis l'accueil. Le résumé du
    /// projet est relu ; [`Self::reopen_ticket`] défait l'action.
    pub async fn finish_ticket(&self, project: &str, ticket: &str) -> bool {
        let imp = self.imp();
        let found = imp.tickets.borrow().get(project).and_then(|tickets| {
            tickets
                .iter()
                .find(|known| known.id.to_string() == ticket)
                .cloned()
        });
        // La première colonne des tickets terminés.
        let done = imp
            .statuses
            .borrow()
            .iter()
            .filter(|status| category(&status.category) == Category::Done)
            .min_by_key(|status| status.position)
            .map(|status| status.id);
        let (Some(found), Some(done)) = (found, done) else {
            return false;
        };
        let request = api::TicketMove {
            status_id: Some(done),
            ..Default::default()
        };
        let finished = self.move_ticket(project, ticket, request).await;
        imp.reopen.replace(finished.then(|| Reopen {
            project: project.to_owned(),
            ticket: ticket.to_owned(),
            status_id: found.status_id,
            position: found.position,
        }));
        finished
    }

    /// Remet à sa place le ticket que [`Self::finish_ticket`] vient de
    /// terminer. Refusée, l'action peut être refaite.
    pub async fn reopen_ticket(&self) -> bool {
        let Some(reopen) = self.imp().reopen.borrow().clone() else {
            return false;
        };
        let request = api::TicketMove {
            status_id: Some(reopen.status_id),
            parent_id: None,
            position: Some(reopen.position),
        };
        let reopened = self
            .move_ticket(&reopen.project, &reopen.ticket, request)
            .await;
        if reopened {
            self.imp().reopen.replace(None);
        }
        reopened
    }

    async fn move_ticket(&self, project: &str, ticket: &str, request: api::TicketMove) -> bool {
        let id = ticket.to_owned();
        let moved = self
            .session()
            .call(move |client| {
                let (id, request) = (id.clone(), request.clone());
                async move { client.move_ticket(&id, request).await }
            })
            .await;
        if heard(moved).is_none() {
            return false;
        }
        if let Some(project) = self.find(project) {
            // Le résumé affiché reste : c'est le lien qui dit la coupure.
            if !self.read_summary(&project).await {
                self.link().reading_failed();
            }
            self.emit_by_name::<()>("changed", &[]);
        }
        true
    }

    /// Déplace un projet au rang `to` de la liste. La liste le montre tout
    /// de suite ; un refus de l'API la relit.
    pub async fn move_project(&self, id: &str, to: usize) -> bool {
        let list = self.list();
        let Some(from) = list
            .iter::<Project>()
            .flatten()
            .position(|project| project.id() == id)
        else {
            return false;
        };
        let to = to.min(list.n_items() as usize - 1);
        if to == from {
            return true;
        }
        if let Some(project) = list.item(from as u32).and_downcast::<Project>() {
            list.remove(from as u32);
            list.insert(to as u32, &project);
        }
        self.settle();

        let request = api::Move {
            position: to as i64,
        };
        let id = id.to_owned();
        let moved = self
            .session()
            .call(move |client| {
                let (id, request) = (id.clone(), request.clone());
                async move { client.move_project(&id, request).await }
            })
            .await;
        if heard(moved).is_none() {
            self.load().await;
            return false;
        }
        true
    }

    /// La fiche d'un projet. `None` si l'API ne répond pas.
    pub async fn info(&self, id: &str) -> Option<ProjectInfo> {
        let session = self.session();
        let id = id.to_owned();
        let detail = session
            .read(move |client| {
                let id = id.clone();
                async move { client.get_project(&id).await }
            })
            .await;
        let stacks = session
            .read(|client| async move { client.list_stacks().await })
            .await;
        Some(info(heard(detail)?, &heard(stacks)?))
    }

    /// Enregistre la page d'un projet dans une langue : son titre, son
    /// adresse, son titre de page et sa présentation. L'API remplace la page
    /// entière.
    pub async fn set_page(&self, id: &str, text: &ProjectText) -> Result<(), SaveError> {
        let mut page = api::ProjectTranslationUpsert::new(text.slug.clone(), text.title.clone());
        page.meta_title = Some(text.meta_title.clone());
        page.meta_description = Some(text.description.clone());
        let (id, language) = (id.to_owned(), text.language.clone());
        self.session()
            .call(move |client| {
                let (id, language, page) = (id.clone(), language.clone(), page.clone());
                async move {
                    client
                        .upsert_project_translation(&id, &language, page)
                        .await
                }
            })
            .await
            .map(drop)
            .map_err(|error| refusal(error, SaveError::Taken))
    }

    /// Renomme un projet. Son nom est le titre de sa page : il change dans
    /// chaque langue qui le portait encore, et dans celle que l'app affiche.
    pub async fn rename(&self, id: &str, name: &str) -> bool {
        let Some(info) = self.info(id).await else {
            return false;
        };
        let shown = info
            .texts
            .iter()
            .find(|text| text.language == LANGUAGE)
            .or(info.texts.first())
            .cloned();
        let Some(shown) = shown else {
            return false;
        };
        for text in &info.texts {
            if text.language != shown.language && text.title != shown.title {
                continue;
            }
            let renamed = ProjectText {
                title: name.to_owned(),
                ..text.clone()
            };
            if self.set_page(id, &renamed).await.is_err() {
                return false;
            }
        }
        if let Some(project) = self.find(id) {
            project.set_name(name);
        }
        true
    }

    /// Enregistre un choix fait dans la fiche : lui seul part vers l'API.
    pub async fn change(&self, id: &str, change: Change) -> bool {
        let period = match &change {
            Change::Period { start, end } => Some((*start, *end)),
            _ => None,
        };
        let project = id.to_owned();
        let mut values = api::ProjectUpdate::default();
        match change {
            Change::Public(public) => values.is_public = Some(public),
            Change::Featured(featured) => values.is_featured = Some(featured),
            Change::Cover(address) => values.cover_url = Some(address),
            Change::Links { github, site } => {
                values.github_url = Some(github);
                values.prod_url = Some(site);
            }
            Change::Stacks(ids) => values.stack_ids = Some(ids),
            Change::Period { start, end } => {
                values.start_date = Some(start);
                values.end_date = Some(end);
            }
        }
        let id = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let (id, values) = (id.clone(), values.clone());
                async move { client.update_project(&id, values).await }
            })
            .await;
        if heard(answer).is_none() {
            return false;
        }
        // Une date de fin fait quitter les projets en cours, ou y revenir.
        if let (Some((start, end)), Some(project)) = (period, self.find(&project)) {
            project.update_span(|span| {
                span.started = start;
                span.ended = end;
            });
            self.settle();
        }
        true
    }

    /// Termine un projet : pose sa date de fin et, si `archive`, archive
    /// d'un coup ses tickets à faire et en cours. Rend les tickets archivés,
    /// de quoi le défaire. `None` : rien n'a changé.
    pub async fn finish(
        &self,
        id: &str,
        end: chrono::NaiveDate,
        archive: bool,
    ) -> Option<Vec<String>> {
        let project = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let id = project.clone();
                let request = api::ProjectFinish {
                    end_date: end,
                    archive_open_tickets: archive,
                };
                async move { client.finish_project(&id, request).await }
            })
            .await;
        let finished = heard(answer)?;
        self.set_end(id, Some(end));
        Some(finished.archived_ticket_ids)
    }

    /// Défait la fin d'un projet : remet sa date de fin d'avant, et sort
    /// `tickets` des archives.
    pub async fn reopen(
        &self,
        id: &str,
        end: Option<chrono::NaiveDate>,
        tickets: Vec<String>,
    ) -> bool {
        let project = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let id = project.clone();
                let request = api::ProjectReopen {
                    end_date: end,
                    ticket_ids: tickets.clone(),
                };
                async move { client.reopen_project(&id, request).await }
            })
            .await;
        if heard(answer).is_none() {
            return false;
        }
        self.set_end(id, end);
        true
    }

    /// Une date de fin fait quitter les projets en cours, ou y revenir.
    fn set_end(&self, id: &str, end: Option<chrono::NaiveDate>) {
        if let Some(project) = self.find(id) {
            project.update_span(|span| span.ended = end);
            self.settle();
        }
    }

    /// Les couleurs d'un projet, chacune avec ce que dit son infobulle : son
    /// nom, et les projets qui l'ont déjà. `except` n'est pas cité : c'est
    /// le projet dont la couleur se choisit.
    pub fn colors(&self, except: Option<&str>) -> Vec<(String, String)> {
        let taken: Vec<(String, String)> = self
            .list()
            .iter::<Project>()
            .flatten()
            .filter(|project| Some(project.id().as_str()) != except)
            .map(|project| (project.color(), project.name()))
            .collect();
        PROJECT_COLORS
            .iter()
            .map(|(color, name)| {
                let holders: Vec<String> = taken
                    .iter()
                    .filter(|(theirs, _)| theirs == color)
                    .map(|(_, holder)| holder.clone())
                    .collect();
                ((*color).to_owned(), color_hint(name, &holders))
            })
            .collect()
    }

    /// La couleur proposée à un nouveau projet : la première libre, sinon
    /// la moins utilisée.
    pub fn free_color(&self) -> &'static str {
        let used: Vec<String> = self
            .list()
            .iter::<Project>()
            .flatten()
            .map(|project| project.color())
            .collect();
        free_color(&used)
    }

    /// Change la couleur d'un projet. Elle change tout de suite à l'écran,
    /// et revient à l'ancienne si l'API refuse.
    pub async fn set_color(&self, id: &str, color: &str) -> bool {
        let (Some(project), Some(wanted)) = (self.find(id), project_color(color)) else {
            return false;
        };
        let before = project.color();
        if before == color {
            return true;
        }
        project.set_color(color);
        self.emit_by_name::<()>("changed", &[]);

        let values = api::ProjectUpdate {
            color: Some(wanted),
            ..api::ProjectUpdate::default()
        };
        let id = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let (id, values) = (id.clone(), values.clone());
                async move { client.update_project(&id, values).await }
            })
            .await;
        if heard(answer).is_none() {
            project.set_color(before);
            self.emit_by_name::<()>("changed", &[]);
            return false;
        }
        true
    }

    /// Télécharge l'image principale d'un projet. `None` si son adresse ne
    /// répond pas, ou si l'image pèse trop.
    pub async fn picture(&self, address: &str) -> Option<glib::Bytes> {
        let address = address.to_owned();
        let bytes = runtime::run(async move {
            let client = reqwest::Client::builder()
                .timeout(PICTURE_TIMEOUT)
                .build()
                .ok()?;
            let mut answer = client
                .get(&address)
                .send()
                .await
                .ok()?
                .error_for_status()
                .ok()?;
            let mut bytes = Vec::new();
            while let Some(chunk) = answer.chunk().await.ok()? {
                bytes.extend_from_slice(&chunk);
                if bytes.len() > PICTURE_MAX {
                    return None;
                }
            }
            Some(bytes)
        })
        .await;
        if bytes.is_none() {
            glib::g_warning!("overkill", "données : image principale illisible");
        }
        bytes.map(glib::Bytes::from_owned)
    }

    /// Ce qui part avec un projet : ses tickets, archivés compris, ses
    /// features et ses blocs. `None` si l'API ne répond pas.
    pub async fn contents(&self, id: &str) -> Option<ProjectContents> {
        let session = self.session();
        let project = id.to_owned();
        let tickets = session
            .read({
                let id = project.clone();
                move |client| {
                    let id = id.clone();
                    let archived = Some(api::ListTicketsIncludeArchived::TrueValue);
                    async move { client.list_tickets(&id, archived).await }
                }
            })
            .await;
        let labels = session
            .read({
                let id = project.clone();
                move |client| {
                    let id = id.clone();
                    async move { client.list_labels(&id).await }
                }
            })
            .await;
        let detail = session
            .read(move |client| {
                let id = project.clone();
                async move { client.get_project(&id).await }
            })
            .await;
        let (tickets, labels, detail) = (heard(tickets)?, heard(labels)?, heard(detail)?);
        let subtickets = tickets
            .iter()
            .filter(|ticket| ticket.parent_id.is_some())
            .count();
        Some(ProjectContents {
            tickets: tickets.len() - subtickets,
            subtickets,
            features: labels.len(),
            blocs: detail.blocs.len(),
            github: detail.github_url.is_some(),
        })
    }

    /// Supprime un projet, avec ses tickets : il quitte la liste, et reste
    /// récupérable parmi les supprimés.
    pub async fn delete(&self, id: &str) -> bool {
        let name = self.find(id).map(|project| project.name());
        let project = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let id = project.clone();
                async move { client.delete_project(&id).await }
            })
            .await;
        if heard(answer).is_none() {
            return false;
        }
        self.load().await;
        self.emit_by_name::<()>("deleted", &[&id, &name.unwrap_or_default()]);
        true
    }

    /// Remet un projet supprimé à sa place, avec ses tickets.
    pub async fn restore(&self, id: &str) -> bool {
        let project = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let id = project.clone();
                async move { client.restore_project(&id).await }
            })
            .await;
        if heard(answer).is_none() {
            return false;
        }
        self.load().await;
        true
    }

    /// Crée un projet, en dernière place, et relit la liste. Rend son
    /// identifiant. L'API déduit l'adresse de sa page de son nom.
    pub async fn create(&self, new: NewProject) -> Result<String, SaveError> {
        let mut request = api::ProjectCreate::new(new.name.trim().to_owned());
        request.color = project_color(&new.color);
        request.github_url = new.github.map(Some);
        request.stack_ids = (!new.stacks.is_empty()).then_some(new.stacks);
        request.start_date = new.started.map(Some);
        let created = self
            .session()
            .call(move |client| {
                let request = request.clone();
                async move { client.create_project(request).await }
            })
            .await
            .map_err(|error| refusal(error, SaveError::Taken))?;
        self.load().await;
        Ok(created.id.to_string())
    }

    /// Les technologies du catalogue, par ordre alphabétique. `None` si
    /// l'API ne répond pas.
    pub async fn catalog(&self) -> Option<Vec<Stack>> {
        let answer = self
            .session()
            .read(|client| async move { client.list_stacks().await })
            .await;
        let mut catalog: Vec<Stack> = heard(answer)?.iter().map(stack).collect();
        catalog.sort_by_key(|stack| stack.title.to_lowercase());
        Some(catalog)
    }

    /// Ajoute une technologie au catalogue.
    pub async fn create_stack(&self, title: &str) -> Option<Stack> {
        let request = api::StackCreate {
            color: NEW_STACK_COLOR.to_owned(),
            slug: slug(title),
            title: title.trim().to_owned(),
        };
        let answer = self
            .session()
            .call(move |client| {
                let request = request.clone();
                async move { client.create_stack(request).await }
            })
            .await;
        heard(answer).as_ref().map(stack)
    }

    /// Déplace un bloc dans la page : `position` est son nouveau rang.
    pub async fn move_bloc(&self, bloc: &str, position: usize) -> bool {
        let bloc = bloc.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let bloc = bloc.clone();
                async move {
                    let position = position as i64;
                    client
                        .move_project_bloc(&bloc, api::Move { position })
                        .await
                }
            })
            .await;
        heard(answer).is_some()
    }

    pub async fn delete_bloc(&self, bloc: &str) -> bool {
        let bloc = bloc.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let bloc = bloc.clone();
                async move { client.delete_project_bloc(&bloc).await }
            })
            .await;
        heard(answer).is_some()
    }

    /// Recrée un bloc supprimé, à son rang. L'API l'a supprimé avec ses
    /// textes : c'est un nouveau bloc, avec le même contenu. Un carrousel ne
    /// se recrée pas.
    pub async fn restore_bloc(&self, id: &str, bloc: &ProjectBloc, position: usize) -> bool {
        let address = bloc.integration_url.as_deref().unwrap_or_default();
        self.create_bloc(id, &bloc.kind, address, &bloc.texts, Some(position))
            .await
    }

    /// Crée un bloc avec ces textes, à ce rang ou en fin de page.
    async fn create_bloc(
        &self,
        id: &str,
        kind: &str,
        address: &str,
        texts: &[BlocText],
        position: Option<usize>,
    ) -> bool {
        let translations: Vec<api::ProjectBlocTranslation> = texts
            .iter()
            .map(|text| api::ProjectBlocTranslation {
                content: text.content.clone(),
                language_code: text.language.clone(),
                title: text.title.clone(),
            })
            .collect();
        let position = position.map(|position| position as i64);
        let request = match (kind, web_address(address)) {
            ("text", _) => {
                api::ProjectBlocCreate::ProjectBlocCreateVariant(api::ProjectBlocCreateVariant {
                    kind: api::ProjectBlocCreateVariantKind::Text,
                    position,
                    translations,
                })
            }
            (kind @ ("demo" | "video"), Ok(Some(address))) => {
                let kind = if kind == "demo" {
                    api::ProjectBlocCreateVariant2Kind::Demo
                } else {
                    api::ProjectBlocCreateVariant2Kind::Video
                };
                api::ProjectBlocCreate::ProjectBlocCreateVariant2(api::ProjectBlocCreateVariant2 {
                    integration_url: address,
                    kind,
                    position,
                    translations,
                })
            }
            _ => return false,
        };
        let id = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let (id, request) = (id.clone(), request.clone());
                async move { client.create_project_bloc(&id, request).await }
            })
            .await;
        heard(answer).is_some()
    }

    /// Enregistre ce qui a été saisi pour un bloc. Sans `saved`, le bloc est
    /// créé en fin de page. Sinon l'API reçoit un appel par changement :
    /// l'adresse intégrée, chaque langue écrite, puis chaque langue vidée.
    /// Le premier refus arrête la suite.
    pub async fn save_bloc(
        &self,
        project: &str,
        draft: &BlocDraft,
        saved: Option<&ProjectBloc>,
    ) -> bool {
        let written: Vec<BlocText> = draft
            .texts
            .iter()
            .filter(|text| text.complete())
            .map(|text| BlocText {
                language: text.language.clone(),
                title: text.title.trim().to_owned(),
                content: text.content.trim().to_owned(),
            })
            .collect();
        let Some(saved) = saved else {
            return self
                .create_bloc(project, &draft.kind, &draft.url, &written, None)
                .await;
        };

        if draft.embeds() && Some(draft.url.trim()) != saved.integration_url.as_deref() {
            let Ok(Some(address)) = web_address(&draft.url) else {
                return false;
            };
            let bloc = saved.id.clone();
            let answer = self
                .session()
                .call(move |client| {
                    let (bloc, address) = (bloc.clone(), address.clone());
                    async move {
                        let request = api::ProjectBlocUpdate {
                            integration_url: Some(address),
                        };
                        client.update_project_bloc(&bloc, request).await
                    }
                })
                .await;
            if heard(answer).is_none() {
                return false;
            }
        }
        for text in written.iter().filter(|text| !saved.texts.contains(text)) {
            let (bloc, text) = (saved.id.clone(), text.clone());
            let answer = self
                .session()
                .call(move |client| {
                    let (bloc, text) = (bloc.clone(), text.clone());
                    async move {
                        let request = api::ProjectBlocTranslationUpsert {
                            content: text.content,
                            title: text.title,
                        };
                        client
                            .upsert_project_bloc_translation(&bloc, &text.language, request)
                            .await
                    }
                })
                .await;
            if heard(answer).is_none() {
                return false;
            }
        }
        // Les langues vidées partent en dernier : l'API refuse de retirer la
        // seule langue d'un bloc.
        let emptied = saved
            .texts
            .iter()
            .filter(|old| !written.iter().any(|text| text.language == old.language));
        for old in emptied {
            let (bloc, language) = (saved.id.clone(), old.language.clone());
            let answer = self
                .session()
                .call(move |client| {
                    let (bloc, language) = (bloc.clone(), language.clone());
                    async move {
                        client
                            .delete_project_bloc_translation(&bloc, &language)
                            .await
                    }
                })
                .await;
            if heard(answer).is_none() {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slug_is_made_of_lowercase_letters_digits_and_dashes() {
        assert_eq!(slug("GTK 4"), "gtk-4");
        assert_eq!(slug("  Écran d'accueil !"), "ecran-d-accueil");
        assert!(valid_slug("dashboard-overkill") && valid_slug("v2"));
        for refused in ["", "Dashboard", "a--b", "-a", "a-", "à-la-carte", "a b"] {
            assert!(!valid_slug(refused), "{refused}");
        }
    }

    #[test]
    fn a_web_address_is_complete_or_absent() {
        assert_eq!(web_address("  "), Ok(None));
        assert!(matches!(
            web_address("https://github.com/moi/depot"),
            Ok(Some(_))
        ));
        for refused in [
            "github.com/moi",
            "https://",
            "ftp://exemple.fr",
            "https://localhost",
        ] {
            assert_eq!(web_address(refused), Err(()), "{refused}");
        }
    }

    #[test]
    fn a_search_finds_technologies_and_offers_to_create_one() {
        let stack = |title: &str| Stack {
            id: title.to_lowercase(),
            title: title.to_owned(),
            color: "#8A8FA3".to_owned(),
        };
        let catalog = [stack("GTK 4"), stack("Kotlin"), stack("Rust")];
        let titles = |query: &str| {
            let (found, create) = matching_stacks(&catalog, query);
            let found: Vec<&str> = found.iter().map(|stack| stack.title.as_str()).collect();
            (found, create)
        };
        assert_eq!(titles(""), (vec!["GTK 4", "Kotlin", "Rust"], false));
        assert_eq!(titles(" t "), (vec!["GTK 4", "Kotlin", "Rust"], true));
        assert_eq!(titles("kot"), (vec!["Kotlin"], true));
        // Le nom existe déjà, à la casse près : rien à créer.
        assert_eq!(titles("rust"), (vec!["Rust"], false));
        assert_eq!(titles("Zig"), (vec![], true));
    }

    #[test]
    fn counts_skip_what_is_empty() {
        assert_eq!(counts(6, 2), "6 à faire · 2 en cours");
        assert_eq!(counts(2, 0), "2 à faire");
        assert_eq!(counts(0, 1), "1 en cours");
        assert_eq!(counts(0, 0), "Aucun ticket");
    }

    #[test]
    fn a_dropped_project_takes_the_side_it_is_dropped_on() {
        let order: Vec<String> = ["a", "b", "c", "d"].map(str::to_owned).to_vec();
        let slot = |moved: &str, target: &str, after: bool| slot(&order, moved, target, after);
        assert_eq!(slot("a", "c", true), Some(2));
        assert_eq!(slot("a", "c", false), Some(1));
        assert_eq!(slot("d", "a", false), Some(0));
        assert_eq!(slot("d", "b", true), Some(2));
        // Sur elle-même, ou du côté où elle est déjà : rien ne change.
        assert_eq!(slot("b", "b", true), None);
        assert_eq!(slot("b", "a", true), None);
        assert_eq!(slot("b", "c", false), None);
        assert_eq!(slot("a", "x", true), None);
    }
}
