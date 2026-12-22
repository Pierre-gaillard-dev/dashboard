use gtk::glib;
use gtk::subclass::prelude::*;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/tickets_page.ui")]
pub struct TicketsPage;

#[glib::object_subclass]
impl ObjectSubclass for TicketsPage {
    const NAME: &'static str = "OverkillTicketsPage";
    type Type = super::TicketsPage;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("tickets-page");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TicketsPage {}
impl WidgetImpl for TicketsPage {}
impl BoxImpl for TicketsPage {}
