use std::cell::{OnceCell, RefCell};
use std::collections::HashSet;

use adw::prelude::*;
use adw::subclass::prelude::*;
use chrono::Local;
use gtk::glib;

use super::SECTIONS;
use crate::services::board::LoadState;
use crate::services::devices::{Device, Devices, Kind};
use crate::services::link::Link;
use crate::services::session::Session;
use crate::shell::{account, sync};
use crate::shortcuts::SHORTCUTS;
use crate::ui;
use crate::ui::skeleton::{block, column, disc, line, row};

const RESOURCES: &str = "/dev/overkill/Dashboard/illustrations";

/// Ce que dit la ligne d'un appareil que l'API a refusé de déconnecter.
const REFUSED: &str = "L'appareil n'a pas été déconnecté.";

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::SettingsDialog)]
#[template(resource = "/dev/overkill/Dashboard/ui/settings_dialog.ui")]
pub struct SettingsDialog {
    /// La rubrique affichée : `appearance`, `devices`, `shortcuts`, `account`.
    #[property(get, set = Self::set_section)]
    section: RefCell<String>,

    #[template_child]
    version: TemplateChild<gtk::Label>,
    #[template_child]
    views: TemplateChild<gtk::Stack>,
    #[template_child]
    theme_system: TemplateChild<gtk::Picture>,
    #[template_child]
    theme_light: TemplateChild<gtk::Picture>,
    #[template_child]
    theme_night: TemplateChild<gtk::Picture>,
    #[template_child]
    devices_views: TemplateChild<gtk::Stack>,
    #[template_child]
    devices_contours: TemplateChild<ui::Skeleton>,
    #[template_child]
    devices_list: TemplateChild<gtk::Box>,
    #[template_child]
    shortcuts_list: TemplateChild<gtk::Box>,
    #[template_child]
    avatar: TemplateChild<gtk::Label>,
    #[template_child]
    account_name: TemplateChild<gtk::Label>,
    #[template_child]
    account_email: TemplateChild<gtk::Label>,
    #[template_child]
    sync_pip: TemplateChild<gtk::Box>,
    #[template_child]
    sync_label: TemplateChild<gtk::Label>,

    devices: OnceCell<Devices>,
    /// Les appareils que l'API a refusé de déconnecter : leur ligne le dit.
    refused: RefCell<HashSet<String>>,
    /// Ce que la fenêtre suit, pour s'en détacher à sa fermeture.
    followed: RefCell<Vec<(glib::Object, glib::SignalHandlerId)>>,
}

#[glib::object_subclass]
impl ObjectSubclass for SettingsDialog {
    const NAME: &'static str = "OverkillSettingsDialog";
    type Type = super::SettingsDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        ui::Skeleton::ensure_type();
        klass.bind_template();
        klass.install_property_action("settings.section", "section");
        klass.install_action("settings.close", None, |dialog, _, _| {
            dialog.close();
        });
        klass.install_action("settings.read-devices", None, |dialog, _, _| {
            dialog.imp().read_devices();
        });
        // La fenêtre se ferme d'abord : la page de connexion la remplace.
        klass.install_action("settings.sign-out", None, |dialog, _, _| {
            dialog.close();
            let _ = dialog.activate_action("app.sign-out", None);
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for SettingsDialog {
    fn constructed(&self) {
        self.parent_constructed();
        let obj = self.obj();
        ui::dialog::close_on_click_outside(&*obj);
        self.section.replace(SECTIONS[0].to_owned());

        self.version
            .set_label(&format!("Overkill {}", env!("CARGO_PKG_VERSION")));
        for (picture, file) in [
            (&self.theme_system, "theme-systeme.svg"),
            (&self.theme_light, "theme-clair.svg"),
            (&self.theme_night, "theme-nuit.svg"),
        ] {
            let drawing = gtk::Svg::from_resource(&format!("{RESOURCES}/{file}"));
            picture.set_paintable(Some(&drawing));
        }
        self.devices_contours.fill(&contours());
        for shortcut in &SHORTCUTS {
            self.shortcuts_list
                .append(&shortcut_row(shortcut.label, shortcut.keys));
        }
    }

    fn dispose(&self) {
        for (object, handler) in self.followed.take() {
            object.disconnect(handler);
        }
    }
}

impl WidgetImpl for SettingsDialog {}
impl AdwDialogImpl for SettingsDialog {}

impl SettingsDialog {
    pub(super) fn setup(&self, session: &Session, devices: &Devices) {
        let follow_account = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |session: &Session| {
                let (name, email) = (session.name(), session.email());
                let name = account::shown_name(name.as_deref(), email.as_deref());
                imp.avatar.set_label(&account::initial(&name));
                imp.account_name.set_label(&name);
                let email = email.unwrap_or_default();
                imp.account_email.set_visible(!email.is_empty());
                imp.account_email.set_label(&email);
            }
        );
        follow_account(session);
        let handler = session.connect_email_notify(follow_account.clone());
        self.follow(session, handler);
        let handler = session.connect_name_notify(follow_account);
        self.follow(session, handler);

        let link = session.link();
        let follow_link = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |link: &Link| imp.tell_sync(link)
        );
        follow_link(link);
        let handler = link.connect_notify_local(None, move |link, _| follow_link(link));
        self.follow(link, handler);

        let handler = devices.connect_state_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.show_devices()
        ));
        self.follow(devices, handler);
        self.devices
            .set(devices.clone())
            .expect("la fenêtre n'est configurée qu'une fois");
        self.show_devices();
    }

    fn follow(&self, object: &impl IsA<glib::Object>, handler: glib::SignalHandlerId) {
        self.followed
            .borrow_mut()
            .push((object.clone().upcast(), handler));
    }

    fn set_section(&self, section: &str) {
        let section = if SECTIONS.contains(&section) {
            section
        } else {
            SECTIONS[0]
        };
        self.section.replace(section.to_owned());
        self.views.set_visible_child_name(section);
        // Les appareils sont relus à chaque ouverture de leur rubrique.
        if section == "devices" {
            self.read_devices();
        }
    }

    fn read_devices(&self) {
        let Some(devices) = self.devices.get().cloned() else {
            return;
        };
        self.refused.borrow_mut().clear();
        glib::spawn_future_local(async move { devices.load().await });
    }

    /// L'état du serveur et son heure, comme dans le menu du compte.
    fn tell_sync(&self, link: &Link) {
        let offline = link.offline();
        for (class, on) in [("pip-ok", !offline), ("pip-warning", offline)] {
            if on {
                self.sync_pip.add_css_class(class);
            } else {
                self.sync_pip.remove_css_class(class);
            }
        }
        self.sync_label
            .set_label(&sync::sentence(link.state(), link.read_at(), Local::now()));
    }

    /// Les contours pendant la première lecture, puis une ligne par
    /// appareil, ou « Appareils non lus ».
    fn show_devices(&self) {
        let Some(devices) = self.devices.get() else {
            return;
        };
        let page = match devices.state() {
            LoadState::Idle | LoadState::Loading => "loading",
            LoadState::Failed => "failed",
            LoadState::Ready => {
                while let Some(row) = self.devices_list.first_child() {
                    self.devices_list.remove(&row);
                }
                for device in devices.list() {
                    self.devices_list.append(&self.device_row(&device));
                }
                "list"
            }
        };
        ui::skeleton::show(&self.devices_views, page);
    }

    fn device_row(&self, device: &Device) -> gtk::Widget {
        let icon = gtk::Image::from_icon_name(match device.kind {
            Kind::Desktop => "ph-desktop-symbolic",
            Kind::Phone => "ph-device-mobile-symbolic",
            Kind::Browser => "ph-browser-symbolic",
        });
        icon.set_accessible_role(gtk::AccessibleRole::Presentation);

        let name = gtk::Label::builder()
            .label(&device.name)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        name.add_css_class("t-body-strong");
        let detail = gtk::Label::builder()
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        detail.add_css_class("detail");
        if self.refused.borrow().contains(&device.id) {
            detail.set_label(REFUSED);
            detail.add_css_class("error");
        } else {
            detail.set_label(&device.detail);
        }
        let texts = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .hexpand(true)
            .valign(gtk::Align::Center)
            .build();
        texts.append(&name);
        texts.append(&detail);

        let row = gtk::Box::default();
        row.add_css_class("device");
        row.append(&icon);
        row.append(&texts);
        if device.current {
            let here = gtk::Label::builder()
                .label("Cet appareil")
                .valign(gtk::Align::Center)
                .build();
            here.add_css_class("here");
            row.append(&here);
        } else {
            let disconnect = gtk::Button::builder()
                .label("Déconnecter")
                .valign(gtk::Align::Center)
                .build();
            disconnect.add_css_class("btn");
            disconnect.add_css_class("btn-line");
            disconnect.update_property(&[gtk::accessible::Property::Label(&format!(
                "Déconnecter {}",
                device.name
            ))]);
            let (id, told) = (device.id.clone(), device.detail.clone());
            disconnect.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                #[weak]
                detail,
                move |button| imp.disconnect(&id, &told, button, &detail)
            ));
            row.append(&disconnect);
        }
        row.upcast()
    }

    /// Déconnecte un appareil : sa ligne disparaît. Si l'API refuse, la
    /// ligne reste et le dit : un toast serait caché par la fenêtre.
    fn disconnect(&self, id: &str, told: &str, button: &gtk::Button, detail: &gtk::Label) {
        let Some(devices) = self.devices.get().cloned() else {
            return;
        };
        button.set_sensitive(false);
        self.refused.borrow_mut().remove(id);
        detail.set_label(told);
        detail.remove_css_class("error");

        let id = id.to_owned();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            button,
            #[weak]
            detail,
            async move {
                if devices.disconnect(&id).await {
                    return;
                }
                imp.refused.borrow_mut().insert(id);
                detail.set_label(REFUSED);
                detail.add_css_class("error");
                button.set_sensitive(true);
                detail.announce(REFUSED, gtk::AccessibleAnnouncementPriority::High);
            }
        ));
    }
}

/// Trois lignes grises, à la place des appareils pendant leur lecture.
fn contours() -> gtk::Widget {
    let rows = [(92, 190), (64, 150), (124, 196)].map(|(name, detail)| {
        let texts = column(8, [line(name, 10), line(detail, 8)]);
        texts.set_hexpand(true);
        let device = row(12, [disc(20), texts, block(84, 26, 13)]);
        for shape in [device.first_child(), device.last_child()]
            .into_iter()
            .flatten()
        {
            shape.set_valign(gtk::Align::Center);
        }
        if let Some(texts) = device.first_child().and_then(|disc| disc.next_sibling()) {
            texts.set_valign(gtk::Align::Center);
        }
        device.set_height_request(60);
        device
    });
    column(0, rows)
}

/// Ce que fait un raccourci, puis ses touches.
fn shortcut_row(label: &str, keys: &[&str]) -> gtk::Widget {
    let told = gtk::Label::builder()
        .label(label)
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    let row = gtk::Box::default();
    row.add_css_class("shortcut");
    row.append(&told);
    row.append(&ui::keys(keys));
    row.upcast()
}

#[cfg(test)]
impl SettingsDialog {
    pub(crate) fn shown_section(&self) -> Option<glib::GString> {
        self.views.visible_child_name()
    }

    pub(crate) fn devices_page(&self) -> Option<glib::GString> {
        self.devices_views.visible_child_name()
    }

    /// Les lignes des appareils : nom, détail, et s'ils se déconnectent.
    pub(crate) fn device_lines(&self) -> Vec<(String, String, bool)> {
        let mut lines = Vec::new();
        let mut row = self.devices_list.first_child();
        while let Some(current) = row {
            let texts = current.first_child().and_then(|icon| icon.next_sibling());
            let label = |widget: Option<gtk::Widget>| {
                widget
                    .and_downcast::<gtk::Label>()
                    .map(|label| label.label().to_string())
                    .unwrap_or_default()
            };
            let name = texts.as_ref().and_then(|texts| texts.first_child());
            let detail = texts.as_ref().and_then(|texts| texts.last_child());
            let button = current.last_child().and_downcast::<gtk::Button>();
            lines.push((label(name), label(detail), button.is_some()));
            row = current.next_sibling();
        }
        lines
    }

    /// Clique « Déconnecter » sur la ligne `index`.
    pub(crate) fn press_disconnect(&self, index: usize) {
        let mut row = self.devices_list.first_child();
        for _ in 0..index {
            row = row.and_then(|row| row.next_sibling());
        }
        row.and_then(|row| row.last_child())
            .and_downcast::<gtk::Button>()
            .expect("la ligne a un bouton")
            .emit_clicked();
    }

    pub(crate) fn shortcut_labels(&self) -> Vec<String> {
        let mut labels = Vec::new();
        let mut row = self.shortcuts_list.first_child();
        while let Some(current) = row {
            if let Some(label) = current.first_child().and_downcast::<gtk::Label>() {
                labels.push(label.label().to_string());
            }
            row = current.next_sibling();
        }
        labels
    }

    pub(crate) fn account_texts(&self) -> (String, String, String, String) {
        (
            self.avatar.label().to_string(),
            self.account_name.label().to_string(),
            self.account_email.label().to_string(),
            self.sync_label.label().to_string(),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use chrono::Utc;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::dates;
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const CHROME: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

    fn id(number: u32) -> String {
        format!("00000000-0000-4000-8000-{number:012}")
    }

    /// Trois appareils : l'app, un téléphone utilisé hier, un navigateur.
    fn sessions() -> serde_json::Value {
        let now = Utc::now();
        let open = |number: u32, platform: &str, name: &str, current: bool, days: i64| {
            json!({
                "id": id(number),
                "platform": platform,
                "deviceName": name,
                "current": current,
                "createdAt": now - chrono::Duration::days(13),
                "lastUsedAt": now - chrono::Duration::days(days),
                "expiresAt": now + chrono::Duration::days(30),
            })
        };
        json!([
            open(1, "web", CHROME, false, 6),
            open(2, "android", "Pixel 9", false, 1),
            open(3, "ubuntu", "poste", true, 0),
        ])
    }

    async fn listing(api: &MockServer) {
        Mock::given(method("GET"))
            .and(path("/v1/auth/sessions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(sessions()))
            .mount(api)
            .await;
    }

    async fn devices_server() -> MockServer {
        let api = server().await;
        listing(&api).await;
        for (number, status) in [(1, 500), (2, 204)] {
            Mock::given(method("DELETE"))
                .and(path(format!("/v1/auth/sessions/{}", id(number))))
                .respond_with(ResponseTemplate::new(status))
                .mount(&api)
                .await;
        }
        api
    }

    /// La fenêtre d'une session ouverte sur `api`.
    async fn dialog(api: &MockServer, section: &str) -> (super::super::SettingsDialog, Devices) {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let devices = Devices::new(&session);
        let dialog = super::super::SettingsDialog::new(&session, &devices, section);
        (dialog, devices)
    }

    /// Laisse tourner la boucle jusqu'à ce que `done` soit vrai.
    async fn until(done: impl Fn() -> bool) {
        for _ in 0..400 {
            if done() {
                return;
            }
            glib::timeout_future(Duration::from_millis(5)).await;
        }
        panic!("l'attente n'aboutit pas");
    }

    #[gtk::test]
    fn the_window_opens_on_the_asked_section() {
        let api = prepare(server());
        on_gtk_loop(async {
            let (dialog, _) = dialog(&api, "shortcuts").await;
            let imp = dialog.imp();
            assert_eq!(imp.shown_section().as_deref(), Some("shortcuts"));
            assert_eq!(
                imp.shortcut_labels(),
                [
                    "Ouvrir la recherche",
                    "Nouveau ticket",
                    "Replier la barre latérale",
                    "Ouvrir les paramètres",
                    "Afficher les raccourcis",
                    "Fermer une fenêtre",
                ]
            );

            // Le compte : son initiale, son nom, son adresse et l'état du serveur.
            dialog.set_section("account");
            assert_eq!(imp.shown_section().as_deref(), Some("account"));
            let (initial, name, email, sync) = imp.account_texts();
            assert_eq!((initial.as_str(), name.as_str()), ("A", "Ada"));
            assert_eq!(email, "proprietaire@example.com");
            assert_eq!(sync, "Synchronisé à l'instant");
            assert_eq!(imp.version.label(), "Overkill 0.1.0");

            // Une rubrique inconnue mène à la première.
            dialog.set_section("ailleurs");
            assert_eq!(dialog.section(), "appearance");
            assert_eq!(imp.shown_section().as_deref(), Some("appearance"));
        });
    }

    #[gtk::test]
    fn a_device_is_disconnected_and_a_refusal_is_written_in_its_line() {
        let api = prepare(devices_server());
        on_gtk_loop(async {
            let (dialog, devices) = dialog(&api, "appearance").await;
            let imp = dialog.imp();
            // Tant que rien n'est lu : les contours.
            assert_eq!(imp.devices_page().as_deref(), Some("loading"));

            dialog.set_section("devices");
            until(|| devices.state() == LoadState::Ready).await;
            assert_eq!(imp.devices_page().as_deref(), Some("list"));
            let today = dates::today();
            let connected = dates::long(
                dates::local_day(Utc::now() - chrono::Duration::days(13)),
                today,
            );
            let line =
                |name: &str, detail: &str, leaves| (name.to_owned(), detail.to_owned(), leaves);
            assert_eq!(
                imp.device_lines(),
                [
                    line(
                        "App Ubuntu",
                        &format!("poste · connecté le {connected}"),
                        false
                    ),
                    line("Pixel 9", "App Android · utilisé hier", true),
                    line(
                        "Chrome sur Linux",
                        "Navigateur · utilisé il y a 6 jours",
                        true
                    ),
                ]
            );

            // L'API refuse : la ligne reste, et le dit.
            imp.press_disconnect(2);
            until(|| imp.device_lines()[2].1 == REFUSED).await;
            assert_eq!(imp.device_lines().len(), 3);

            // L'API accepte : la ligne disparaît, sans confirmation. Celle
            // du refus garde son message.
            imp.press_disconnect(1);
            until(|| imp.device_lines().len() == 2).await;
            assert_eq!(
                imp.device_lines()[1],
                line("Chrome sur Linux", REFUSED, true)
            );
            assert_eq!(devices.count(), Some(2));
        });
    }

    #[gtk::test]
    fn devices_not_read_say_so_and_offer_to_retry() {
        // Le faux serveur ne connaît pas encore les sessions.
        let api = prepare(server());
        on_gtk_loop(async {
            let (dialog, devices) = dialog(&api, "devices").await;
            let imp = dialog.imp();
            until(|| devices.state() == LoadState::Failed).await;
            assert_eq!(imp.devices_page().as_deref(), Some("failed"));

            // Les autres rubriques restent utilisables.
            dialog.set_section("appearance");
            assert_eq!(imp.shown_section().as_deref(), Some("appearance"));

            listing(&api).await;
            dialog.set_section("devices");
            WidgetExt::activate_action(&dialog, "settings.read-devices", None).unwrap();
            until(|| devices.state() == LoadState::Ready).await;
            assert_eq!(imp.devices_page().as_deref(), Some("list"));
            assert_eq!(imp.device_lines().len(), 3);
        });
    }
}
