//! Barre latérale : logo, navigation, projets, outils et bloc compte.
//!
//! Elle se replie en un rail d'icônes (`collapsed`), surligne l'entrée de la
//! route affichée (`route`) et construit la liste des projets depuis un modèle.

mod imp;

use gtk::subclass::prelude::*;
use gtk::{gio, glib};

glib::wrapper! {
    pub struct Sidebar(ObjectSubclass<imp::Sidebar>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Sidebar {
    /// Affiche les projets du modèle, et suit ses changements.
    pub fn bind_projects(&self, projects: &gio::ListStore) {
        self.imp().bind_projects(projects);
    }
}
