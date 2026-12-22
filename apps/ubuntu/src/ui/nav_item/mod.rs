//! Entrée de la barre latérale : une icône ou une planète, un libellé, et en
//! fin de ligne un compteur, une pastille de nouveauté ou un badge.

mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct NavItem(ObjectSubclass<imp::NavItem>)
        @extends gtk::Button, gtk::Widget,
        @implements gtk::Accessible, gtk::Actionable, gtk::Buildable, gtk::ConstraintTarget;
}
