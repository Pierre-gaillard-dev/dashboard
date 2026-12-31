//! L'onglet Infos d'un projet : sa page de portfolio, ses liens, ses
//! technologies, ses features et sa période. La fiche se modifie sur place,
//! section par section.

mod blocs;
mod contours;
mod features;
mod imp;
mod links;
mod period;
mod stacks;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::models::Project;
use crate::services::board::Board;
use crate::services::projects::Projects;

glib::wrapper! {
    pub struct InfosTab(ObjectSubclass<imp::InfosTab>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl InfosTab {
    pub fn setup(&self, projects: &Projects, board: &Board) {
        self.imp().setup(projects, board);
    }

    /// Ouvre le panneau des features : « Gérer les features » d'un ticket
    /// y mène.
    pub fn manage_features(&self) {
        self.imp().manage_features();
    }

    /// Change de projet. Sa fiche n'est lue qu'à l'affichage de l'onglet.
    pub fn show(&self, project: &Project) {
        self.imp().show(project);
    }

    /// Lit la fiche du projet, si ce n'est pas déjà fait.
    pub fn load(&self) {
        self.imp().load();
    }

    /// Oublie les fiches lues : la session est fermée.
    pub fn forget(&self) {
        self.imp().forget();
    }
}
