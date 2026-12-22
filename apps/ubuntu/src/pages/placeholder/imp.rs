use std::cell::RefCell;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::PlaceholderPage)]
#[template(resource = "/dev/overkill/Dashboard/ui/placeholder_page.ui")]
pub struct PlaceholderPage {
    /// Surtitre au-dessus du titre.
    #[property(get, set)]
    eyebrow: RefCell<String>,
    #[property(get, set)]
    title: RefCell<String>,
    #[property(get, set)]
    description: RefCell<String>,
}

#[glib::object_subclass]
impl ObjectSubclass for PlaceholderPage {
    const NAME: &'static str = "OverkillPlaceholderPage";
    type Type = super::PlaceholderPage;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("placeholder-page");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for PlaceholderPage {}
impl WidgetImpl for PlaceholderPage {}
impl BoxImpl for PlaceholderPage {}
