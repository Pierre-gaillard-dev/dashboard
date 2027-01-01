//! Les tickets d'un projet, rangés comme l'interface les montre. Chaque
//! modification part à l'API, puis les tickets sont relus : l'API reste la
//! seule à connaître les positions et les dates.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;

use gtk::glib::subclass::Signal;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::attachments::Attachments;
use super::auth::CallError;
use super::link::Link;
use super::projects::{SaveError, refusal, slug};
#[cfg(test)]
use super::runtime;
use super::session::Session;
use crate::api;
use crate::dates;
use crate::models::{Category, Feature, Priority, Ticket, TicketData};

/// Où en est le chargement d'un service de données.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum)]
#[enum_type(name = "OverkillLoadState")]
pub enum LoadState {
    #[default]
    Idle,
    Loading,
    Ready,
    Failed,
}

/// Les tickets d'un projet, par section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arranged {
    pub doing: Vec<TicketData>,
    pub todo: Vec<TicketData>,
    /// Terminés et non archivés, du plus récent au plus ancien.
    pub done: Vec<TicketData>,
    /// Archivés, quel que soit leur statut, du plus récent au plus ancien.
    pub archived: Vec<TicketData>,
}

/// La section d'un ticket de premier niveau.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Doing,
    Todo,
    Done,
    Archived,
}

/// Un ticket retrouvé parmi ceux d'un projet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Located<'a> {
    pub place: Place,
    /// Le ticket de premier niveau qui est ce ticket, ou qui le contient.
    pub card: &'a TicketData,
    pub ticket: &'a TicketData,
    /// Le ticket dont il est un sous-ticket.
    pub parent: Option<&'a TicketData>,
}

impl Arranged {
    /// Les tickets de premier niveau, section par section : en cours, à
    /// faire, terminés, archivés.
    pub fn cards(&self) -> impl Iterator<Item = (Place, &TicketData)> {
        [
            (Place::Doing, &self.doing),
            (Place::Todo, &self.todo),
            (Place::Done, &self.done),
            (Place::Archived, &self.archived),
        ]
        .into_iter()
        .flat_map(|(place, cards)| cards.iter().map(move |card| (place, card)))
    }

    /// Ce ticket, à quelque niveau qu'il soit.
    pub fn locate(&self, id: &str) -> Option<Located<'_>> {
        fn parent_of<'a>(ticket: &'a TicketData, id: &str) -> Option<&'a TicketData> {
            if ticket.subs.iter().any(|sub| sub.id == id) {
                return Some(ticket);
            }
            ticket.subs.iter().find_map(|sub| parent_of(sub, id))
        }
        self.cards().find_map(|(place, card)| {
            Some(Located {
                place,
                card,
                ticket: card.find(id)?,
                parent: parent_of(card, id),
            })
        })
    }
}

pub(super) fn category(value: &api::StatusCategory) -> Category {
    match value {
        api::StatusCategory::Todo => Category::Todo,
        api::StatusCategory::InProgress => Category::InProgress,
        api::StatusCategory::Done => Category::Done,
    }
}

fn feature(label: &api::Label) -> Feature {
    Feature {
        id: label.id.to_string(),
        name: label.name.clone(),
        color: label.color.clone(),
    }
}

fn api_priority(value: Priority) -> Option<api::TicketPriority> {
    match value {
        Priority::None => None,
        Priority::Low => Some(api::TicketPriority::Low),
        Priority::Medium => Some(api::TicketPriority::Medium),
        Priority::High => Some(api::TicketPriority::High),
        Priority::Urgent => Some(api::TicketPriority::Urgent),
    }
}

fn priority(value: Option<&api::TicketPriority>) -> Priority {
    match value {
        None => Priority::None,
        Some(api::TicketPriority::Low) => Priority::Low,
        Some(api::TicketPriority::Medium) => Priority::Medium,
        Some(api::TicketPriority::High) => Priority::High,
        Some(api::TicketPriority::Urgent) => Priority::Urgent,
    }
}

/// Ce qu'il faut pour convertir un ticket de l'API et ses descendants.
struct Tree<'a> {
    statuses: HashMap<uuid::Uuid, (Category, i64)>,
    features: HashMap<String, Feature>,
    /// Les sous-tickets non archivés de chaque ticket, dans leur ordre.
    children: HashMap<uuid::Uuid, Vec<&'a api::Ticket>>,
}

impl Tree<'_> {
    fn build(&self, ticket: &api::Ticket) -> TicketData {
        TicketData {
            id: ticket.id.to_string(),
            parent: ticket.parent_id.map(|id| id.to_string()),
            name: ticket.name.clone(),
            body: ticket.body.clone().filter(|body| !body.trim().is_empty()),
            priority: priority(ticket.priority.as_ref()),
            category: self
                .statuses
                .get(&ticket.status_id)
                .map(|(category, _)| *category)
                .unwrap_or_default(),
            archived: ticket.is_archived,
            // Un ticket n'affiche qu'une feature : la première de ses étiquettes.
            feature: ticket
                .label_ids
                .iter()
                .find_map(|id| self.features.get(id).cloned()),
            started: ticket.start_date.map(dates::local_day),
            ended: ticket.end_date.map(dates::local_day),
            changed: dates::local_day(ticket.updated_at),
            subs: self
                .children
                .get(&ticket.id)
                .into_iter()
                .flatten()
                .map(|sub| self.build(sub))
                .collect(),
        }
    }
}

/// Range les tickets d'un projet. Seuls ceux de premier niveau sont des
/// lignes ; chacun porte ses sous-tickets, à tous les niveaux. Un sous-ticket
/// archivé quitte son parent et rejoint les archivés.
pub fn arrange(
    tickets: &[api::Ticket],
    statuses: &[api::Status],
    labels: &[api::Label],
) -> Arranged {
    let statuses: HashMap<_, _> = statuses
        .iter()
        .map(|status| (status.id, (category(&status.category), status.position)))
        .collect();
    // L'ordre d'une liste : la colonne du statut, puis la place dans la colonne.
    let rank = |ticket: &api::Ticket| {
        let column = statuses.get(&ticket.status_id).map_or(0, |(_, at)| *at);
        (column, ticket.position)
    };
    let mut sorted: Vec<&api::Ticket> = tickets.iter().collect();
    sorted.sort_by_key(|ticket| rank(ticket));

    let mut children: HashMap<uuid::Uuid, Vec<&api::Ticket>> = HashMap::new();
    for ticket in tickets.iter().filter(|ticket| !ticket.is_archived) {
        if let Some(parent) = ticket.parent_id {
            children.entry(parent).or_default().push(ticket);
        }
    }
    // Les sous-tickets suivent le même ordre : ceux qui sont cochés
    // descendent sous ceux qui restent.
    for subs in children.values_mut() {
        subs.sort_by_key(|sub| rank(sub));
    }
    let tree = Tree {
        features: labels
            .iter()
            .map(|label| (label.id.to_string(), feature(label)))
            .collect(),
        statuses,
        children,
    };

    let mut arranged = Arranged::default();
    for ticket in sorted {
        let top = ticket.parent_id.is_none();
        if !top && !ticket.is_archived {
            continue;
        }
        let data = tree.build(ticket);
        let section = match (data.archived, data.category) {
            (true, _) => &mut arranged.archived,
            (false, Category::InProgress) => &mut arranged.doing,
            (false, Category::Todo) => &mut arranged.todo,
            (false, Category::Done) => &mut arranged.done,
        };
        section.push(data);
    }
    arranged
        .done
        .sort_by_key(|ticket| std::cmp::Reverse(ticket.ended));
    arranged
        .archived
        .sort_by_key(|ticket| std::cmp::Reverse(ticket.changed));
    arranged
}

/// Ce qu'il faut pour défaire la dernière action annulable.
#[derive(Debug, Clone)]
enum Undo {
    /// Remettre le ticket dans son statut, à sa place. `parent` est le
    /// parent à lui rendre, si l'action l'en a changé.
    Move {
        id: String,
        status_id: uuid::Uuid,
        position: i64,
        parent: Option<Option<uuid::Uuid>>,
    },
    Unarchive {
        id: String,
    },
    /// Retirer le ticket qui vient d'être créé.
    Created {
        id: String,
    },
}

/// Ce qui a été lu d'un projet : ses features, puis ses tickets.
type Known = (Vec<api::Label>, Vec<api::Ticket>);

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Board)]
    pub struct Board {
        #[property(get, builder(LoadState::default()))]
        pub state: Cell<LoadState>,
        pub session: OnceCell<Session>,
        pub project: RefCell<Option<String>>,
        /// Ignore la réponse d'un chargement dépassé par un autre.
        pub generation: Cell<u64>,
        pub statuses: RefCell<Vec<api::Status>>,
        pub labels: RefCell<Vec<api::Label>>,
        pub tickets: RefCell<Vec<api::Ticket>>,
        /// Les features et les tickets déjà lus, par projet : un projet
        /// rouvert les montre sans attendre, même sans serveur.
        pub known: RefCell<HashMap<String, Known>>,
        pub lists: OnceCell<[gio::ListStore; 4]>,
        pub(super) undo: RefCell<Option<Undo>>,
        /// Les fichiers joints aux tickets.
        pub attachments: OnceCell<Attachments>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Board {
        const NAME: &'static str = "OverkillBoard";
        type Type = super::Board;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Board {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| vec![Signal::builder("changed").build()])
        }
    }
}

glib::wrapper! {
    /// Les tickets du projet ouvert. Les widgets lisent ses quatre listes et
    /// agissent par ses méthodes.
    pub struct Board(ObjectSubclass<imp::Board>);
}

impl Board {
    pub fn new(session: &Session) -> Self {
        let board: Self = glib::Object::new();
        let imp = board.imp();
        imp.session.set(session.clone()).ok();
        imp.attachments.set(Attachments::new(session)).ok();
        imp.lists
            .set(std::array::from_fn(|_| gio::ListStore::new::<Ticket>()))
            .ok();
        board
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("le tableau est créé avec la session")
    }

    fn lists(&self) -> &[gio::ListStore; 4] {
        self.imp()
            .lists
            .get()
            .expect("le tableau est créé avec ses listes")
    }

    /// Les fichiers joints aux tickets.
    pub fn attachments(&self) -> &Attachments {
        self.imp()
            .attachments
            .get()
            .expect("le tableau est créé avec ses pièces jointes")
    }

    /// L'état du lien avec le serveur : une action refusée y lit si elle
    /// peut être refaite.
    pub fn link(&self) -> Link {
        self.session().link().clone()
    }

    pub fn doing(&self) -> &gio::ListStore {
        &self.lists()[0]
    }

    pub fn todo(&self) -> &gio::ListStore {
        &self.lists()[1]
    }

    pub fn done(&self) -> &gio::ListStore {
        &self.lists()[2]
    }

    pub fn archived(&self) -> &gio::ListStore {
        &self.lists()[3]
    }

    /// La liste d'une section ouverte. Les tickets terminés n'en ont pas.
    pub fn section(&self, category: Category) -> &gio::ListStore {
        match category {
            Category::InProgress => self.doing(),
            Category::Todo => self.todo(),
            Category::Done => self.done(),
        }
    }

    /// Les listes ont été refaites.
    pub fn connect_changed<F: Fn(&Self) + 'static>(&self, callback: F) -> glib::SignalHandlerId {
        self.connect_local("changed", false, move |values| {
            let board = values[0].get::<Self>().expect("l'émetteur est le tableau");
            callback(&board);
            None
        })
    }

    /// Un ticket ou un sous-ticket, où qu'il soit rangé.
    pub fn find(&self, id: &str) -> Option<TicketData> {
        self.lists().iter().find_map(|list| {
            list.iter::<Ticket>()
                .flatten()
                .find_map(|ticket| ticket.data().find(id).cloned())
        })
    }

    /// L'identifiant du projet ouvert.
    pub fn project(&self) -> Option<String> {
        self.imp().project.borrow().clone()
    }

    /// Vrai si la dernière action peut être défaite.
    pub fn can_undo(&self) -> bool {
        self.imp().undo.borrow().is_some()
    }

    fn set_state(&self, state: LoadState) {
        if self.imp().state.replace(state) != state {
            self.notify_state();
        }
    }

    /// Ouvre un projet et lit ses tickets. Un projet déjà lu montre tout de
    /// suite ce qui est connu de lui ; les autres vident les listes.
    pub async fn open(&self, project_id: &str) {
        let imp = self.imp();
        let generation = imp.generation.get() + 1;
        imp.generation.set(generation);
        imp.project.replace(Some(project_id.to_owned()));
        imp.undo.replace(None);
        let known = imp.known.borrow().get(project_id).cloned();
        let read = known.is_some();
        // Les features sont propres au projet : celles du précédent partent.
        let (labels, tickets) = known.unwrap_or_default();
        imp.labels.replace(labels);
        imp.tickets.replace(tickets);
        self.rebuild();
        self.set_state(if read {
            LoadState::Ready
        } else {
            LoadState::Loading
        });

        let session = self.session();
        let statuses = session
            .read(|client| async move { client.list_statuses().await })
            .await;
        let id = project_id.to_owned();
        let labels = session
            .read(move |client| {
                let id = id.clone();
                async move { client.list_labels(&id).await }
            })
            .await;
        let tickets = self.fetch_tickets(project_id).await;
        if imp.generation.get() != generation {
            return;
        }

        match (heard(statuses), heard(labels), tickets) {
            (Some(statuses), Some(labels), Some(tickets)) => {
                imp.statuses.replace(statuses);
                imp.labels.replace(labels);
                imp.tickets.replace(tickets);
                self.keep();
                self.rebuild();
                self.settle(LoadState::Ready);
            }
            // Les tickets affichés restent : c'est le lien qui dit la coupure.
            _ if read => {
                self.link().reading_failed();
                self.settle(LoadState::Ready);
            }
            _ => self.settle(LoadState::Failed),
        }
    }

    /// La lecture d'un projet est finie. L'état est dit même s'il n'a pas
    /// changé : un projet déjà lu était prêt avant d'être relu.
    fn settle(&self, state: LoadState) {
        self.imp().state.set(state);
        self.notify_state();
    }

    /// Oublie tout ce qui a été lu : la session est fermée.
    pub fn forget(&self) {
        let imp = self.imp();
        imp.generation.set(imp.generation.get() + 1);
        imp.project.replace(None);
        imp.known.borrow_mut().clear();
        imp.labels.replace(Vec::new());
        imp.tickets.replace(Vec::new());
        imp.undo.replace(None);
        self.attachments().forget();
        self.rebuild();
        self.set_state(LoadState::Idle);
    }

    /// Retient ce qui vient d'être lu du projet ouvert.
    fn keep(&self) {
        let imp = self.imp();
        if let Some(project) = imp.project.borrow().clone() {
            let read = (imp.labels.borrow().clone(), imp.tickets.borrow().clone());
            imp.known.borrow_mut().insert(project, read);
        }
    }

    async fn fetch_tickets(&self, project_id: &str) -> Option<Vec<api::Ticket>> {
        let id = project_id.to_owned();
        let tickets = self
            .session()
            .read(move |client| {
                let id = id.clone();
                let archived = Some(api::ListTicketsIncludeArchived::TrueValue);
                async move { client.list_tickets(&id, archived).await }
            })
            .await;
        heard(tickets)
    }

    /// Relit les tickets : ils ont changé ailleurs, quand la fin du projet
    /// archive ceux qui restaient ouverts.
    pub async fn refresh(&self) {
        self.reload().await;
    }

    /// Relit le projet ouvert : le serveur répond de nouveau. Un projet qui
    /// n'avait pas pu être lu l'est en entier.
    pub async fn reread(&self) {
        let Some(project) = self.project() else {
            return;
        };
        if self.state() == LoadState::Ready {
            self.reload().await;
        } else {
            self.open(&project).await;
        }
    }

    /// Relit les tickets après une modification.
    async fn reload(&self) {
        let imp = self.imp();
        let generation = imp.generation.get();
        let Some(project) = imp.project.borrow().clone() else {
            return;
        };
        let tickets = self.fetch_tickets(&project).await;
        if imp.generation.get() != generation {
            return;
        }
        match tickets {
            Some(tickets) => {
                imp.tickets.replace(tickets);
                self.keep();
                self.rebuild();
            }
            // Les tickets affichés restent : c'est le lien qui dit la coupure.
            None => self.link().reading_failed(),
        }
    }

    fn rebuild(&self) {
        let imp = self.imp();
        let arranged = arrange(
            &imp.tickets.borrow(),
            &imp.statuses.borrow(),
            &imp.labels.borrow(),
        );
        let sections = [
            arranged.doing,
            arranged.todo,
            arranged.done,
            arranged.archived,
        ];
        for (list, tickets) in self.lists().iter().zip(sections) {
            fill(list, tickets);
        }
        self.emit_by_name::<()>("changed", &[]);
    }

    /// Envoie une modification, puis relit les tickets. Renvoie `None` si
    /// l'API ne l'a pas acceptée : la page le dit, et lit dans le lien si
    /// l'action peut être refaite ([`Board::link`]).
    async fn change<T, E, F, Fut>(&self, request: F) -> Option<T>
    where
        T: Send + 'static,
        E: std::fmt::Debug + Send + 'static,
        F: Fn(api::HttpClient) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<T, api::ApiOpError<E>>> + Send,
    {
        match heard(self.session().call(request).await) {
            Some(answer) => {
                self.reload().await;
                Some(answer)
            }
            None => None,
        }
    }

    fn raw(&self, id: &str) -> Option<api::Ticket> {
        let tickets = self.imp().tickets.borrow();
        tickets
            .iter()
            .find(|ticket| ticket.id.to_string() == id)
            .cloned()
    }

    /// Le statut où va un ticket qui change de catégorie : la première
    /// colonne de cette catégorie.
    fn status_of(&self, wanted: Category) -> Option<uuid::Uuid> {
        let statuses = self.imp().statuses.borrow();
        statuses
            .iter()
            .filter(|status| category(&status.category) == wanted)
            .min_by_key(|status| status.position)
            .map(|status| status.id)
    }

    fn category_of(&self, ticket: &api::Ticket) -> Category {
        let statuses = self.imp().statuses.borrow();
        statuses
            .iter()
            .find(|status| status.id == ticket.status_id)
            .map(|status| category(&status.category))
            .unwrap_or_default()
    }

    async fn send_move(&self, id: &str, request: api::TicketMove) -> bool {
        let id = id.to_owned();
        let moved = self
            .change(move |client| {
                let (id, request) = (id.clone(), request.clone());
                async move { client.move_ticket(&id, request).await }
            })
            .await;
        moved.is_some()
    }

    /// Change un ticket de catégorie sans le changer de liste : il va à la
    /// fin de sa nouvelle colonne, ou reste sous son parent.
    pub async fn set_category(&self, id: &str, wanted: Category) -> bool {
        let Some(ticket) = self.raw(id) else {
            return false;
        };
        if self.category_of(&ticket) == wanted {
            return true;
        }
        let Some(status_id) = self.status_of(wanted) else {
            return false;
        };
        self.imp().undo.replace(None);
        let request = api::TicketMove {
            status_id: Some(status_id),
            ..Default::default()
        };
        self.send_move(id, request).await
    }

    /// Dépose un ticket dans une section, au premier niveau, devant le ticket
    /// `before` (à la fin sans lui). Un sous-ticket quitte alors son parent,
    /// ce qui peut être défait par [`Self::undo`].
    pub async fn place(&self, id: &str, section: Category, before: Option<&str>) -> bool {
        let Some(ticket) = self.raw(id) else {
            return false;
        };
        let status_id = if self.category_of(&ticket) == section {
            Some(ticket.status_id)
        } else {
            self.status_of(section)
        };
        let Some(status_id) = status_id else {
            return false;
        };
        let request = api::TicketMove {
            status_id: Some(status_id),
            parent_id: ticket.parent_id.map(|_| None),
            position: Some(self.position_before(&ticket, None, status_id, before)),
        };
        let undo = ticket.parent_id.map(|parent| Undo::Move {
            id: id.to_owned(),
            status_id: ticket.status_id,
            position: ticket.position,
            parent: Some(Some(parent)),
        });
        let placed = self.send_move(id, request).await;
        self.imp().undo.replace(undo.filter(|_| placed));
        placed
    }

    /// La place à demander à l'API pour qu'un ticket arrive devant `before`
    /// dans la colonne `status_id` de la liste de `parent` (le premier niveau
    /// sans lui). L'API compte tous les tickets de la colonne, archivés
    /// compris, sans celui qu'on déplace.
    fn position_before(
        &self,
        moved: &api::Ticket,
        parent: Option<uuid::Uuid>,
        status_id: uuid::Uuid,
        before: Option<&str>,
    ) -> i64 {
        let tickets = self.imp().tickets.borrow();
        let mut column: Vec<&api::Ticket> = tickets
            .iter()
            .filter(|ticket| ticket.parent_id == parent && ticket.status_id == status_id)
            .filter(|ticket| ticket.id != moved.id)
            .collect();
        column.sort_by_key(|ticket| ticket.position);
        let end = column.len();
        let Some(before) = before.and_then(|id| tickets.iter().find(|t| t.id.to_string() == id))
        else {
            return end as i64;
        };
        let place = match column.iter().position(|ticket| ticket.id == before.id) {
            Some(place) => place,
            // Le ticket visé est dans une autre colonne de la même liste :
            // tout le début ou toute la fin de celle-ci.
            None => {
                if self.column(before.status_id) > self.column(status_id) {
                    end
                } else {
                    0
                }
            }
        };
        place as i64
    }

    /// Le rang de la colonne d'un statut.
    fn column(&self, status_id: uuid::Uuid) -> i64 {
        let statuses = self.imp().statuses.borrow();
        statuses
            .iter()
            .find(|status| status.id == status_id)
            .map_or(0, |status| status.position)
    }

    /// Vrai si `id` peut devenir un sous-ticket de `parent_id` : ni déjà son
    /// enfant, ni lui-même, ni l'un de ses propres descendants.
    pub fn can_nest(&self, id: &str, parent_id: &str) -> bool {
        let already = self.raw(id).is_some_and(|ticket| {
            ticket
                .parent_id
                .is_some_and(|at| at.to_string() == parent_id)
        });
        !already && self.fits(id, parent_id)
    }

    /// Vrai si `id` a sa place parmi les sous-tickets de `parent_id` : il
    /// n'est ni ce ticket, ni l'un de ses ancêtres.
    fn fits(&self, id: &str, parent_id: &str) -> bool {
        let (Some(ticket), Some(parent)) = (self.raw(id), self.raw(parent_id)) else {
            return false;
        };
        if ticket.id == parent.id {
            return false;
        }
        let tickets = self.imp().tickets.borrow();
        let mut ancestor = parent.parent_id;
        while let Some(current) = ancestor {
            if current == ticket.id {
                return false;
            }
            ancestor = tickets
                .iter()
                .find(|ticket| ticket.id == current)
                .and_then(|ticket| ticket.parent_id);
        }
        true
    }

    /// Où un ticket arriverait parmi les sous-tickets affichés de
    /// `parent_id`, déposé devant `before` (à la fin sans lui) : devant le
    /// sous-ticket rendu, ou à la fin. Les sous-tickets sont rangés par
    /// statut et le ticket garde le sien : il ne quitte pas son groupe.
    /// `None` s'il ne peut pas y entrer.
    pub fn slot_under(
        &self,
        id: &str,
        parent_id: &str,
        before: Option<&str>,
    ) -> Option<Option<String>> {
        if !self.fits(id, parent_id) {
            return None;
        }
        let ticket = self.raw(id)?;
        let tickets = self.imp().tickets.borrow();
        let mut siblings: Vec<&api::Ticket> = tickets
            .iter()
            .filter(|sub| sub.parent_id.is_some_and(|at| at.to_string() == parent_id))
            .filter(|sub| !sub.is_archived && sub.id != ticket.id)
            .collect();
        siblings.sort_by_key(|sub| (self.column(sub.status_id), sub.position));

        let end = siblings.len();
        let group = self.column(ticket.status_id);
        let first = |test: &dyn Fn(i64) -> bool| {
            siblings
                .iter()
                .position(|sub| test(self.column(sub.status_id)))
                .unwrap_or(end)
        };
        let wanted = before
            .and_then(|before| siblings.iter().position(|sub| sub.id.to_string() == before))
            .unwrap_or(end);
        let at = wanted.clamp(
            first(&|column| column >= group),
            first(&|column| column > group),
        );
        Some(siblings.get(at).map(|sub| sub.id.to_string()))
    }

    /// Dépose un ticket parmi les sous-tickets de `parent_id`, devant
    /// `before` (à la fin sans lui), à la place que donne
    /// [`Self::slot_under`]. Il garde son statut. Y entrer peut être défait
    /// par [`Self::undo`] ; changer de place sous le même parent, non.
    pub async fn place_under(&self, id: &str, parent_id: &str, before: Option<&str>) -> bool {
        let Some(before) = self.slot_under(id, parent_id, before) else {
            return false;
        };
        let (Some(ticket), Some(parent)) = (self.raw(id), self.raw(parent_id)) else {
            return false;
        };
        let entering = ticket.parent_id != Some(parent.id);
        let place = self.position_before(
            &ticket,
            Some(parent.id),
            ticket.status_id,
            before.as_deref(),
        );
        let request = api::TicketMove {
            parent_id: entering.then_some(Some(parent.id)),
            position: Some(place),
            ..Default::default()
        };
        let undo = entering.then(|| Undo::Move {
            id: id.to_owned(),
            status_id: ticket.status_id,
            position: ticket.position,
            parent: Some(ticket.parent_id),
        });
        let placed = self.send_move(id, request).await;
        self.imp().undo.replace(undo.filter(|_| placed));
        placed
    }

    /// Fait d'un ticket le dernier sous-ticket d'un autre. Il garde son
    /// statut. L'action peut être défaite par [`Self::undo`].
    pub async fn nest(&self, id: &str, parent_id: &str) -> bool {
        if !self.can_nest(id, parent_id) {
            return false;
        }
        let (Some(ticket), Some(parent)) = (self.raw(id), self.raw(parent_id)) else {
            return false;
        };
        let undo = Undo::Move {
            id: id.to_owned(),
            status_id: ticket.status_id,
            position: ticket.position,
            parent: Some(ticket.parent_id),
        };
        let request = api::TicketMove {
            parent_id: Some(Some(parent.id)),
            ..Default::default()
        };
        let nested = self.send_move(id, request).await;
        self.imp().undo.replace(nested.then_some(undo));
        nested
    }

    /// Supprime un ticket et tous ses sous-tickets. Rien ne le défait.
    pub async fn delete(&self, id: &str) -> bool {
        self.imp().undo.replace(None);
        let id = id.to_owned();
        self.change(move |client| {
            let id = id.clone();
            async move { client.delete_ticket(&id).await }
        })
        .await
        .is_some()
    }

    /// Termine un ticket. L'action peut être défaite par [`Self::undo`].
    pub async fn finish(&self, id: &str) -> bool {
        let (Some(ticket), Some(done)) = (self.raw(id), self.status_of(Category::Done)) else {
            return false;
        };
        let undo = Undo::Move {
            id: id.to_owned(),
            status_id: ticket.status_id,
            position: ticket.position,
            parent: None,
        };
        let request = api::TicketMove {
            status_id: Some(done),
            ..Default::default()
        };
        let finished = self.send_move(id, request).await;
        self.imp().undo.replace(finished.then_some(undo));
        finished
    }

    /// Remet un ticket terminé en cours. L'action peut être défaite par
    /// [`Self::undo`] : l'API date alors sa fin du jour de l'annulation.
    pub async fn reopen(&self, id: &str) -> bool {
        let (Some(ticket), Some(doing)) = (self.raw(id), self.status_of(Category::InProgress))
        else {
            return false;
        };
        let undo = Undo::Move {
            id: id.to_owned(),
            status_id: ticket.status_id,
            position: ticket.position,
            parent: None,
        };
        let request = api::TicketMove {
            status_id: Some(doing),
            ..Default::default()
        };
        let reopened = self.send_move(id, request).await;
        self.imp().undo.replace(reopened.then_some(undo));
        reopened
    }

    /// Les features du projet ouvert, par ordre alphabétique : ce qu'un
    /// ticket peut recevoir.
    pub fn features(&self) -> Vec<Feature> {
        let mut features: Vec<Feature> = self.imp().labels.borrow().iter().map(feature).collect();
        features.sort_by_key(|feature| feature.name.to_lowercase());
        features
    }

    /// Le nombre de tickets qui portent une feature : ceux qui ne sont pas
    /// archivés, puis tous.
    pub fn feature_use(&self, id: &str) -> (usize, usize) {
        let tickets = self.imp().tickets.borrow();
        let carrying = || {
            tickets
                .iter()
                .filter(|ticket| ticket.label_ids.iter().any(|label| label == id))
        };
        (
            carrying().filter(|ticket| !ticket.is_archived).count(),
            carrying().count(),
        )
    }

    /// Relit les features et les tickets après un changement de feature.
    async fn reload_features(&self) {
        let imp = self.imp();
        let generation = imp.generation.get();
        let Some(project) = imp.project.borrow().clone() else {
            return;
        };
        let id = project.clone();
        let labels = self
            .session()
            .read(move |client| {
                let id = id.clone();
                async move { client.list_labels(&id).await }
            })
            .await;
        let tickets = self.fetch_tickets(&project).await;
        if imp.generation.get() != generation {
            return;
        }
        match (heard(labels), tickets) {
            (Some(labels), Some(tickets)) => {
                imp.labels.replace(labels);
                imp.tickets.replace(tickets);
                self.keep();
                self.rebuild();
            }
            _ => self.link().reading_failed(),
        }
    }

    /// Crée une feature dans le projet ouvert, avec la première teinte
    /// libre. L'API demande un `slug` : il est déduit du nom, et deux noms
    /// qui donnent le même sont un doublon.
    pub async fn create_feature(&self, name: &str) -> Result<Feature, SaveError> {
        let Some(project) = self.imp().project.borrow().clone() else {
            return Err(SaveError::Failed);
        };
        let request = api::LabelCreate {
            color: Feature::free_color(&self.features()).to_owned(),
            name: name.trim().to_owned(),
            slug: slug(name),
        };
        let answer = self
            .session()
            .call(move |client| {
                let (project, request) = (project.clone(), request.clone());
                async move { client.create_label(&project, request).await }
            })
            .await;
        match answer {
            Ok(label) => {
                self.reload_features().await;
                Ok(feature(&label))
            }
            Err(error) => Err(refusal(error, SaveError::Taken)),
        }
    }

    /// Change le nom ou la couleur d'une feature. Seul ce qui change est
    /// envoyé ; les tickets suivent.
    pub async fn update_feature(&self, id: &str, name: &str, color: &str) -> Result<(), SaveError> {
        let name = name.trim();
        let known = self.features().into_iter().find(|feature| feature.id == id);
        let Some(known) = known else {
            return Err(SaveError::Failed);
        };
        let renamed = known.name != name;
        let request = api::LabelUpdate {
            name: renamed.then(|| name.to_owned()),
            slug: renamed.then(|| slug(name)),
            color: (!known.color.eq_ignore_ascii_case(color)).then(|| color.to_owned()),
        };
        if request.name.is_none() && request.color.is_none() {
            return Ok(());
        }
        let id = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let (id, request) = (id.clone(), request.clone());
                async move { client.update_label(&id, request).await }
            })
            .await;
        match answer {
            Ok(_) => {
                self.reload_features().await;
                Ok(())
            }
            Err(error) => Err(refusal(error, SaveError::Taken)),
        }
    }

    /// Supprime une feature : ses tickets la perdent, aucun n'est supprimé.
    pub async fn delete_feature(&self, id: &str) -> bool {
        let id = id.to_owned();
        let answer = self
            .session()
            .call(move |client| {
                let id = id.clone();
                async move { client.delete_label(&id).await }
            })
            .await;
        let deleted = heard(answer).is_some();
        if deleted {
            self.reload_features().await;
        }
        deleted
    }

    async fn update(&self, id: &str, request: api::TicketUpdate) -> bool {
        let id = id.to_owned();
        self.change(move |client| {
            let (id, request) = (id.clone(), request.clone());
            async move { client.update_ticket(&id, request).await }
        })
        .await
        .is_some()
    }

    /// Change le titre d'un ticket. Un titre vide n'est pas envoyé.
    pub async fn rename(&self, id: &str, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() {
            return false;
        }
        let request = api::TicketUpdate {
            name: Some(name.to_owned()),
            ..Default::default()
        };
        self.update(id, request).await
    }

    /// Change la description d'un ticket. Vide, elle est retirée.
    pub async fn set_body(&self, id: &str, body: &str) -> bool {
        let body = Some(body.trim()).filter(|body| !body.is_empty());
        let request = api::TicketUpdate {
            body: Some(body.map(str::to_owned)),
            ..Default::default()
        };
        self.update(id, request).await
    }

    pub async fn set_priority(&self, id: &str, priority: Priority) -> bool {
        let request = api::TicketUpdate {
            priority: Some(api_priority(priority)),
            ..Default::default()
        };
        self.update(id, request).await
    }

    /// Change la feature d'un ticket, ou la retire. Seule l'étiquette
    /// affichée est remplacée : les autres étiquettes du ticket restent.
    pub async fn set_feature(&self, id: &str, feature: Option<&str>) -> bool {
        let Some(ticket) = self.raw(id) else {
            return false;
        };
        let shown = {
            let labels = self.imp().labels.borrow();
            ticket
                .label_ids
                .iter()
                .find(|id| labels.iter().any(|label| &label.id.to_string() == *id))
                .cloned()
        };
        let kept = ticket
            .label_ids
            .iter()
            .filter(|id| Some(*id) != shown.as_ref() && Some(id.as_str()) != feature);
        let label_ids = feature
            .map(str::to_owned)
            .into_iter()
            .chain(kept.cloned())
            .collect();
        let request = api::TicketUpdate {
            label_ids: Some(label_ids),
            ..Default::default()
        };
        self.update(id, request).await
    }

    /// Archive un ticket, ou le restaure. L'archivage peut être défait.
    pub async fn set_archived(&self, id: &str, archived: bool) -> bool {
        let request = api::TicketUpdate {
            is_archived: Some(archived),
            ..Default::default()
        };
        let updated = self.update(id, request).await;
        let undo = (updated && archived).then(|| Undo::Unarchive { id: id.to_owned() });
        self.imp().undo.replace(undo);
        updated
    }

    /// Défait la dernière action annulable, s'il y en a une.
    pub async fn undo(&self) -> bool {
        let Some(undo) = self.imp().undo.take() else {
            return false;
        };
        match undo {
            Undo::Move {
                id,
                status_id,
                position,
                parent,
            } => {
                let request = api::TicketMove {
                    status_id: Some(status_id),
                    parent_id: parent,
                    position: Some(position),
                };
                self.send_move(&id, request).await
            }
            Undo::Unarchive { id } => {
                let done = self.set_archived(&id, false).await;
                self.imp().undo.replace(None);
                done
            }
            Undo::Created { id } => self.delete(&id).await,
        }
    }

    /// Coche ou décoche un sous-ticket.
    pub async fn toggle_sub(&self, id: &str) -> bool {
        let Some(sub) = self.raw(id) else {
            return false;
        };
        let wanted = match self.category_of(&sub) {
            Category::Done => Category::Todo,
            _ => Category::Done,
        };
        self.set_category(id, wanted).await
    }

    /// Crée un ticket à la fin d'une section. Renvoie son identifiant.
    pub async fn create(&self, name: &str, section: Category) -> Option<String> {
        self.create_in(name, self.status_of(section), None).await
    }

    /// Crée un ticket que [`Self::undo`] retire : il vient de la palette,
    /// sans être passé par la saisie de l'onglet.
    pub async fn create_undoable(&self, name: &str, section: Category) -> Option<String> {
        let id = self.create(name, section).await?;
        self.imp()
            .undo
            .replace(Some(Undo::Created { id: id.clone() }));
        Some(id)
    }

    /// Ajoute un sous-ticket à un ticket.
    pub async fn create_sub(&self, parent_id: &str, name: &str) -> Option<String> {
        let parent = uuid::Uuid::parse_str(parent_id).ok()?;
        self.create_in(name, self.status_of(Category::Todo), Some(parent))
            .await
    }

    async fn create_in(
        &self,
        name: &str,
        status_id: Option<uuid::Uuid>,
        parent_id: Option<uuid::Uuid>,
    ) -> Option<String> {
        let project = self.imp().project.borrow().clone()?;
        let name = name.trim().to_owned();
        if name.is_empty() {
            return None;
        }
        let created = self
            .change(move |client| {
                let project = project.clone();
                let mut request = api::TicketCreate::new(name.clone());
                request.status_id = status_id;
                request.parent_id = parent_id.map(Some);
                async move { client.create_ticket(&project, request).await }
            })
            .await?;
        Some(created.id.to_string())
    }
}

/// Journalise un appel qui n'a pas abouti et rend sa réponse sinon.
pub(super) fn heard<T, E: std::fmt::Debug>(answer: Result<T, CallError<E>>) -> Option<T> {
    answer
        .inspect_err(|error| glib::g_warning!("overkill", "données : {error:?}"))
        .ok()
}

/// Remplace le contenu d'une liste, sauf s'il n'a pas changé : les lignes
/// affichées ne sont alors pas refaites.
fn fill(list: &gio::ListStore, tickets: Vec<TicketData>) {
    let unchanged = list.n_items() as usize == tickets.len()
        && list
            .iter::<Ticket>()
            .flatten()
            .zip(&tickets)
            .all(|(shown, fresh)| shown.data() == fresh);
    if unchanged {
        return;
    }
    let fresh: Vec<Ticket> = tickets.into_iter().map(Ticket::new).collect();
    list.splice(0, list.n_items(), &fresh);
}

#[cfg(test)]
pub mod tests {
    use serde_json::{Value, json};
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use std::rc::Rc;

    use super::*;
    use crate::services::session::SessionState;
    use crate::services::session::tests::{
        MemoryStore, lone_server, on_main_loop, server, session, stop,
    };

    pub const PROJECT: &str = "78844650-e452-4b06-8d9b-e66828be14aa";
    /// Un projet que le faux serveur ne connaît pas.
    const OTHER: &str = "78844650-e452-4b06-8d9b-e66828be14ab";
    pub const TODO: &str = "00000000-0000-4000-8000-000000000001";
    pub const DOING: &str = "00000000-0000-4000-8000-000000000002";
    pub const DONE: &str = "00000000-0000-4000-8000-000000000003";
    pub const KANBAN: &str = "00000000-0000-4000-8000-0000000000a1";
    pub const SERVER: &str = "00000000-0000-4000-8000-0000000000a2";

    /// L'identifiant du ticket numéro `n` de ces tests.
    pub fn id(n: u32) -> String {
        format!("00000000-0000-4000-8000-0000000001{n:02}")
    }

    pub fn statuses() -> Value {
        json!([
            { "id": TODO, "slug": "todo", "name": "À faire", "category": "todo", "position": 0, "color": "#94a3b8" },
            { "id": DOING, "slug": "in-progress", "name": "En cours", "category": "in_progress", "position": 1, "color": "#3b82f6" },
            { "id": DONE, "slug": "done", "name": "Terminé", "category": "done", "position": 2, "color": "#22c55e" },
        ])
    }

    pub fn labels() -> Value {
        json!([
            { "id": KANBAN, "projectId": PROJECT, "slug": "kanban", "name": "Kanban", "color": "#5A78C8" },
            { "id": SERVER, "projectId": PROJECT, "slug": "serveur", "name": "Serveur", "color": "#E8A04A" },
        ])
    }

    /// Un ticket tel que l'API l'écrit. `more` remplace des champs.
    pub fn ticket(n: u32, name: &str, status: &str, position: u32, more: Value) -> Value {
        let mut ticket = json!({
            "id": id(n),
            "projectId": PROJECT,
            "parentId": null,
            "statusId": status,
            "name": name,
            "body": null,
            "priority": null,
            "position": position,
            "startDate": null,
            "endDate": null,
            "isArchived": false,
            "labelIds": [],
            "createdAt": "2026-12-26T15:06:19.022Z",
            "updatedAt": "2026-12-26T15:06:19.022Z",
        });
        for (key, value) in more.as_object().into_iter().flatten() {
            ticket[key] = value.clone();
        }
        ticket
    }

    /// Deux tickets à faire (le second a deux sous-tickets, dont un coché), un
    /// en cours, deux terminés et un archivé.
    pub fn tickets() -> Value {
        json!([
            ticket(
                1,
                "Pièces jointes",
                TODO,
                0,
                json!({ "labelIds": [KANBAN], "priority": "urgent" })
            ),
            ticket(2, "Version 1.0", TODO, 1, json!({})),
            ticket(
                3,
                "Sauvegardes",
                DONE,
                1,
                json!({ "parentId": id(2), "endDate": "2026-12-20T11:00:00.000Z" })
            ),
            ticket(4, "Installation", TODO, 0, json!({ "parentId": id(2) })),
            ticket(
                5,
                "Palette Ctrl K",
                DOING,
                0,
                json!({ "startDate": "2026-12-17T11:00:00.000Z", "body": "La palette." })
            ),
            ticket(
                6,
                "Schéma de la base",
                DONE,
                0,
                json!({ "endDate": "2026-11-12T11:00:00.000Z" })
            ),
            ticket(
                7,
                "Barre latérale",
                DONE,
                1,
                json!({ "endDate": "2026-12-22T11:00:00.000Z" })
            ),
            ticket(
                8,
                "Statuts par projet",
                TODO,
                2,
                json!({ "isArchived": true })
            ),
        ])
    }

    fn decode<T: serde::de::DeserializeOwned>(value: Value) -> T {
        serde_json::from_value(value).expect("la réponse suit le contrat")
    }

    fn names(tickets: &[TicketData]) -> Vec<&str> {
        tickets.iter().map(|ticket| ticket.name.as_str()).collect()
    }

    fn shown(list: &gio::ListStore) -> Vec<String> {
        list.iter::<Ticket>()
            .flatten()
            .map(|ticket| ticket.data().name.clone())
            .collect()
    }

    /// Ajoute au faux serveur les lectures d'un projet.
    pub async fn mount_project(api: &MockServer) {
        for (route, body) in [
            ("/v1/statuses".to_owned(), statuses()),
            (format!("/v1/projects/{PROJECT}/labels"), labels()),
            (format!("/v1/projects/{PROJECT}/tickets"), tickets()),
        ] {
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(api)
                .await;
        }
    }

    #[test]
    fn a_ticket_is_located_with_its_card_and_its_parent() {
        let arranged = arrange(
            &decode::<Vec<api::Ticket>>(tickets()),
            &decode::<Vec<api::Status>>(statuses()),
            &decode::<Vec<api::Label>>(labels()),
        );
        let places: Vec<Place> = arranged.cards().map(|(place, _)| place).collect();
        assert_eq!(
            places,
            [
                Place::Doing,
                Place::Todo,
                Place::Todo,
                Place::Done,
                Place::Done,
                Place::Archived
            ]
        );

        let card = arranged.locate(&id(5)).expect("le ticket en cours");
        assert_eq!(card.place, Place::Doing);
        assert_eq!(card.card.id, id(5));
        assert!(card.parent.is_none());

        // Un sous-ticket suit la section de sa carte.
        let sub = arranged.locate(&id(3)).expect("le sous-ticket");
        assert_eq!(sub.place, Place::Todo);
        assert_eq!(sub.ticket.name, "Sauvegardes");
        assert_eq!(sub.card.id, id(2));
        assert_eq!(sub.parent.map(|parent| parent.id.clone()), Some(id(2)));

        assert_eq!(
            arranged.locate(&id(8)).map(|found| found.place),
            Some(Place::Archived)
        );
        assert!(arranged.locate(&id(42)).is_none());
    }

    #[test]
    fn a_ticket_created_at_once_is_removed_by_undo() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_project(&api).await;
            Mock::given(method("POST"))
                .and(path(format!("/v1/projects/{PROJECT}/tickets")))
                .and(body_json(json!({ "name": "Sauvegarde", "statusId": TODO })))
                .respond_with(ResponseTemplate::new(201).set_body_json(ticket(
                    9,
                    "Sauvegarde",
                    TODO,
                    2,
                    json!({}),
                )))
                .expect(1)
                .mount(&api)
                .await;
            Mock::given(method("DELETE"))
                .and(path(format!("/v1/tickets/{}", id(9))))
                .respond_with(ResponseTemplate::new(204))
                .expect(1)
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;
            // Créé par la saisie de l'onglet, un ticket ne se défait pas.
            assert!(!board.can_undo());
            let created = board.create_undoable(" Sauvegarde ", Category::Todo).await;
            assert_eq!(created, Some(id(9)));
            assert!(board.can_undo());
            assert!(board.undo().await);
            assert!(!board.can_undo());
        });
    }

    #[test]
    fn tickets_are_arranged_by_section() {
        let arranged = arrange(
            &decode::<Vec<api::Ticket>>(tickets()),
            &decode::<Vec<api::Status>>(statuses()),
            &decode::<Vec<api::Label>>(labels()),
        );

        assert_eq!(names(&arranged.doing), ["Palette Ctrl K"]);
        assert_eq!(names(&arranged.todo), ["Pièces jointes", "Version 1.0"]);
        // Le plus récemment terminé d'abord.
        assert_eq!(
            names(&arranged.done),
            ["Barre latérale", "Schéma de la base"]
        );
        assert_eq!(names(&arranged.archived), ["Statuts par projet"]);

        let first = &arranged.todo[0];
        assert_eq!(first.priority, Priority::Urgent);
        assert_eq!(first.feature.as_ref().unwrap().name, "Kanban");
        assert_eq!(first.feature.as_ref().unwrap().color, "#5A78C8");

        // Les sous-tickets suivent leur position, pas leur statut.
        let version = &arranged.todo[1];
        assert_eq!(names(&version.subs), ["Installation", "Sauvegardes"]);
        assert_eq!(version.subs_done(), 1);

        let doing = &arranged.doing[0];
        assert_eq!(doing.body.as_deref(), Some("La palette."));
        assert!(doing.started.is_some());
    }

    #[test]
    fn opening_a_project_fills_the_lists() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_project(&api).await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            assert_eq!(session.state(), SessionState::SignedIn);

            let board = Board::new(&session);
            assert_eq!(board.state(), LoadState::Idle);
            board.open(PROJECT).await;

            assert_eq!(board.state(), LoadState::Ready);
            assert_eq!(shown(board.doing()), ["Palette Ctrl K"]);
            assert_eq!(shown(board.todo()), ["Pièces jointes", "Version 1.0"]);
            assert_eq!(shown(board.done()).len(), 2);
            assert_eq!(shown(board.archived()), ["Statuts par projet"]);
            assert_eq!(board.find(&id(5)).unwrap().name, "Palette Ctrl K");
        });
    }

    #[test]
    fn finishing_a_ticket_moves_it_to_done_and_can_be_undone() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_project(&api).await;
            let moved = || {
                ResponseTemplate::new(200).set_body_json(ticket(
                    5,
                    "Palette Ctrl K",
                    DONE,
                    2,
                    json!({}),
                ))
            };
            Mock::given(method("POST"))
                .and(path(format!("/v1/tickets/{}/move", id(5))))
                .and(body_json(json!({ "statusId": DONE })))
                .respond_with(moved())
                .expect(1)
                .mount(&api)
                .await;
            // Annuler remet le ticket dans son statut, à sa place.
            Mock::given(method("POST"))
                .and(path(format!("/v1/tickets/{}/move", id(5))))
                .and(body_json(json!({ "statusId": DOING, "position": 0 })))
                .respond_with(moved())
                .expect(1)
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;
            assert!(!board.can_undo());

            assert!(board.finish(&id(5)).await);
            assert!(board.can_undo());

            assert!(board.undo().await);
            assert!(!board.can_undo());
        });
    }

    #[test]
    fn sub_tickets_keep_their_own_sub_tickets() {
        let mut all: Vec<Value> = decode(tickets());
        // « Installation » reçoit un sous-ticket, et un autre qui est archivé.
        all.push(ticket(
            9,
            "Paquet .deb",
            TODO,
            0,
            json!({ "parentId": id(4) }),
        ));
        all.push(ticket(
            10,
            "Paquet Flatpak",
            TODO,
            1,
            json!({ "parentId": id(4), "isArchived": true }),
        ));
        let arranged = arrange(
            &decode::<Vec<api::Ticket>>(Value::Array(all)),
            &decode::<Vec<api::Status>>(statuses()),
            &decode::<Vec<api::Label>>(labels()),
        );

        let version = &arranged.todo[1];
        let installation = version.find(&id(4)).expect("le sous-ticket est rangé");
        assert_eq!(installation.parent.as_deref(), Some(id(2).as_str()));
        assert_eq!(names(&installation.subs), ["Paquet .deb"]);
        assert_eq!(version.descendants(), 3);

        // Un sous-ticket archivé quitte son parent et rejoint les archivés.
        assert!(version.find(&id(10)).is_none());
        assert!(names(&arranged.archived).contains(&"Paquet Flatpak"));
    }

    /// Un faux serveur qui attend ces déplacements : le ticket `n`, puis le
    /// corps exact.
    async fn expect_moves(moves: Vec<(u32, Value)>) -> MockServer {
        let api = server().await;
        mount_project(&api).await;
        for (n, body) in moves {
            Mock::given(method("POST"))
                .and(path(format!("/v1/tickets/{}/move", id(n))))
                .and(body_json(body))
                .respond_with(ResponseTemplate::new(200).set_body_json(ticket(
                    n,
                    "Déplacé",
                    TODO,
                    0,
                    json!({}),
                )))
                .expect(1)
                .mount(&api)
                .await;
        }
        api
    }

    #[test]
    fn a_finished_ticket_is_put_back_in_progress_and_can_be_undone() {
        // « Schéma de la base », terminé, repart en cours, puis l'annulation
        // le remet dans son statut, à sa place.
        let api = runtime::block_on(expect_moves(vec![
            (6, json!({ "statusId": DOING })),
            (6, json!({ "statusId": DONE, "position": 0 })),
        ]));
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;
            assert!(board.reopen(&id(6)).await);
            assert!(board.can_undo());
            assert!(board.undo().await);
            assert!(!board.can_undo());
            // Un ticket inconnu ne part pas vers l'API.
            assert!(!board.reopen(&id(42)).await);
        });
    }

    #[test]
    fn a_ticket_is_placed_in_front_of_another_in_its_column() {
        let api = runtime::block_on(expect_moves(vec![
            // « Palette Ctrl K » devant « Version 1.0 », dans À faire.
            (5, json!({ "statusId": TODO, "position": 1 })),
            // « Pièces jointes » à la fin de sa section : l'API compte aussi
            // le ticket archivé de la colonne.
            (1, json!({ "statusId": TODO, "position": 2 })),
        ]));
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;

            assert!(board.place(&id(5), Category::Todo, Some(&id(2))).await);
            assert!(board.place(&id(1), Category::Todo, None).await);
            assert!(!board.can_undo());
        });
    }

    #[test]
    fn a_ticket_enters_and_leaves_a_parent_and_both_can_be_undone() {
        let api = runtime::block_on(expect_moves(vec![
            // « Pièces jointes » devient un sous-ticket de « Version 1.0 ».
            (1, json!({ "parentId": id(2) })),
            (
                1,
                json!({ "statusId": TODO, "parentId": null, "position": 0 }),
            ),
            // « Installation » quitte « Version 1.0 » pour En cours.
            (
                4,
                json!({ "statusId": DOING, "parentId": null, "position": 0 }),
            ),
            (
                4,
                json!({ "statusId": TODO, "parentId": id(2), "position": 0 }),
            ),
        ]));
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;

            // Ni dans lui-même, ni dans son propre sous-ticket, ni deux fois
            // dans le même parent.
            assert!(!board.can_nest(&id(2), &id(2)));
            assert!(!board.can_nest(&id(2), &id(4)));
            assert!(!board.can_nest(&id(4), &id(2)));
            assert!(!board.nest(&id(2), &id(4)).await);

            assert!(board.nest(&id(1), &id(2)).await);
            assert!(board.undo().await);

            assert!(
                board
                    .place(&id(4), Category::InProgress, Some(&id(5)))
                    .await
            );
            assert!(board.undo().await);
            assert!(!board.can_undo());
        });
    }

    #[test]
    fn a_ticket_takes_a_place_among_the_sub_tickets_of_another() {
        let api = runtime::block_on(expect_moves(vec![
            // « Pièces jointes » devant « Installation », dans « Version 1.0 ».
            (1, json!({ "parentId": id(2), "position": 0 })),
            (
                1,
                json!({ "statusId": TODO, "parentId": null, "position": 0 }),
            ),
            // Visé devant « Sauvegardes », qui est coché : après « Installation ».
            (1, json!({ "parentId": id(2), "position": 1 })),
            // « Installation » change de place sous son propre parent.
            (4, json!({ "position": 0 })),
        ]));
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;

            // Un ticket reste parmi ceux de son statut : devant les cochés
            // s'il ne l'est pas, à la fin s'il l'est.
            let slot = |moved: u32, before: Option<u32>| {
                board.slot_under(&id(moved), &id(2), before.map(id).as_deref())
            };
            assert_eq!(slot(1, Some(4)), Some(Some(id(4))));
            assert_eq!(slot(1, Some(3)), Some(Some(id(3))));
            assert_eq!(slot(1, None), Some(Some(id(3))));
            assert_eq!(slot(3, Some(4)), Some(None));
            // Ni dans lui-même, ni dans l'un de ses sous-tickets.
            assert_eq!(slot(2, None), None);
            assert_eq!(board.slot_under(&id(2), &id(4), None), None);

            assert!(board.place_under(&id(1), &id(2), Some(&id(4))).await);
            assert!(board.undo().await);
            assert!(board.place_under(&id(1), &id(2), Some(&id(3))).await);
            assert!(board.place_under(&id(4), &id(2), None).await);
            assert!(!board.can_undo());
            assert!(!board.place_under(&id(2), &id(4), None).await);
        });
    }

    #[test]
    fn deleting_a_ticket_is_sent_to_the_api() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_project(&api).await;
            Mock::given(method("DELETE"))
                .and(path(format!("/v1/tickets/{}", id(5))))
                .respond_with(ResponseTemplate::new(204))
                .expect(1)
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;
            assert!(board.delete(&id(5)).await);
        });
    }

    /// Attend une modification du ticket `n`, avec exactement ce corps.
    async fn expect_update(api: &MockServer, n: u32, body: Value) {
        Mock::given(method("PATCH"))
            .and(path(format!("/v1/tickets/{}", id(n))))
            .and(body_json(body))
            .respond_with(ResponseTemplate::new(200).set_body_json(ticket(
                n,
                "Modifié",
                TODO,
                0,
                json!({}),
            )))
            .expect(1)
            .mount(api)
            .await;
    }

    #[test]
    fn editing_a_ticket_sends_only_the_changed_field() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_project(&api).await;
            expect_update(&api, 2, json!({ "name": "Version 1.1" })).await;
            expect_update(&api, 2, json!({ "body": "Ce qui reste." })).await;
            expect_update(&api, 5, json!({ "body": null })).await;
            expect_update(&api, 2, json!({ "priority": "high" })).await;
            expect_update(&api, 1, json!({ "priority": null })).await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;

            assert!(board.rename(&id(2), "  Version 1.1 ").await);
            // Un titre vide ne part pas : le faux serveur le refuserait.
            assert!(!board.rename(&id(2), "   ").await);
            assert!(board.set_body(&id(2), "Ce qui reste.\n").await);
            assert!(board.set_body(&id(5), "  ").await);
            assert!(board.set_priority(&id(2), Priority::High).await);
            assert!(board.set_priority(&id(1), Priority::None).await);
        });
    }

    #[test]
    fn changing_the_feature_replaces_the_shown_label() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_project(&api).await;
            expect_update(&api, 1, json!({ "labelIds": [SERVER] })).await;
            expect_update(&api, 2, json!({ "labelIds": [KANBAN] })).await;
            expect_update(&api, 5, json!({ "labelIds": [] })).await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;
            let features: Vec<String> = board
                .features()
                .into_iter()
                .map(|feature| feature.name)
                .collect();
            assert_eq!(features, ["Kanban", "Serveur"]);

            assert!(board.set_feature(&id(1), Some(SERVER)).await);
            assert!(board.set_feature(&id(2), Some(KANBAN)).await);
            assert!(board.set_feature(&id(5), None).await);
        });
    }

    fn label(id: &str, name: &str, color: &str) -> Value {
        json!({ "id": id, "projectId": PROJECT, "slug": slug(name), "name": name, "color": color })
    }

    /// Un faux serveur dont le projet a ces features et ces tickets.
    async fn feature_server(labels: Value, tickets: Value) -> MockServer {
        let api = server().await;
        for (route, body) in [
            ("/v1/statuses".to_owned(), statuses()),
            (format!("/v1/projects/{PROJECT}/labels"), labels),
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

    async fn opened(api: &MockServer) -> Board {
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let board = Board::new(&session);
        board.open(PROJECT).await;
        board
    }

    #[test]
    fn features_are_sorted_and_counted_with_their_tickets() {
        let api = runtime::block_on(feature_server(
            json!([
                label(SERVER, "serveur", "#E8A04A"),
                label(KANBAN, "Kanban", "#5A78C8"),
            ]),
            json!([
                ticket(
                    1,
                    "Pièces jointes",
                    TODO,
                    0,
                    json!({ "labelIds": [KANBAN] })
                ),
                ticket(2, "Version 1.0", DONE, 0, json!({ "labelIds": [KANBAN] })),
                ticket(
                    8,
                    "Statuts par projet",
                    TODO,
                    1,
                    json!({ "labelIds": [KANBAN], "isArchived": true })
                ),
            ]),
        ));
        on_main_loop(|| async {
            let board = opened(&api).await;
            let names: Vec<String> = board
                .features()
                .into_iter()
                .map(|feature| feature.name)
                .collect();
            assert_eq!(names, ["Kanban", "serveur"]);
            // Les tickets non archivés, puis tous.
            assert_eq!(board.feature_use(KANBAN), (2, 3));
            assert_eq!(board.feature_use(SERVER), (0, 0));
        });
    }

    #[test]
    fn a_feature_is_created_with_its_slug_and_the_first_free_colour() {
        let api = runtime::block_on(async {
            let api = feature_server(labels(), tickets()).await;
            // Le bleu est pris par « Kanban » : le violet est la première
            // teinte libre.
            Mock::given(method("POST"))
                .and(path(format!("/v1/projects/{PROJECT}/labels")))
                .and(body_json(json!({
                    "name": "Pièces jointes",
                    "slug": "pieces-jointes",
                    "color": "#8C6FE0",
                })))
                .respond_with(ResponseTemplate::new(201).set_body_json(label(
                    "00000000-0000-4000-8000-0000000000a3",
                    "Pièces jointes",
                    "#8C6FE0",
                )))
                .expect(1)
                .mount(&api)
                .await;
            Mock::given(method("POST"))
                .and(path(format!("/v1/projects/{PROJECT}/labels")))
                .respond_with(ResponseTemplate::new(409).set_body_json(
                    json!({ "error": { "code": "conflict", "message": "Slug déjà pris" } }),
                ))
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let board = opened(&api).await;
            let created = board.create_feature("  Pièces jointes ").await;
            assert_eq!(
                created.map(|feature| feature.name).as_deref(),
                Ok("Pièces jointes")
            );
            // Un autre nom qui donne le même `slug` qu'une feature : un doublon.
            assert_eq!(
                board.create_feature("Kanban !").await,
                Err(SaveError::Taken)
            );
        });
    }

    #[test]
    fn a_feature_change_sends_only_what_changed() {
        let api = runtime::block_on(async {
            let api = feature_server(labels(), tickets()).await;
            for (id, body, status) in [
                (KANBAN, json!({ "name": "Tableau", "slug": "tableau" }), 200),
                (KANBAN, json!({ "color": "#3FA886" }), 200),
                (
                    SERVER,
                    json!({ "name": "Kanban !", "slug": "kanban", "color": "#8A8FA8" }),
                    409,
                ),
            ] {
                let answer = match status {
                    200 => ResponseTemplate::new(200).set_body_json(label(id, "Kanban", "#5A78C8")),
                    refused => ResponseTemplate::new(refused).set_body_json(
                        json!({ "error": { "code": "conflict", "message": "Slug déjà pris" } }),
                    ),
                };
                Mock::given(method("PATCH"))
                    .and(path(format!("/v1/labels/{id}")))
                    .and(body_json(body))
                    .respond_with(answer)
                    .expect(1)
                    .mount(&api)
                    .await;
            }
            Mock::given(method("DELETE"))
                .and(path(format!("/v1/labels/{SERVER}")))
                .respond_with(ResponseTemplate::new(204))
                .expect(1)
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let board = opened(&api).await;
            assert_eq!(
                board.update_feature(KANBAN, " Tableau ", "#5a78c8").await,
                Ok(())
            );
            assert_eq!(
                board.update_feature(KANBAN, "Kanban", "#3FA886").await,
                Ok(())
            );
            // Rien n'a changé : rien ne part.
            assert_eq!(
                board.update_feature(KANBAN, "Kanban", "#5A78C8").await,
                Ok(())
            );
            assert_eq!(
                board.update_feature(SERVER, "Kanban !", "#8A8FA8").await,
                Err(SaveError::Taken)
            );
            assert!(board.delete_feature(SERVER).await);
        });
    }

    #[test]
    fn a_refused_action_is_reported() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_project(&api).await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;

            // Le faux serveur ne connaît pas la route : il répond 404. Le
            // refaire n'y changerait rien.
            assert!(!board.set_archived(&id(1), true).await);
            assert!(!board.link().refused());
            assert!(!board.can_undo());
        });
    }

    #[test]
    fn a_project_already_read_keeps_its_tickets_when_the_server_is_silent() {
        let api = runtime::block_on(async {
            let api = lone_server().await;
            mount_project(&api).await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            let lost = Rc::new(Cell::new(0));
            board.link().connect_lost({
                let lost = lost.clone();
                move || lost.set(lost.get() + 1)
            });
            board.open(PROJECT).await;
            assert_eq!(board.state(), LoadState::Ready);
            let read = board.todo().n_items();
            assert!(read > 0);

            // Le serveur se tait. Rouvert, le projet montre ce qui était lu,
            // et le lien dit la coupure.
            stop(api);
            board.open(PROJECT).await;
            assert_eq!(board.state(), LoadState::Ready);
            assert_eq!(board.todo().n_items(), read);
            assert_eq!(lost.get(), 1);

            // Une seule fois par coupure, quelle que soit la relecture.
            board.reread().await;
            board.open(PROJECT).await;
            assert_eq!(board.todo().n_items(), read);
            assert_eq!(lost.get(), 1);

            // Un projet jamais lu, lui, n'a rien à montrer.
            board.open(OTHER).await;
            assert_eq!(board.state(), LoadState::Failed);
            assert_eq!(board.todo().n_items(), 0);

            // Les tickets lus reviennent avec leur projet.
            board.open(PROJECT).await;
            assert_eq!(board.state(), LoadState::Ready);
            assert_eq!(board.todo().n_items(), read);

            // La session fermée, plus rien n'est retenu.
            board.forget();
            board.open(PROJECT).await;
            assert_eq!(board.state(), LoadState::Failed);
        });
    }

    #[test]
    fn an_unreachable_api_leaves_the_board_failed() {
        let api = runtime::block_on(server());
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            board.open(PROJECT).await;
            assert_eq!(board.state(), LoadState::Failed);
        });
    }
}
