//! L'onglet Infos d'un projet : sa page de portfolio, ses liens, ses
//! technologies et sa période. La fiche se modifie sur place, section par
//! section.

mod blocs;
mod imp;
mod links;
mod period;
mod stacks;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::models::Project;
use crate::services::projects::Projects;

glib::wrapper! {
    pub struct InfosTab(ObjectSubclass<imp::InfosTab>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl InfosTab {
    pub fn setup(&self, projects: &Projects) {
        self.imp().setup(projects);
    }

    /// Change de projet. Sa fiche n'est lue qu'à l'affichage de l'onglet.
    pub fn show(&self, project: &Project) {
        self.imp().show(project);
    }

    /// Lit la fiche du projet, si ce n'est pas déjà fait.
    pub fn load(&self) {
        self.imp().load();
    }
}
