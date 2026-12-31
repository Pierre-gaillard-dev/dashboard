//! Barre latérale : logo, navigation et bloc compte, qui ouvre le menu du
//! compte (`docs/parametres.md`).
//!
//! Elle se replie en un rail d'icônes (`collapsed`) et surligne l'entrée de la
//! route affichée (`route`). Un projet ouvert surligne « Projets ».

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::devices::Devices;
use crate::services::link::Link;

glib::wrapper! {
    pub struct Sidebar(ObjectSubclass<imp::Sidebar>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Sidebar {
    /// Relie le menu du compte au lien avec le serveur et aux appareils
    /// connectés. Appelé une fois, par la fenêtre.
    pub fn bind_account(&self, link: &Link, devices: &Devices) {
        self.imp().bind_account(link, devices);
    }
}
