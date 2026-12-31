//! La fenêtre Paramètres (`docs/parametres.md`) : une fenêtre en verre
//! par-dessus la page en cours, avec quatre rubriques. Un réglage s'applique
//! tout de suite : chaque contrôle est relié à une action, elle-même reliée
//! à une clé de préférence.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::devices::Devices;
use crate::services::session::Session;

/// Les rubriques, dans l'ordre. La première est celle d'une ouverture sans
/// précision.
pub const SECTIONS: [&str; 4] = ["appearance", "devices", "shortcuts", "account"];

glib::wrapper! {
    pub struct SettingsDialog(ObjectSubclass<imp::SettingsDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl SettingsDialog {
    /// La fenêtre du compte de `session`, ouverte sur `section`.
    pub fn new(session: &Session, devices: &Devices, account_name: &str, section: &str) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().setup(session, devices, account_name);
        dialog.set_section(section);
        dialog
    }
}
