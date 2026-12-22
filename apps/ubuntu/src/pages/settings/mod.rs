//! Page Paramètres : les préférences de l'app sur cet appareil. Chaque
//! contrôle est relié à une action, elle-même reliée à une clé de préférence.

mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct SettingsPage(ObjectSubclass<imp::SettingsPage>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Default for SettingsPage {
    fn default() -> Self {
        glib::Object::new()
    }
}
