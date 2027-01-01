//! La page d'un projet : ses onglets Infos, Tickets et Diagrammes
//! ([décision 0006](../../../docs/decisions/0006-navigation-par-projet.md)).

mod attachments;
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

    /// Montre un ticket terminé du projet qui vient de s'ouvrir : sur la
    /// frise à la période de `ended`, ou sans date de fin dans « Terminés et
    /// archivés », sur son titre. `unfolded` : la carte à déplier sur ses
    /// sous-tickets. `opened` : le ticket que le panneau de la frise ouvre.
    pub fn show_finished(
        &self,
        title: &str,
        ended: Option<chrono::NaiveDate>,
        unfolded: Option<&str>,
        opened: &str,
    ) {
        self.imp().show_finished(title, ended, unfolded, opened);
    }

    /// Ouvre « Terminés et archivés » sur un ticket archivé, par son titre.
    pub fn show_archived(&self, title: &str) {
        self.imp().show_in_history("archived", title);
    }

    /// Crée un ticket « À faire » de ce titre dans le projet affiché.
    pub fn create_ticket(&self, title: &str) {
        self.imp().create_ticket(title);
    }

    /// `run` reçoit le projet et l'identifiant de chaque ticket ouvert dans
    /// le détail.
    pub fn connect_ticket_opened(&self, run: impl Fn(&str, &str) + 'static) {
        self.imp().connect_ticket_opened(Box::new(run));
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
