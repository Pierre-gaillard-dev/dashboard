use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::ui::nav_item::NavItem;

const LOGO_CLAIR: &str = "/dev/overkill/Dashboard/icons/overkill-mark.svg";
const LOGO_NUIT: &str = "/dev/overkill/Dashboard/icons/overkill-mark-nuit.svg";

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/sidebar.ui")]
pub struct Sidebar {
    #[template_child]
    logo: TemplateChild<gtk::Image>,
}

#[glib::object_subclass]
impl ObjectSubclass for Sidebar {
    const NAME: &'static str = "OverkillSidebar";
    type Type = super::Sidebar;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        NavItem::ensure_type();
        klass.bind_template();
        klass.set_css_name("app-sidebar");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for Sidebar {
    fn constructed(&self) {
        self.parent_constructed();

        // L'anneau du logo change de couleur avec le thème.
        let style = adw::StyleManager::default();
        self.sync_logo(&style);
        style.connect_dark_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |style| imp.sync_logo(style)
        ));
    }
}

impl WidgetImpl for Sidebar {}
impl BoxImpl for Sidebar {}

impl Sidebar {
    fn sync_logo(&self, style: &adw::StyleManager) {
        let logo = if style.is_dark() {
            LOGO_NUIT
        } else {
            LOGO_CLAIR
        };
        self.logo.set_resource(Some(logo));
    }
}
