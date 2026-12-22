use gtk::glib;
use gtk::subclass::prelude::*;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/settings_page.ui")]
pub struct SettingsPage;

#[glib::object_subclass]
impl ObjectSubclass for SettingsPage {
    const NAME: &'static str = "OverkillSettingsPage";
    type Type = super::SettingsPage;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("settings-page");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for SettingsPage {}
impl WidgetImpl for SettingsPage {}
impl BoxImpl for SettingsPage {}
