use adw::subclass::prelude::*;
use gtk::glib;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/header.ui")]
pub struct Header;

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

impl ObjectImpl for Header {}
impl WidgetImpl for Header {}
impl BinImpl for Header {}
