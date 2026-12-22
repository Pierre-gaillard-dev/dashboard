use std::cell::RefCell;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Project)]
    pub struct Project {
        /// Identifiant stable, repris dans la route `project/<id>`.
        #[property(get, construct_only)]
        id: RefCell<String>,
        #[property(get, set)]
        name: RefCell<String>,
        /// Couleur de la planète du projet : `blue`, `copper` ou `teal`.
        #[property(get, set)]
        color: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Project {
        const NAME: &'static str = "OverkillProject";
        type Type = super::Project;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Project {}
}

glib::wrapper! {
    pub struct Project(ObjectSubclass<imp::Project>);
}

impl Project {
    pub fn new(id: &str, name: &str, color: &str) -> Self {
        glib::Object::builder()
            .property("id", id)
            .property("name", name)
            .property("color", color)
            .build()
    }
}
