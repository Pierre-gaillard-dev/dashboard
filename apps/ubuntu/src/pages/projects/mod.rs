//! La liste des projets : une carte par projet, qui l'ouvre.

mod finished;
mod imp;
mod plan;

use gtk::glib;
use gtk::subclass::prelude::*;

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
