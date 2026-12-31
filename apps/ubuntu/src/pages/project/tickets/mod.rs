//! L'onglet Tickets d'un projet : la liste des tickets ouverts et le détail
//! du ticket sélectionné ([projets-et-tickets.md](../../../../docs/projets-et-tickets.md)).

mod contours;
mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::board::Board;

glib::wrapper! {
    pub struct TicketsTab(ObjectSubclass<imp::TicketsTab>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TicketsTab {
    /// Branche l'onglet sur les tickets du projet ouvert.
    pub fn setup(&self, board: &Board) {
        self.imp().setup(board);
    }

    /// Ouvre la saisie d'un nouveau ticket « À faire ».
    pub fn start_adding(&self) {
        self.imp().start_adding(crate::models::Category::Todo);
    }

    /// Montrera ce ticket dès que les tickets du projet sont lus.
    pub fn want(&self, id: &str) {
        self.imp().want(id);
    }

    /// Oublie la sélection : un autre projet s'ouvre.
    pub fn reset(&self) {
        self.imp().reset();
    }
}
