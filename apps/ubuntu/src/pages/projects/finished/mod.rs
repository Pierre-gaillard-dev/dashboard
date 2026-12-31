//! La fenêtre « Projets terminés » : une ligne par projet dont la date de
//! fin est passée, rangées par année, qui rouvre le projet.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::projects::Projects;

glib::wrapper! {
    pub struct FinishedDialog(ObjectSubclass<imp::FinishedDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl FinishedDialog {
    pub fn new(projects: &Projects) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().setup(projects);
        dialog
    }
}
