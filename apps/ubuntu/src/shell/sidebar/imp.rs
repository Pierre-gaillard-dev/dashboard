use std::cell::{Cell, RefCell};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use crate::models::Project;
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
    /// Section Projets dépliée (sans effet quand la barre est repliée).
    #[property(get, set)]
    projects_expanded: Cell<bool>,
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
    projects_toggle: TemplateChild<gtk::ToggleButton>,
    #[template_child]
    projects_box: TemplateChild<gtk::Box>,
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

        for property in ["collapsed", "projects-expanded", "route", "account-name"] {
            obj.connect_notify_local(Some(property), |obj, _| obj.imp().sync());
        }
        self.sync();
    }
}

impl WidgetImpl for Sidebar {}
impl BoxImpl for Sidebar {}

impl Sidebar {
    pub(super) fn bind_projects(&self, projects: &gio::ListStore) {
        projects.connect_items_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |projects, _, _, _| imp.rebuild_projects(projects)
        ));
        self.rebuild_projects(projects);
    }

    /// Recrée une entrée par projet. La liste est courte : inutile de la
    /// mettre à jour élément par élément.
    fn rebuild_projects(&self, projects: &gio::ListStore) {
        while let Some(child) = self.projects_box.first_child() {
            self.projects_box.remove(&child);
        }
        for project in projects.iter::<Project>().flatten() {
            let route = Route::Project(project.id());
            let item: NavItem = glib::Object::builder()
                .property("planet", project.color())
                .property("title", project.name())
                .property("action-name", "win.navigate")
                .property("action-target", route.path().to_variant())
                .build();
            self.projects_box.append(&item);
        }
        self.sync();
    }

    /// Aligne le gabarit sur les propriétés.
    fn sync(&self) {
        let obj = self.obj();
        let collapsed = self.collapsed.get();
        let expanded = self.projects_expanded.get();

        set_class(&*obj, "collapsed", collapsed);
        set_class(&*self.projects_toggle, "expanded", expanded);
        // Repliée, la barre montre toujours les planètes des projets.
        self.projects_box.set_visible(collapsed || expanded);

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

        let route = self.route.borrow();
        for item in nav_items(obj.upcast_ref()) {
            let target = item.action_target_value();
            item.set_active(target.as_ref().and_then(|t| t.str()) == Some(route.as_str()));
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

/// Toutes les entrées de navigation sous `root`, fixes ou créées depuis le modèle.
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
