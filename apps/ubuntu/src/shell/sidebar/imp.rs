use std::cell::{Cell, RefCell};

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::navigation::Route;
use crate::ui::nav_item::NavItem;

const LOGO_CLAIR: &str = "/dev/overkill/Dashboard/icons/overkill-mark.svg";
const LOGO_NUIT: &str = "/dev/overkill/Dashboard/icons/overkill-mark-nuit.svg";

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::Sidebar)]
#[template(resource = "/dev/overkill/Dashboard/ui/sidebar.ui")]
pub struct Sidebar {
    /// Réduite à un rail d'icônes.
    #[property(get, set)]
    collapsed: Cell<bool>,
    /// Chemin de la route affichée : l'entrée correspondante est surlignée.
    #[property(get, set)]
    route: RefCell<String>,
    #[property(get, set)]
    account_name: RefCell<String>,

    #[template_child]
    logo: TemplateChild<gtk::Image>,
    #[template_child]
    brand: TemplateChild<gtk::Box>,
    #[template_child]
    account: TemplateChild<gtk::Box>,
    #[template_child]
    avatar: TemplateChild<gtk::Label>,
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

#[glib::derived_properties]
impl ObjectImpl for Sidebar {
    fn constructed(&self) {
        self.parent_constructed();
        let obj = self.obj();

        // L'anneau du logo change de couleur avec le thème.
        let style = adw::StyleManager::default();
        self.sync_logo(&style);
        style.connect_dark_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |style| imp.sync_logo(style)
        ));

        for property in ["collapsed", "route", "account-name"] {
            obj.connect_notify_local(Some(property), |obj, _| obj.imp().sync());
        }
        self.sync();
    }
}

impl WidgetImpl for Sidebar {}
impl BoxImpl for Sidebar {}

impl Sidebar {
    /// Aligne le gabarit sur les propriétés.
    fn sync(&self) {
        let obj = self.obj();
        let collapsed = self.collapsed.get();

        set_class(&*obj, "collapsed", collapsed);

        let centered = if collapsed {
            gtk::Align::Center
        } else {
            gtk::Align::Fill
        };
        self.brand.set_halign(centered);
        self.account.set_halign(centered);

        let initial: String = self
            .account_name
            .borrow()
            .chars()
            .take(1)
            .flat_map(char::to_uppercase)
            .collect();
        self.avatar.set_label(&initial);

        let entry = Route::parse(&self.route.borrow()).map(|route| route.entry().path());
        for item in nav_items(obj.upcast_ref()) {
            let target = item.action_target_value();
            item.set_active(target.as_ref().and_then(|t| t.str()) == entry.as_deref());
            item.set_compact(collapsed);
        }
    }

    fn sync_logo(&self, style: &adw::StyleManager) {
        let logo = if style.is_dark() {
            LOGO_NUIT
        } else {
            LOGO_CLAIR
        };
        self.logo.set_resource(Some(logo));
    }
}

/// Toutes les entrées de navigation sous `root`.
fn nav_items(root: &gtk::Widget) -> Vec<NavItem> {
    let mut found = Vec::new();
    let mut child = root.first_child();
    while let Some(widget) = child {
        match widget.downcast_ref::<NavItem>() {
            Some(item) => found.push(item.clone()),
            None => found.extend(nav_items(&widget)),
        }
        child = widget.next_sibling();
    }
    found
}

fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}
