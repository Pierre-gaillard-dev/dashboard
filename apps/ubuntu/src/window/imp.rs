use adw::subclass::prelude::*;
use gtk::glib;
use gtk::prelude::*;

use crate::pages::tickets::TicketsPage;
use crate::shell::header::Header;
use crate::shell::sidebar::Sidebar;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/window.ui")]
pub struct Window;

#[glib::object_subclass]
impl ObjectSubclass for Window {
    const NAME: &'static str = "OverkillWindow";
    type Type = super::Window;
    type ParentType = adw::ApplicationWindow;

    fn class_init(klass: &mut Self::Class) {
        // Les widgets cités par le gabarit doivent être enregistrés avant lui.
        Sidebar::ensure_type();
        Header::ensure_type();
        TicketsPage::ensure_type();
        klass.bind_template();
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for Window {}
impl WidgetImpl for Window {}
impl WindowImpl for Window {}
impl ApplicationWindowImpl for Window {}
impl AdwApplicationWindowImpl for Window {}
