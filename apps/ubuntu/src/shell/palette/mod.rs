//! La palette Ctrl K (`docs/recherche.md`) : une fenêtre en verre par-dessus
//! la page en cours, pour retrouver un ticket ou un projet et lancer une
//! action. La liste à gauche, l'aperçu du résultat choisi à droite.
//!
//! [`search`] dit ce qui se trouve et dans quel ordre, [`recent`] garde les
//! dernières ouvertures. La palette ne fait rien elle-même : elle dit à la
//! fenêtre ce qui a été choisi ([`Command`]).

mod imp;
pub mod recent;
pub mod search;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::projects::Projects;
pub use recent::Recents;
pub use search::Recent;

/// Ce que le choix d'un résultat demande à la fenêtre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    OpenTicket {
        project: String,
        ticket: String,
    },
    OpenProject(String),
    /// Ouvre la saisie d'un ticket dans le projet affiché.
    NewTicket,
    NewProject,
    /// Crée un ticket « À faire » de ce titre.
    CreateTicket {
        project: String,
        title: String,
    },
    GoHome,
    GoProjects,
    SwitchTheme {
        dark: bool,
    },
}

glib::wrapper! {
    pub struct Palette(ObjectSubclass<imp::Palette>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Palette {
    /// Branche la palette sur les projets et sur les dernières ouvertures.
    pub fn setup(&self, projects: &Projects, recents: &Recents) {
        self.imp().setup(projects, recents);
    }

    /// `run` reçoit ce que le résultat choisi demande, une fois la palette
    /// fermée.
    pub fn connect_run(&self, run: impl Fn(Command) + 'static) {
        self.imp().connect_run(Box::new(run));
    }

    /// Ouvre la palette, le focus dans son champ. `project` est le projet en
    /// cours affiché, où un ticket peut se créer ; `text` la saisie de départ.
    pub fn open(&self, project: Option<&str>, text: &str) {
        self.imp().open(project, text);
    }

    pub fn close(&self) {
        self.imp().close();
    }

    pub fn is_open(&self) -> bool {
        gtk::prelude::WidgetExt::get_visible(self)
    }
}
