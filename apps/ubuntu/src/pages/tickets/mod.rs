//! Page Tickets. Pour l'instant un contenu statique, qui sert à juger le
//! rendu du verre ; la vraie page lira les tickets de l'API.

mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct TicketsPage(ObjectSubclass<imp::TicketsPage>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}
