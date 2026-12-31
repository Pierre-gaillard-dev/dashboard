//! L'accueil : ce qui est en cours, tous projets confondus. Trois chiffres,
//! le système des projets, la courbe des tickets terminés et les tickets en
//! cours ([accueil.md](../../../docs/accueil.md)).

mod contours;
mod curve;
mod imp;
mod plan;
mod system;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::projects::Projects;

glib::wrapper! {
    pub struct HomePage(ObjectSubclass<imp::HomePage>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl HomePage {
    pub fn new(projects: &Projects) -> Self {
        let page: Self = glib::Object::new();
        page.imp().setup(projects);
        page
    }
}
