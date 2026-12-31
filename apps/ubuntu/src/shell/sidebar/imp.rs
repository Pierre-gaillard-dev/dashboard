use std::cell::{Cell, RefCell};

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::navigation::Route;
use crate::services::link::LinkState;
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
    /// L'état du serveur, écrit sous le nom du compte.
    #[property(get, set, builder(LinkState::default()))]
    link_state: Cell<LinkState>,
    /// Le serveur ne répond pas : « Réessayer » est proposé.
    #[property(get, set)]
    offline: Cell<bool>,
    /// Un essai demandé est en cours : l'icône de « Réessayer » tourne.
    #[property(get, set)]
    retrying: Cell<bool>,

    #[template_child]
    logo: TemplateChild<gtk::Image>,
    #[template_child]
    brand: TemplateChild<gtk::Box>,
    #[template_child]
    account: TemplateChild<gtk::Box>,
    #[template_child]
    avatar: TemplateChild<gtk::Label>,
    #[template_child]
    avatar_pip: TemplateChild<gtk::Box>,
    #[template_child]
    pip: TemplateChild<gtk::Box>,
    #[template_child]
    sync_icon: TemplateChild<gtk::Image>,
    #[template_child]
    state_label: TemplateChild<gtk::Label>,
    #[template_child]
    retry_button: TemplateChild<gtk::Button>,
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

        for property in [
            "collapsed",
            "route",
            "account-name",
            "link-state",
            "offline",
            "retrying",
        ] {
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

        // L'état du serveur : un mot, doublé d'un point ou d'une icône qui
        // tourne. Le point garde la couleur du lien pendant un essai.
        let state = self.link_state.get();
        let offline = self.offline.get();
        self.state_label.set_label(state_text(state));
        self.pip.set_visible(state != LinkState::Syncing);
        self.sync_icon.set_visible(state == LinkState::Syncing);
        for pip in [&*self.pip, &*self.avatar_pip] {
            set_class(pip, "pip-ok", !offline);
            set_class(pip, "pip-warning", offline);
        }
        self.retry_button.set_visible(offline && !collapsed);
        set_class(&*self.retry_button, "turning", self.retrying.get());
        self.account
            .set_tooltip_text(collapsed.then(|| state_text(state)));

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

/// Ce qui s'écrit sous le nom du compte.
fn state_text(state: LinkState) -> &'static str {
    match state {
        LinkState::Synced => "Synchronisé",
        LinkState::Syncing => "Synchronisation",
        LinkState::Offline => "Hors ligne",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[gtk::test]
    fn the_account_tells_the_state_of_the_server() {
        crate::testing::init_widgets();
        let sidebar: super::super::Sidebar = glib::Object::new();
        let imp = sidebar.imp();
        assert_eq!(imp.state_label.label(), "Synchronisé");
        assert!(imp.pip.has_css_class("pip-ok") && imp.pip.is_visible());
        assert!(!imp.sync_icon.is_visible() && !imp.retry_button.is_visible());

        // Un appel qui dure : l'icône tourne à la place du point.
        sidebar.set_link_state(LinkState::Syncing);
        assert_eq!(imp.state_label.label(), "Synchronisation");
        assert!(imp.sync_icon.is_visible() && !imp.pip.is_visible());

        // Une coupure : « Réessayer » est proposé.
        sidebar.set_offline(true);
        sidebar.set_link_state(LinkState::Offline);
        assert_eq!(imp.state_label.label(), "Hors ligne");
        assert!(imp.pip.has_css_class("pip-warning") && !imp.pip.has_css_class("pip-ok"));
        assert!(imp.retry_button.is_visible());
        assert!(!imp.retry_button.has_css_class("turning"));

        // Un essai en cours : son icône tourne, et le mot le dit.
        sidebar.set_retrying(true);
        sidebar.set_link_state(LinkState::Syncing);
        assert!(imp.retry_button.has_css_class("turning"));
        assert_eq!(imp.state_label.label(), "Synchronisation");

        // Repliée : le point de l'avatar garde la couleur, sans bouton.
        sidebar.set_collapsed(true);
        assert!(imp.avatar_pip.is_visible() && imp.avatar_pip.has_css_class("pip-warning"));
        assert!(!imp.retry_button.is_visible());
    }
}
