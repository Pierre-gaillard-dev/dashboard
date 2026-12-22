//! En-tête : fil d'Ariane, recherche, notifications, action primaire et
//! contrôles de fenêtre. On déplace la fenêtre en le faisant glisser.

mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct Header(ObjectSubclass<imp::Header>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}
