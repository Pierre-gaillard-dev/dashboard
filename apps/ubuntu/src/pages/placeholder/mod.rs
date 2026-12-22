//! Page d'attente d'un écran qui n'est pas encore construit : elle tient sa
//! place dans la navigation, avec son en-tête définitif.

mod imp;

use gtk::glib;

glib::wrapper! {
    pub struct PlaceholderPage(ObjectSubclass<imp::PlaceholderPage>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl PlaceholderPage {
    pub fn new(eyebrow: &str, title: &str, description: &str) -> Self {
        glib::Object::builder()
            .property("eyebrow", eyebrow)
            .property("title", title)
            .property("description", description)
            .build()
    }
}
