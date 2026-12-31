//! La modale « Nouveau projet » : un nom, et de quoi commencer la fiche
//! (dépôt GitHub, technologies, date de début). Le reste se complète ensuite
//! dans l'onglet Infos.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::projects::Projects;

glib::wrapper! {
    pub struct NewProjectDialog(ObjectSubclass<imp::NewProjectDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl NewProjectDialog {
    pub fn new(projects: &Projects) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().setup(projects);
        dialog
    }

    /// Appelle `created` avec l'identifiant du projet, une fois créé et la
    /// modale fermée.
    pub fn connect_created(&self, created: impl Fn(&str) + 'static) {
        self.imp().created.replace(Some(Box::new(created)));
    }
}
