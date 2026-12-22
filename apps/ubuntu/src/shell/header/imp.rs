use std::cell::RefCell;

use adw::subclass::prelude::*;
use gtk::glib;
use gtk::prelude::*;

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::Header)]
#[template(resource = "/dev/overkill/Dashboard/ui/header.ui")]
pub struct Header {
    /// Titre de la page affichée, dernier maillon du fil d'Ariane.
    #[property(get, set)]
    page_title: RefCell<String>,
}

#[glib::object_subclass]
impl ObjectSubclass for Header {
    const NAME: &'static str = "OverkillHeader";
    type Type = super::Header;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("app-header");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for Header {}
impl WidgetImpl for Header {}
impl BinImpl for Header {}
