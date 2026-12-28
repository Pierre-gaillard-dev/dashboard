use std::cell::OnceCell;

use chrono::NaiveDate;
use gtk::glib;
use gtk::subclass::prelude::*;

/// Où en est un ticket : la catégorie de son statut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Category {
    #[default]
    Todo,
    InProgress,
    Done,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::Todo => "À faire",
            Self::InProgress => "En cours",
            Self::Done => "Terminé",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Priority {
    #[default]
    None,
    Low,
    Medium,
    High,
    Urgent,
}

impl Priority {
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::Urgent,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Aucune",
            Self::Low => "Basse",
            Self::Medium => "Moyenne",
            Self::High => "Haute",
            Self::Urgent => "Urgente",
        }
    }
}

/// La feature d'un ticket : un label de son projet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feature {
    pub id: String,
    pub name: String,
    /// `#RRGGBB`.
    pub color: String,
}

/// Ce que l'interface sait d'un ticket. Un sous-ticket a la même forme : il
/// s'ouvre comme un ticket et peut avoir ses propres sous-tickets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TicketData {
    pub id: String,
    /// Le ticket dont celui-ci est un sous-ticket.
    pub parent: Option<String>,
    pub name: String,
    pub body: Option<String>,
    pub priority: Priority,
    pub category: Category,
    pub archived: bool,
    pub feature: Option<Feature>,
    pub started: Option<NaiveDate>,
    pub ended: Option<NaiveDate>,
    /// Le jour de la dernière modification : la date d'un ticket archivé.
    pub changed: NaiveDate,
    pub subs: Vec<TicketData>,
}

impl TicketData {
    pub fn is_done(&self) -> bool {
        self.category == Category::Done
    }

    pub fn subs_done(&self) -> usize {
        self.subs.iter().filter(|sub| sub.is_done()).count()
    }

    /// Ce ticket ou l'un de ses descendants.
    pub fn find(&self, id: &str) -> Option<&TicketData> {
        if self.id == id {
            return Some(self);
        }
        self.subs.iter().find_map(|sub| sub.find(id))
    }

    /// Le nombre de ses descendants, à tous les niveaux.
    pub fn descendants(&self) -> usize {
        self.subs.iter().map(|sub| 1 + sub.descendants()).sum()
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Ticket {
        pub data: OnceCell<TicketData>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Ticket {
        const NAME: &'static str = "OverkillTicket";
        type Type = super::Ticket;
    }

    impl ObjectImpl for Ticket {}
}

glib::wrapper! {
    /// Un ticket tel qu'il était au dernier chargement. Il ne change pas : une
    /// modification le remplace dans sa liste.
    pub struct Ticket(ObjectSubclass<imp::Ticket>);
}

impl Ticket {
    pub fn new(data: TicketData) -> Self {
        let ticket: Self = glib::Object::new();
        ticket
            .imp()
            .data
            .set(data)
            .expect("un ticket neuf n'a pas encore de données");
        ticket
    }

    pub fn data(&self) -> &TicketData {
        self.imp()
            .data
            .get()
            .expect("un ticket est créé avec ses données")
    }

    pub fn id(&self) -> &str {
        &self.data().id
    }
}
