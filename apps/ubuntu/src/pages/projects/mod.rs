//! La page des projets : une carte par projet en cours, la frise de tous les
//! projets, et la fenêtre des projets terminés.

mod contours;
mod finished;
mod imp;
mod new;
mod plan;
mod timeline;
mod track;

use gtk::glib;
use gtk::subclass::prelude::*;

pub use new::NewProjectDialog;

use crate::services::projects::Projects;

glib::wrapper! {
    pub struct ProjectsPage(ObjectSubclass<imp::ProjectsPage>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl ProjectsPage {
    pub fn new(projects: &Projects) -> Self {
        let page: Self = glib::Object::new();
        page.imp().setup(projects);
        page
    }
}
