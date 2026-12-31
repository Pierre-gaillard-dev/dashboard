//! La fenêtre « Supprimer le projet ? » : ce qui part avec lui, puis son nom
//! à taper pour confirmer. Le projet reste récupérable 30 jours.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::models::ProjectContents;

glib::wrapper! {
    pub struct DeleteProjectDialog(ObjectSubclass<imp::DeleteProjectDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl DeleteProjectDialog {
    /// La fenêtre pour le projet `name`, de couleur `color`, qui emporte
    /// `contents`.
    pub fn new(name: &str, color: &str, contents: ProjectContents) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().setup(name, color, contents);
        dialog
    }

    /// Appelle `confirmed` une fois le nom tapé et « Supprimer » choisi, la
    /// fenêtre fermée.
    pub fn connect_confirmed(&self, confirmed: impl Fn() + 'static) {
        self.imp().confirmed.replace(Some(Box::new(confirmed)));
    }
}
