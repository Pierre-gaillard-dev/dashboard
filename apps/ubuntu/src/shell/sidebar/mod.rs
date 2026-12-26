//! Barre latérale : logo, navigation et bloc compte.
//!
//! Elle se replie en un rail d'icônes (`collapsed`) et surligne l'entrée de la
//! route affichée (`route`). Un projet ouvert surligne « Projets ».

mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct Sidebar(ObjectSubclass<imp::Sidebar>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}
