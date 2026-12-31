//! La fenêtre « Terminés et archivés » d'un projet : les tickets sortis de la
//! liste, par mois, qu'on peut remettre en cours, archiver ou restaurer.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::board::Board;

glib::wrapper! {
    pub struct HistoryDialog(ObjectSubclass<imp::HistoryDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl HistoryDialog {
    pub fn new(board: &Board) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().setup(board);
        dialog
    }

    /// Ouvre la fenêtre sur un ticket : l'onglet `done` ou `archived`, la
    /// recherche sur son titre.
    pub fn on(board: &Board, tab: &str, title: &str) -> Self {
        let dialog = Self::new(board);
        dialog.set_tab(tab);
        dialog.imp().look_for(title);
        dialog
    }
}
