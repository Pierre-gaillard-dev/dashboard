//! La page d'un projet : ses onglets Infos, Tickets et Diagrammes
//! ([décision 0006](../../../docs/decisions/0006-navigation-par-projet.md)).

mod bloc;
mod delete;
mod finish;
mod history;
mod imp;
mod infos;
mod ticket_row;
mod tickets;
mod timeline;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::models::Project;
use crate::services::board::Board;
use crate::services::projects::Projects;

glib::wrapper! {
    pub struct ProjectPage(ObjectSubclass<imp::ProjectPage>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl ProjectPage {
    pub fn new(projects: &Projects, board: &Board) -> Self {
        let page: Self = glib::Object::new();
        page.imp().setup(projects, board);
        page
    }

    /// Affiche un projet, sur son onglet Tickets.
    pub fn open(&self, project: &Project) {
        self.imp().open(project);
    }

    /// Montrera ce ticket du projet qui vient de s'ouvrir, dès que ses
    /// tickets sont lus : il a été choisi sur la carte du projet.
    pub fn want_ticket(&self, ticket: &str) {
        self.imp().want_ticket(ticket);
    }

    /// Ouvre la saisie d'un nouveau ticket.
    pub fn start_new_ticket(&self) {
        self.imp().start_new_ticket();
    }

    /// Relit le projet affiché : le serveur répond de nouveau.
    pub fn reread(&self) {
        self.imp().reread();
    }

    /// Oublie ce qui a été lu des projets : la session est fermée.
    pub fn forget(&self) {
        self.imp().forget();
    }
}
