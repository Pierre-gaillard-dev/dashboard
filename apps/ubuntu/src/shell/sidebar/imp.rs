use std::cell::{Cell, OnceCell, RefCell};

use chrono::Local;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::navigation::Route;
use crate::services::devices::Devices;
use crate::services::link::{Link, LinkState};
use crate::shell::sync;
use crate::ui;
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
    /// L'adresse du compte, écrite dans son menu.
    #[property(get, set)]
    account_email: RefCell<String>,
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
    account: TemplateChild<gtk::Overlay>,
    #[template_child]
    account_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    account_menu: TemplateChild<gtk::Popover>,
    #[template_child]
    menu_avatar: TemplateChild<gtk::Label>,
    #[template_child]
    menu_pip: TemplateChild<gtk::Box>,
    #[template_child]
    menu_sync: TemplateChild<gtk::Label>,
    #[template_child]
    devices_count: TemplateChild<gtk::Label>,
    #[template_child]
    shortcuts_row: TemplateChild<gtk::Box>,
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

    /// Le lien avec le serveur : le menu du compte dit de quand il date.
    link: glib::WeakRef<Link>,
    /// Les appareils connectés : le menu du compte en écrit le nombre.
    devices: OnceCell<Devices>,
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

        // Le menu du compte : ses touches, et il se ferme dès qu'une de ses
        // lignes est choisie. Il relit ce qu'il montre à chaque ouverture.
        self.shortcuts_row.append(&ui::keys(&["Ctrl", "?"]));
        for row in menu_rows(self.account_menu.upcast_ref()) {
            row.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.account_menu.popdown()
            ));
        }
        self.account_menu.connect_show(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.open_menu()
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
        self.menu_avatar.set_label(&initial);

        // L'état du serveur : un mot, doublé d'un point ou d'une icône qui
        // tourne. Le point garde la couleur du lien pendant un essai.
        let state = self.link_state.get();
        let offline = self.offline.get();
        self.state_label.set_label(sync::word(state));
        self.pip.set_visible(state != LinkState::Syncing);
        self.sync_icon.set_visible(state == LinkState::Syncing);
        for pip in [&*self.pip, &*self.avatar_pip, &*self.menu_pip] {
            set_class(pip, "pip-ok", !offline);
            set_class(pip, "pip-warning", offline);
        }
        self.retry_button.set_visible(offline && !collapsed);
        set_class(&*self.retry_button, "turning", self.retrying.get());
        self.account_button
            .set_tooltip_text(collapsed.then(|| sync::word(state)));
        self.account_button
            .update_property(&[gtk::accessible::Property::Label(&format!(
                "Compte de {}, {}",
                self.account_name.borrow(),
                sync::word(state)
            ))]);
        self.tell_sync();

        let entry = Route::parse(&self.route.borrow()).map(|route| route.entry().path());
        for item in nav_items(obj.upcast_ref()) {
            let target = item.action_target_value();
            item.set_active(target.as_ref().and_then(|t| t.str()) == entry.as_deref());
            item.set_compact(collapsed);
        }
    }

    /// Donne au menu du compte de quoi dire l'heure de l'état du serveur et
    /// le nombre d'appareils connectés.
    pub(super) fn bind_account(&self, link: &Link, devices: &Devices) {
        self.link.set(Some(link));
        devices.connect_state_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |devices| imp.tell_devices(devices)
        ));
        self.tell_devices(devices);
        self.devices
            .set(devices.clone())
            .expect("la barre latérale n'est reliée qu'une fois");
        self.tell_sync();
    }

    /// Le menu s'ouvre : son heure est celle du moment, et les appareils
    /// sont recomptés.
    fn open_menu(&self) {
        self.tell_sync();
        if let Some(devices) = self.devices.get().cloned() {
            glib::spawn_future_local(async move { devices.load().await });
        }
    }

    /// L'état du serveur et son heure : « Synchronisé à l'instant ».
    fn tell_sync(&self) {
        let read_at = self.link.upgrade().and_then(|link| link.read_at());
        self.menu_sync.set_label(&sync::sentence(
            self.link_state.get(),
            read_at,
            Local::now(),
        ));
    }

    /// Le nombre d'appareils, une fois lus.
    fn tell_devices(&self, devices: &Devices) {
        let count = devices
            .count()
            .map(|count| count.to_string())
            .unwrap_or_default();
        self.devices_count.set_label(&count);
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

/// Les lignes d'un menu : ses boutons `menu-row`.
fn menu_rows(root: &gtk::Widget) -> Vec<gtk::Button> {
    let mut found = Vec::new();
    let mut child = root.first_child();
    while let Some(widget) = child {
        match widget.downcast_ref::<gtk::Button>() {
            Some(row) if row.has_css_class("menu-row") => found.push(row.clone()),
            _ => found.extend(menu_rows(&widget)),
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

    #[gtk::test]
    fn the_account_menu_tells_the_account_and_counts_its_devices() {
        use serde_json::json;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

        let api = prepare(async {
            let api = server().await;
            let open = |id: u32, platform: &str, current: bool| {
                json!({
                    "id": format!("00000000-0000-4000-8000-{id:012}"),
                    "platform": platform,
                    "deviceName": "poste",
                    "current": current,
                    "createdAt": "2026-12-18T12:00:00.000Z",
                    "lastUsedAt": "2026-12-20T12:00:00.000Z",
                    "expiresAt": "2027-01-20T12:00:00.000Z",
                })
            };
            Mock::given(method("GET"))
                .and(path("/v1/auth/sessions"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                    open(1, "ubuntu", true),
                    open(2, "android", false),
                    open(3, "web", false),
                ])))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let devices = Devices::new(&session);
            let sidebar: super::super::Sidebar = glib::Object::new();
            sidebar.set_account_name("pierre");
            sidebar.set_account_email(session.email().unwrap_or_default());
            sidebar.bind_account(session.link(), &devices);
            let imp = sidebar.imp();

            assert_eq!(imp.menu_avatar.label(), "P");
            // La session vient de répondre : l'état porte son heure.
            assert_eq!(imp.menu_sync.label(), "Synchronisé à l'instant");
            // Les appareils ne sont comptés qu'une fois lus.
            assert_eq!(imp.devices_count.label(), "");
            devices.load().await;
            assert_eq!(imp.devices_count.label(), "3");

            // Trois lignes : les appareils, les raccourcis et la déconnexion.
            let rows = menu_rows(imp.account_menu.upcast_ref());
            let actions: Vec<_> = rows
                .iter()
                .map(|row| {
                    let target = row.action_target_value();
                    (
                        row.action_name().unwrap_or_default().to_string(),
                        target.and_then(|t| t.str().map(str::to_owned)),
                    )
                })
                .collect();
            let action =
                |name: &str, target: Option<&str>| (name.to_owned(), target.map(str::to_owned));
            assert_eq!(
                actions,
                [
                    action("win.open-settings", Some("devices")),
                    action("win.open-settings", Some("shortcuts")),
                    action("app.sign-out", None),
                ]
            );

            // Hors ligne : le menu dit de quand datent les données.
            sidebar.set_offline(true);
            sidebar.set_link_state(LinkState::Offline);
            assert!(
                imp.menu_sync
                    .label()
                    .starts_with("Hors ligne · données de ")
            );
            assert!(imp.menu_pip.has_css_class("pip-warning"));
        });
    }
}
