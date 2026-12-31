//! La fenêtre « Terminer le projet ? » : elle s'ouvre quand une date de
//! fin est choisie alors que des tickets sont encore ouverts, et demande
//! quoi en faire.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

glib::wrapper! {
    pub struct FinishProjectDialog(ObjectSubclass<imp::FinishProjectDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl FinishProjectDialog {
    /// La fenêtre pour le projet `name`, de couleur `color`, qui garde
    /// `todo` tickets à faire et `doing` en cours.
    pub fn new(name: &str, color: &str, todo: usize, doing: usize) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().setup(name, color, todo, doing);
        dialog
    }

    /// Appelle `confirmed` une fois « Terminer le projet » choisi, la fenêtre
    /// fermée. `true` : les tickets ouverts sont à archiver.
    pub fn connect_confirmed(&self, confirmed: impl Fn(bool) + 'static) {
        self.imp().confirmed.replace(Some(Box::new(confirmed)));
    }
}

#[cfg(test)]
impl FinishProjectDialog {
    /// Choisit d'archiver les tickets, ou de les laisser ouverts.
    pub fn choose(&self, archive: bool) {
        use gtk::prelude::CheckButtonExt;
        let imp = self.imp();
        if archive {
            imp.archive.set_active(true);
        } else {
            imp.keep.set_active(true);
        }
    }

    pub fn confirm(&self) {
        self.imp().confirm();
    }

    pub fn text(&self) -> String {
        self.imp().text.label().to_string()
    }
}
