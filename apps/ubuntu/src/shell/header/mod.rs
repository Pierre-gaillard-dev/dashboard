//! En-tête : fil d'Ariane, recherche, notifications, action primaire et
//! contrôles de fenêtre. On déplace la fenêtre en le faisant glisser.

mod imp;

use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use crate::models::Project;

glib::wrapper! {
    pub struct Header(ObjectSubclass<imp::Header>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Header {
    /// Les projets proposés par le menu « Changer de projet ».
    pub fn bind_projects(&self, projects: &gio::ListStore) {
        self.imp().bind_projects(projects);
    }

    /// Montre « Projets / nom du projet », ou le titre de la page sans projet.
    pub fn show_project(&self, project: Option<&Project>) {
        self.imp().show_project(project);
    }
}
