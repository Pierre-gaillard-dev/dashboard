//! Les appareils connectés au compte : une session ouverte par appareil,
//! lue dans l'API (`GET /v1/auth/sessions`). Un appareil se déconnecte d'ici
//! (`DELETE /v1/auth/sessions/{id}`), sauf celui de l'app.

use std::cell::{Cell, RefCell};

use chrono::{DateTime, Local};
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::auth::CallError;
use super::board::LoadState;
use super::session::Session;
use crate::api;
use crate::dates;

/// Ce qu'est un appareil : son icône en dépend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// L'app Ubuntu.
    Desktop,
    /// L'app Android.
    Phone,
    /// Un navigateur.
    Browser,
}

/// Un appareil connecté, tel que la rubrique Appareils l'écrit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub id: String,
    pub kind: Kind,
    /// « App Ubuntu », « Pixel 9 », « Chrome sur Linux ».
    pub name: String,
    /// « poste · connecté le 18 décembre », « App Android · utilisé hier ».
    pub detail: String,
    /// La session de l'app elle-même.
    pub current: bool,
}

/// Le navigateur et le système d'un en-tête `User-Agent` : « Chrome sur
/// Linux ». `None` si l'en-tête ne nomme aucun navigateur connu.
pub fn browser(user_agent: &str) -> Option<String> {
    let has = |mark: &str| user_agent.contains(mark);
    // L'ordre compte : Edge et Opera se disent aussi Chrome, et Chrome se dit
    // aussi Safari.
    let browser = if has("Edg/") || has("EdgA/") || has("EdgiOS/") {
        "Edge"
    } else if has("OPR/") {
        "Opera"
    } else if has("Firefox/") || has("FxiOS/") {
        "Firefox"
    } else if has("Chrome/") || has("CriOS/") {
        "Chrome"
    } else if has("Safari/") {
        "Safari"
    } else {
        return None;
    };
    // Android se dit aussi Linux, et l'iPhone se dit « like Mac OS X ».
    let system = if has("Android") {
        Some("Android")
    } else if has("iPhone") || has("iPad") {
        Some("iOS")
    } else if has("Windows") {
        Some("Windows")
    } else if has("CrOS") {
        Some("ChromeOS")
    } else if has("Mac OS X") || has("Macintosh") {
        Some("macOS")
    } else if has("Linux") {
        Some("Linux")
    } else {
        None
    };
    Some(match system {
        Some(system) => format!("{browser} sur {system}"),
        None => browser.to_owned(),
    })
}

/// « utilisé hier », « utilisé il y a 6 jours » : la dernière utilisation
/// d'un appareil. Au-delà d'un mois, le jour est écrit.
fn used(last: Option<DateTime<Local>>, now: DateTime<Local>) -> String {
    let Some(last) = last else {
        return "jamais utilisé".to_owned();
    };
    let (day, today) = (last.date_naive(), now.date_naive());
    match (today - day).num_days() {
        ..=0 => "utilisé aujourd'hui".to_owned(),
        1 => "utilisé hier".to_owned(),
        days @ 2..=30 => format!("utilisé il y a {days} jours"),
        _ => format!("utilisé le {}", dates::long(day, today)),
    }
}

/// Ce que la rubrique écrit d'une session.
fn device(session: &api::Session, now: DateTime<Local>) -> Device {
    let given = session
        .device_name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty());
    // L'app Ubuntu porte son nom, et celui du poste passe dessous. Un
    // téléphone porte le sien. Un navigateur n'en a pas : l'API a gardé son
    // en-tête `User-Agent`.
    let (kind, name, origin) = match session.platform {
        api::SessionPlatform::Ubuntu => (Kind::Desktop, "App Ubuntu".to_owned(), given),
        api::SessionPlatform::Android => match given {
            Some(name) => (Kind::Phone, name.to_owned(), Some("App Android")),
            None => (Kind::Phone, "App Android".to_owned(), None),
        },
        api::SessionPlatform::Web => match given.and_then(browser) {
            Some(name) => (Kind::Browser, name, Some("Navigateur")),
            None => (Kind::Browser, "Navigateur".to_owned(), None),
        },
    };
    let when = if session.current {
        let day = session.created_at.with_timezone(&Local).date_naive();
        format!("connecté le {}", dates::long(day, now.date_naive()))
    } else {
        used(
            session.last_used_at.map(|last| last.with_timezone(&Local)),
            now,
        )
    };
    Device {
        id: session.id.to_string(),
        kind,
        name,
        detail: match origin {
            Some(origin) => format!("{origin} · {when}"),
            None => when,
        },
        current: session.current,
    }
}

/// Les appareils, celui de l'app en premier, puis du dernier utilisé au
/// plus ancien.
fn arrange(mut sessions: Vec<api::Session>, now: DateTime<Local>) -> Vec<Device> {
    sessions.sort_by(|a, b| {
        b.current
            .cmp(&a.current)
            .then(b.last_used_at.cmp(&a.last_used_at))
            .then(b.created_at.cmp(&a.created_at))
    });
    sessions
        .iter()
        .map(|session| device(session, now))
        .collect()
}

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Devices)]
    pub struct Devices {
        /// Où en est la lecture. Notifié à chaque changement de la liste,
        /// même si l'état reste le même.
        #[property(get, builder(LoadState::default()))]
        pub(super) state: Cell<LoadState>,
        pub(super) session: glib::WeakRef<Session>,
        pub(super) list: RefCell<Vec<Device>>,
        /// Chaque lecture a son numéro : seule la dernière demandée compte.
        pub(super) reading: Cell<u32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Devices {
        const NAME: &'static str = "OverkillDevices";
        type Type = super::Devices;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Devices {}
}

glib::wrapper! {
    pub struct Devices(ObjectSubclass<imp::Devices>);
}

impl Devices {
    pub fn new(session: &Session) -> Self {
        let devices: Self = glib::Object::new();
        devices.imp().session.set(Some(session));
        devices
    }

    /// Les appareils lus, celui de l'app en premier.
    pub fn list(&self) -> Vec<Device> {
        self.imp().list.borrow().clone()
    }

    /// Leur nombre, une fois lus.
    pub fn count(&self) -> Option<usize> {
        (self.state() == LoadState::Ready).then(|| self.imp().list.borrow().len())
    }

    /// Lit les appareils. Une liste déjà lue reste affichée pendant sa
    /// relecture ; si le serveur ne répond pas, elle est oubliée : un appareil
    /// ne se déconnecte pas sans lui.
    pub async fn load(&self) {
        let imp = self.imp();
        let Some(session) = imp.session.upgrade() else {
            return;
        };
        let reading = imp.reading.get().wrapping_add(1);
        imp.reading.set(reading);
        if self.state() != LoadState::Ready {
            self.settle(LoadState::Loading);
        }

        let read = session
            .read(|client| async move { client.list_sessions().await })
            .await;
        if imp.reading.get() != reading {
            return;
        }
        match read {
            Ok(sessions) => {
                imp.list.replace(arrange(sessions, Local::now()));
                self.settle(LoadState::Ready);
            }
            Err(error) => {
                glib::g_warning!("overkill", "appareils non lus : {error:?}");
                imp.list.borrow_mut().clear();
                self.settle(LoadState::Failed);
            }
        }
    }

    /// Déconnecte un appareil : sa session est révoquée, et il quitte la
    /// liste. `false` si l'API a refusé ou n'a pas répondu.
    pub async fn disconnect(&self, id: &str) -> bool {
        let imp = self.imp();
        let Some(session) = imp.session.upgrade() else {
            return false;
        };
        let target = id.to_owned();
        let revoked = session
            .call(move |client| {
                let id = target.clone();
                async move { client.revoke_session(id).await }
            })
            .await;
        match revoked {
            Ok(()) => {}
            // Déjà déconnecté ailleurs : le résultat est le même.
            Err(CallError::Api(answer)) if answer.status == 404 => {}
            Err(error) => {
                glib::g_warning!("overkill", "appareil non déconnecté : {error:?}");
                return false;
            }
        }
        imp.list.borrow_mut().retain(|device| device.id != id);
        self.settle(self.state());
        true
    }

    /// Oublie tout : la session se ferme.
    pub fn forget(&self) {
        let imp = self.imp();
        imp.reading.set(imp.reading.get().wrapping_add(1));
        imp.list.borrow_mut().clear();
        self.settle(LoadState::Idle);
    }

    fn settle(&self, state: LoadState) {
        self.imp().state.set(state);
        self.notify_state();
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    use super::*;
    use crate::services::runtime;
    use crate::services::session::tests::{MemoryStore, lone_server, on_main_loop, session, stop};

    const CHROME: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

    #[test]
    fn a_browser_is_named_from_its_user_agent() {
        for (user_agent, name) in [
            (CHROME, Some("Chrome sur Linux")),
            (
                "Mozilla/5.0 (X11; Ubuntu; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0",
                Some("Firefox sur Linux"),
            ),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15",
                Some("Safari sur macOS"),
            ),
            (
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0",
                Some("Edge sur Windows"),
            ),
            (
                "Mozilla/5.0 (Linux; Android 15; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36",
                Some("Chrome sur Android"),
            ),
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1",
                Some("Safari sur iOS"),
            ),
            ("Mozilla/5.0 Firefox/133.0", Some("Firefox")),
            ("curl/8.5.0", None),
        ] {
            assert_eq!(browser(user_agent).as_deref(), name, "{user_agent}");
        }
    }

    fn at(day: u32, hour: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap()
    }

    #[test]
    fn the_last_use_is_told_in_days() {
        let now = at(24, 10);
        assert_eq!(used(None, now), "jamais utilisé");
        assert_eq!(used(Some(at(24, 1)), now), "utilisé aujourd'hui");
        // La veille au soir : hier, même à moins de 24 heures.
        assert_eq!(used(Some(at(23, 23)), now), "utilisé hier");
        assert_eq!(used(Some(at(18, 10)), now), "utilisé il y a 6 jours");
        let long_ago = Local.with_ymd_and_hms(2026, 11, 3, 9, 0, 0).unwrap();
        assert_eq!(used(Some(long_ago), now), "utilisé le 3 novembre");
    }

    fn open(id: u32, platform: &str, name: Option<&str>, current: bool, used: u32) -> api::Session {
        serde_json::from_value(json!({
            "id": format!("00000000-0000-4000-8000-{id:012}"),
            "platform": platform,
            "deviceName": name,
            "current": current,
            "createdAt": Utc.with_ymd_and_hms(2026, 12, 18, 12, 0, 0).unwrap(),
            "lastUsedAt": Utc.with_ymd_and_hms(2026, 12, used, 12, 0, 0).unwrap(),
            "expiresAt": Utc.with_ymd_and_hms(2027, 1, 20, 12, 0, 0).unwrap(),
        }))
        .unwrap()
    }

    #[test]
    fn this_device_comes_first_then_the_last_used() {
        let sessions = vec![
            open(1, "web", Some(CHROME), false, 18),
            open(2, "android", Some("Pixel 9"), false, 23),
            open(3, "ubuntu", Some("poste"), true, 20),
            open(4, "web", Some("curl/8.5.0"), false, 1),
            open(5, "android", None, false, 2),
        ];
        let told: Vec<(Kind, String, String, bool)> = arrange(sessions, at(24, 10))
            .into_iter()
            .map(|device| (device.kind, device.name, device.detail, device.current))
            .collect();
        let line = |kind, name: &str, detail: &str, current| {
            (kind, name.to_owned(), detail.to_owned(), current)
        };
        assert_eq!(
            told,
            [
                line(
                    Kind::Desktop,
                    "App Ubuntu",
                    "poste · connecté le 18 décembre",
                    true
                ),
                line(Kind::Phone, "Pixel 9", "App Android · utilisé hier", false),
                line(
                    Kind::Browser,
                    "Chrome sur Linux",
                    "Navigateur · utilisé il y a 6 jours",
                    false
                ),
                line(Kind::Phone, "App Android", "utilisé il y a 22 jours", false),
                line(
                    Kind::Browser,
                    "Navigateur",
                    "utilisé il y a 23 jours",
                    false
                ),
            ]
        );
    }

    fn listed() -> serde_json::Value {
        json!([
            open(1, "web", Some(CHROME), false, 18),
            open(3, "ubuntu", Some("poste"), true, 20),
        ])
    }

    #[test]
    fn devices_are_read_then_one_is_disconnected() {
        let api = runtime::block_on(async {
            let api = lone_server().await;
            Mock::given(method("GET"))
                .and(path("/v1/auth/sessions"))
                .respond_with(ResponseTemplate::new(200).set_body_json(listed()))
                .mount(&api)
                .await;
            Mock::given(method("DELETE"))
                .and(path(
                    "/v1/auth/sessions/00000000-0000-4000-8000-000000000001",
                ))
                .respond_with(ResponseTemplate::new(204))
                .expect(1)
                .mount(&api)
                .await;
            Mock::given(method("DELETE"))
                .and(path(
                    "/v1/auth/sessions/00000000-0000-4000-8000-000000000003",
                ))
                .respond_with(ResponseTemplate::new(500))
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let devices = Devices::new(&session);
            assert_eq!(devices.count(), None);

            devices.load().await;
            assert_eq!(devices.state(), LoadState::Ready);
            assert_eq!(devices.count(), Some(2));
            let list = devices.list();
            assert!(list[0].current && list[0].name == "App Ubuntu");

            // L'API refuse : rien ne change.
            assert!(!devices.disconnect(&list[0].id).await);
            assert_eq!(devices.count(), Some(2));

            assert!(devices.disconnect(&list[1].id).await);
            assert_eq!(devices.count(), Some(1));
            assert!(devices.list()[0].current);

            // La session se ferme : plus rien n'est connu.
            devices.forget();
            assert_eq!((devices.state(), devices.count()), (LoadState::Idle, None));
        });
        stop(api);
    }

    #[test]
    fn devices_are_forgotten_when_the_server_is_silent() {
        let api = runtime::block_on(async {
            let api = lone_server().await;
            Mock::given(method("GET"))
                .and(path("/v1/auth/sessions"))
                .respond_with(ResponseTemplate::new(200).set_body_json(listed()))
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let devices = Devices::new(&session);
            devices.load().await;
            let id = devices.list()[1].id.clone();

            stop(api);
            // Sans serveur, un appareil ne se déconnecte pas.
            assert!(!devices.disconnect(&id).await);
            assert_eq!(devices.count(), Some(2));

            devices.load().await;
            assert_eq!(devices.state(), LoadState::Failed);
            assert!(devices.list().is_empty() && devices.count().is_none());
        });
    }
}
