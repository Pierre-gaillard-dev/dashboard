//! Les fichiers joints aux tickets : leur liste par ticket, les envois en
//! cours, le contenu des fichiers déjà lus, et le dernier retrait, que
//! l'API garde un temps pour qu'il puisse être annulé.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, OnceLock};

use bytes::Bytes;
use gtk::glib;
use gtk::glib::subclass::Signal;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::auth::{CallError, Upload};
use super::board::heard;
use super::session::Session;
use crate::api;
use crate::models::Attachment;

/// Le poids maximal d'un fichier joint : la limite par défaut de l'API, qui
/// reste seule à décider (`ATTACHMENT_MAX_BYTES`).
pub const MAX_BYTES: u64 = 20 * 1024 * 1024;

/// Ce que dit un fichier refusé, sous son nom.
pub const TOO_LARGE: &str = "Plus de 20 Mo";
pub const EMPTY: &str = "Fichier vide";
const UNREACHABLE: &str = "Serveur injoignable";
const REFUSED: &str = "Envoi refusé";

/// La part affichée d'un envoi tant que l'API n'a pas répondu. Les octets
/// comptés sont ceux remis au réseau : les derniers peuvent encore être en
/// route, et le fichier n'est joint qu'à la réponse.
const SENT_AT_MOST: f64 = 0.99;

/// Le contenu des fichiers lus est gardé jusqu'à ce poids : une image
/// ouverte en grand après sa vignette n'est pas relue.
const KEPT_BYTES: usize = 64 * 1024 * 1024;

/// Un fichier choisi sur l'ordinateur, à joindre à un ticket.
#[derive(Debug, Clone)]
pub struct LocalFile {
    pub name: String,
    pub mime: String,
    pub content: Bytes,
}

/// Où en est l'envoi d'un fichier.
#[derive(Debug, Clone, PartialEq)]
pub enum Sending {
    /// En route : la part déjà partie, de 0 à 1.
    Going(f64),
    /// Refusé, avec sa raison. Il reste affiché jusqu'à ce qu'on l'écarte.
    Refused(&'static str),
}

/// Un fichier en cours d'envoi, ou refusé.
#[derive(Debug, Clone)]
pub struct Pending {
    pub key: u32,
    pub name: String,
    pub mime: String,
    pub size: u64,
    pub state: Sending,
    /// Le fichier lui-même, pour montrer une image avant la fin de l'envoi.
    pub content: Option<Bytes>,
}

/// Un type de fichier tel que l'API l'accepte, ou un flux d'octets.
fn clean_mime(mime: &str) -> String {
    let mime = mime.trim().to_ascii_lowercase();
    let token = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "!#$&^_.+-".contains(c))
    };
    match mime.split_once('/') {
        Some((kind, sub)) if token(kind) && token(sub) => mime,
        _ => "application/octet-stream".to_owned(),
    }
}

fn model(attachment: api::Attachment) -> Attachment {
    Attachment {
        id: attachment.id.to_string(),
        ticket: attachment.ticket_id.to_string(),
        name: attachment.file_name,
        mime: attachment.mime_type,
        size: u64::try_from(attachment.size_bytes).unwrap_or_default(),
        created: attachment.created_at,
    }
}

/// Pourquoi l'API n'a pas pris un fichier.
fn refusal(error: &CallError<api::CreateAttachmentApiError>) -> &'static str {
    match error {
        CallError::Api(error) if error.status == 413 => TOO_LARGE,
        CallError::Api(error) if error.status == 422 => EMPTY,
        CallError::Api(error) if error.status < 500 => REFUSED,
        CallError::Api(_) | CallError::Unreachable(_) => UNREACHABLE,
        CallError::Auth(_) => REFUSED,
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Attachments {
        pub session: OnceCell<Session>,
        /// Les fichiers de chaque ticket lu, du plus ancien au plus récent.
        pub files: RefCell<HashMap<String, Vec<Attachment>>>,
        /// Les tickets dont la lecture a échoué.
        pub failed: RefCell<HashSet<String>>,
        pub pending: RefCell<HashMap<String, Vec<Pending>>>,
        pub next_key: Cell<u32>,
        /// Le contenu des derniers fichiers lus, par identifiant.
        pub contents: RefCell<VecDeque<(String, Bytes)>>,
        /// Le dernier fichier retiré : « Annuler » le remet.
        pub removed: RefCell<Option<Attachment>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Attachments {
        const NAME: &'static str = "OverkillAttachments";
        type Type = super::Attachments;
    }

    impl ObjectImpl for Attachments {
        fn signals() -> &'static [Signal] {
            static SIGNALS: OnceLock<Vec<Signal>> = OnceLock::new();
            SIGNALS.get_or_init(|| {
                vec![
                    Signal::builder("changed")
                        .param_types([String::static_type()])
                        .build(),
                ]
            })
        }
    }
}

glib::wrapper! {
    /// Les fichiers joints aux tickets. Les widgets lisent ce qu'il sait
    /// d'un ticket et agissent par ses méthodes.
    pub struct Attachments(ObjectSubclass<imp::Attachments>);
}

impl Attachments {
    pub fn new(session: &Session) -> Self {
        let attachments: Self = glib::Object::new();
        attachments.imp().session.set(session.clone()).ok();
        attachments
    }

    fn session(&self) -> &Session {
        self.imp()
            .session
            .get()
            .expect("le service est créé avec la session")
    }

    /// Les fichiers ou les envois d'un ticket ont changé.
    pub fn connect_changed<F: Fn(&Self, &str) + 'static>(
        &self,
        callback: F,
    ) -> glib::SignalHandlerId {
        self.connect_local("changed", false, move |values| {
            let attachments = values[0].get::<Self>().expect("l'émetteur est le service");
            let ticket = values[1].get::<String>().expect("le ticket est un texte");
            callback(&attachments, &ticket);
            None
        })
    }

    fn changed(&self, ticket: &str) {
        self.emit_by_name::<()>("changed", &[&ticket.to_owned()]);
    }

    /// Les fichiers d'un ticket. `None` tant qu'ils n'ont pas été lus.
    pub fn files(&self, ticket: &str) -> Option<Vec<Attachment>> {
        self.imp().files.borrow().get(ticket).cloned()
    }

    /// La lecture des fichiers de ce ticket a échoué, et rien n'est connu.
    pub fn failed(&self, ticket: &str) -> bool {
        self.imp().failed.borrow().contains(ticket)
    }

    /// Les fichiers en cours d'envoi ou refusés, dans l'ordre de leur ajout.
    pub fn pending(&self, ticket: &str) -> Vec<Pending> {
        self.imp()
            .pending
            .borrow()
            .get(ticket)
            .cloned()
            .unwrap_or_default()
    }

    /// Oublie tout : la session se ferme.
    pub fn forget(&self) {
        let imp = self.imp();
        imp.files.borrow_mut().clear();
        imp.failed.borrow_mut().clear();
        imp.pending.borrow_mut().clear();
        imp.contents.borrow_mut().clear();
        imp.removed.replace(None);
    }

    /// Lit les fichiers d'un ticket. Sans réponse, ceux qui sont déjà connus
    /// restent.
    pub async fn read(&self, ticket: &str) {
        let id = ticket.to_owned();
        let answer = self
            .session()
            .read(move |client| {
                let id = id.clone();
                async move { client.list_attachments(&id).await }
            })
            .await;
        let imp = self.imp();
        match heard(answer) {
            Some(files) => {
                imp.failed.borrow_mut().remove(ticket);
                let files = files.into_iter().map(model).collect();
                imp.files.borrow_mut().insert(ticket.to_owned(), files);
            }
            None if self.files(ticket).is_none() => {
                imp.failed.borrow_mut().insert(ticket.to_owned());
            }
            None => {}
        }
        self.changed(ticket);
    }

    /// Joint un fichier à un ticket. Il se voit tout de suite, avec la part
    /// déjà partie, puis rejoint les fichiers du ticket. Refusé, il reste
    /// avec sa raison. Renvoie vrai si le fichier est joint.
    pub async fn send(&self, ticket: &str, file: LocalFile) -> bool {
        let size = file.content.len() as u64;
        let early = match size {
            0 => Some(EMPTY),
            size if size > MAX_BYTES => Some(TOO_LARGE),
            _ => None,
        };
        let key = self.add_pending(
            ticket,
            &file.name,
            &file.mime,
            size,
            early.map_or(Sending::Going(0.0), Sending::Refused),
            early.is_none().then(|| file.content.clone()),
        );
        let Ok(ticket_id) = uuid::Uuid::parse_str(ticket) else {
            self.set_pending(ticket, key, Sending::Refused(REFUSED));
            return false;
        };
        if early.is_some() {
            return false;
        }

        // Le nombre d'octets partis arrive d'un fil du réseau.
        let (gone, mut progress) = tokio::sync::watch::channel(0_u64);
        let follow = glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = attachments)]
            self,
            #[to_owned]
            ticket,
            async move {
                while progress.changed().await.is_ok() {
                    let part = *progress.borrow_and_update() as f64 / size as f64;
                    attachments.set_pending(&ticket, key, Sending::Going(part.min(SENT_AT_MOST)));
                }
            }
        ));
        let upload = Upload {
            name: file.name,
            mime: clean_mime(&file.mime),
            content: file.content.clone(),
        };
        let answer = self
            .session()
            .upload(
                ticket_id,
                upload,
                Arc::new(move |bytes| {
                    gone.send(bytes).ok();
                }),
            )
            .await;
        follow.abort();

        let imp = self.imp();
        match answer {
            Ok(attachment) => {
                let attachment = model(attachment);
                self.keep(&attachment.id, file.content);
                if let Some(pending) = imp.pending.borrow_mut().get_mut(ticket) {
                    pending.retain(|pending| pending.key != key);
                }
                imp.files
                    .borrow_mut()
                    .entry(ticket.to_owned())
                    .or_default()
                    .push(attachment);
                self.changed(ticket);
                true
            }
            Err(error) => {
                glib::g_warning!("overkill", "pièce jointe : {error:?}");
                self.set_pending(ticket, key, Sending::Refused(refusal(&error)));
                false
            }
        }
    }

    /// Montre un fichier refusé sans l'avoir lu : trop lourd pour être joint.
    pub fn refuse(&self, ticket: &str, name: &str, mime: &str, size: u64, reason: &'static str) {
        self.add_pending(ticket, name, mime, size, Sending::Refused(reason), None);
    }

    /// Écarte un fichier refusé.
    pub fn dismiss(&self, ticket: &str, key: u32) {
        if let Some(pending) = self.imp().pending.borrow_mut().get_mut(ticket) {
            pending.retain(|pending| {
                pending.key != key || !matches!(pending.state, Sending::Refused(_))
            });
        }
        self.changed(ticket);
    }

    fn add_pending(
        &self,
        ticket: &str,
        name: &str,
        mime: &str,
        size: u64,
        state: Sending,
        content: Option<Bytes>,
    ) -> u32 {
        let imp = self.imp();
        let key = imp.next_key.get();
        imp.next_key.set(key + 1);
        imp.pending
            .borrow_mut()
            .entry(ticket.to_owned())
            .or_default()
            .push(Pending {
                key,
                name: name.to_owned(),
                mime: clean_mime(mime),
                size,
                state,
                content,
            });
        self.changed(ticket);
        key
    }

    fn set_pending(&self, ticket: &str, key: u32, state: Sending) {
        let changed = {
            let mut pending = self.imp().pending.borrow_mut();
            let entry = pending
                .get_mut(ticket)
                .and_then(|pending| pending.iter_mut().find(|pending| pending.key == key));
            match entry {
                Some(entry) if entry.state != state => {
                    // Un fichier refusé n'a plus à être gardé en mémoire.
                    if matches!(state, Sending::Refused(_)) {
                        entry.content = None;
                    }
                    entry.state = state;
                    true
                }
                _ => false,
            }
        };
        if changed {
            self.changed(ticket);
        }
    }

    /// Retient le contenu d'un fichier, en écartant les plus anciens.
    fn keep(&self, id: &str, content: Bytes) {
        let mut contents = self.imp().contents.borrow_mut();
        contents.retain(|(kept, _)| kept != id);
        contents.push_back((id.to_owned(), content));
        let weight = |contents: &VecDeque<(String, Bytes)>| {
            contents.iter().map(|(_, bytes)| bytes.len()).sum::<usize>()
        };
        while contents.len() > 1 && weight(&contents) > KEPT_BYTES {
            contents.pop_front();
        }
    }

    /// Le contenu d'un fichier joint, lu une fois.
    pub async fn content(&self, id: &str) -> Option<Bytes> {
        let kept = self
            .imp()
            .contents
            .borrow()
            .iter()
            .find(|(kept, _)| kept == id)
            .map(|(_, bytes)| bytes.clone());
        if kept.is_some() {
            return kept;
        }
        let wanted = id.to_owned();
        // Un peu plus que le plus lourd des fichiers que l'API accepte.
        let limit = MAX_BYTES as usize + 1024 * 1024;
        let answer = self
            .session()
            .read_file(limit, move |client| {
                let wanted = wanted.clone();
                async move { client.get_attachment_content(&wanted).await }
            })
            .await;
        let content = heard(answer)?;
        self.keep(id, content.clone());
        Some(content)
    }

    /// Retire un fichier de son ticket. L'API le garde un temps :
    /// [`Self::restore`] le remet.
    pub async fn remove(&self, attachment: &Attachment) -> bool {
        let id = attachment.id.clone();
        let answer = self
            .session()
            .call(move |client| {
                let id = id.clone();
                async move { client.delete_attachment(&id).await }
            })
            .await;
        if heard(answer).is_none() {
            return false;
        }
        let imp = self.imp();
        if let Some(files) = imp.files.borrow_mut().get_mut(&attachment.ticket) {
            files.retain(|file| file.id != attachment.id);
        }
        imp.removed.replace(Some(attachment.clone()));
        self.changed(&attachment.ticket);
        true
    }

    /// Remet le dernier fichier retiré à sa place.
    pub async fn restore(&self) -> bool {
        let imp = self.imp();
        let Some(removed) = imp.removed.borrow().clone() else {
            return false;
        };
        let id = removed.id.clone();
        let answer = self
            .session()
            .call(move |client| {
                let id = id.clone();
                async move { client.restore_attachment(&id).await }
            })
            .await;
        let Some(restored) = heard(answer) else {
            return false;
        };
        imp.removed.replace(None);
        let restored = model(restored);
        let ticket = restored.ticket.clone();
        {
            let mut files = imp.files.borrow_mut();
            let files = files.entry(ticket.clone()).or_default();
            files.retain(|file| file.id != restored.id);
            files.push(restored);
            files.sort_by(|a, b| (a.created, &a.id).cmp(&(b.created, &b.id)));
        }
        self.changed(&ticket);
        true
    }
}

#[cfg(test)]
pub mod tests {
    use std::rc::Rc;

    use serde_json::{Value, json};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::id;
    use crate::services::runtime;
    use crate::services::session::tests::{MemoryStore, on_main_loop, server, session};

    /// L'identifiant de la pièce jointe numéro `n` de ces tests.
    pub fn file_id(n: u32) -> String {
        format!("00000000-0000-4000-8000-0000000f{n:04}")
    }

    /// Une pièce jointe du ticket 1, telle que l'API l'envoie.
    pub fn file(n: u32, name: &str, mime: &str, size: u64) -> Value {
        json!({
            "id": file_id(n),
            "ticketId": id(1),
            "fileName": name,
            "mimeType": mime,
            "sizeBytes": size,
            "createdAt": format!("2026-12-{:02}T10:00:00.000Z", n),
        })
    }

    /// Un PNG d'un pixel.
    pub const PIXEL: &[u8] = &[
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xa8,
        0x89, 0xf9, 0xff, 0x1f, 0x00, 0x06, 0x06, 0x02, 0xd7, 0xf9, 0x6f, 0xd1, 0x02, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    /// Le faux serveur des pièces jointes du ticket 1 : deux fichiers, un
    /// envoi accepté, un retrait et une restauration.
    pub async fn mount_files(api: &MockServer) {
        Mock::given(method("GET"))
            .and(path(format!("/v1/tickets/{}/attachments", id(1))))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                file(1, "maquette.png", "image/png", 248 * 1024),
                file(2, "notes.pdf", "application/pdf", 84 * 1024),
            ])))
            .mount(api)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/tickets/{}/attachments", id(1))))
            .respond_with(ResponseTemplate::new(201).set_body_json(file(
                3,
                "croquis.png",
                "image/png",
                PIXEL.len() as u64,
            )))
            .mount(api)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/v1/attachments/{}/content", file_id(1))))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("content-type", "image/png")
                    .set_body_bytes(PIXEL),
            )
            .mount(api)
            .await;
        Mock::given(method("DELETE"))
            .and(path(format!("/v1/attachments/{}", file_id(1))))
            .respond_with(ResponseTemplate::new(204))
            .mount(api)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/attachments/{}/restore", file_id(1))))
            .respond_with(ResponseTemplate::new(200).set_body_json(file(
                1,
                "maquette.png",
                "image/png",
                248 * 1024,
            )))
            .mount(api)
            .await;
    }

    async fn attachments(api: &MockServer) -> Attachments {
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        Attachments::new(&session)
    }

    fn names(attachments: &Attachments) -> Vec<String> {
        attachments
            .files(&id(1))
            .unwrap_or_default()
            .into_iter()
            .map(|file| file.name)
            .collect()
    }

    fn pixel(name: &str) -> LocalFile {
        LocalFile {
            name: name.to_owned(),
            mime: "image/png".to_owned(),
            content: Bytes::from_static(PIXEL),
        }
    }

    #[test]
    fn the_files_of_a_ticket_are_read_once_asked() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_files(&api).await;
            api
        });
        on_main_loop(|| async {
            let attachments = attachments(&api).await;
            assert_eq!(attachments.files(&id(1)), None);
            let told = Rc::new(RefCell::new(Vec::new()));
            attachments.connect_changed({
                let told = told.clone();
                move |_, ticket| told.borrow_mut().push(ticket.to_owned())
            });

            attachments.read(&id(1)).await;
            assert_eq!(names(&attachments), ["maquette.png", "notes.pdf"]);
            assert_eq!(*told.borrow(), [id(1)]);
            let first = &attachments.files(&id(1)).unwrap()[0];
            assert_eq!((first.size, first.is_image()), (248 * 1024, true));

            // Un ticket que le serveur ne connaît pas : rien n'est su de lui.
            attachments.read(&id(9)).await;
            assert_eq!(attachments.files(&id(9)), None);
            assert!(attachments.failed(&id(9)));
            assert!(!attachments.failed(&id(1)));
        });
    }

    #[test]
    fn a_sent_file_joins_the_files_of_its_ticket() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_files(&api).await;
            api
        });
        on_main_loop(|| async {
            let attachments = attachments(&api).await;
            attachments.read(&id(1)).await;
            // L'envoi se voit dès son départ, puis à chaque morceau parti.
            let seen = Rc::new(RefCell::new(Vec::new()));
            attachments.connect_changed({
                let seen = seen.clone();
                move |attachments, ticket| {
                    let states = attachments.pending(ticket).into_iter().map(|p| p.state);
                    seen.borrow_mut().extend(states);
                }
            });

            assert!(attachments.send(&id(1), pixel("croquis.png")).await);
            assert_eq!(seen.borrow().first(), Some(&Sending::Going(0.0)));
            assert_eq!(
                names(&attachments),
                ["maquette.png", "notes.pdf", "croquis.png"]
            );
            assert!(attachments.pending(&id(1)).is_empty());

            // Le fichier est parti en multipart, avec son nom et son type.
            let requests = api.received_requests().await.unwrap();
            let sent = requests
                .iter()
                .find(|request| {
                    request.method.as_str() == "POST"
                        && request.url.path().ends_with("/attachments")
                })
                .unwrap();
            let body = String::from_utf8_lossy(&sent.body);
            assert!(body.contains(r#"name="file"; filename="croquis.png""#));
            assert!(body.to_lowercase().contains("content-type: image/png"));
            let kind = sent.headers.get("content-type").unwrap().to_str().unwrap();
            assert!(kind.starts_with("multipart/form-data; boundary="));

            // Son contenu est déjà connu : il n'est pas relu pour sa vignette.
            let content = attachments.content(&file_id(3)).await;
            assert_eq!(content.as_deref(), Some(PIXEL));
        });
    }

    #[test]
    fn a_refused_file_stays_with_its_reason_until_dismissed() {
        let api = runtime::block_on(async {
            let api = server().await;
            Mock::given(method("POST"))
                .and(path(format!("/v1/tickets/{}/attachments", id(1))))
                .respond_with(ResponseTemplate::new(413).set_body_json(json!({
                    "error": { "code": "ATTACHMENT_TOO_LARGE", "message": "Fichier trop lourd" }
                })))
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let attachments = attachments(&api).await;
            let reasons = |attachments: &Attachments| -> Vec<(String, Sending)> {
                attachments
                    .pending(&id(1))
                    .into_iter()
                    .map(|pending| (pending.name, pending.state))
                    .collect()
            };

            // Vide : il ne part même pas.
            let empty = LocalFile {
                content: Bytes::new(),
                ..pixel("vide.txt")
            };
            assert!(!attachments.send(&id(1), empty).await);
            // Trop lourd pour l'API, qui le dit.
            assert!(!attachments.send(&id(1), pixel("lourd.png")).await);
            // Trop lourd pour être lu : refusé sur son seul poids.
            attachments.refuse(&id(1), "film.mkv", "video/x-matroska", 3 << 30, TOO_LARGE);
            assert_eq!(
                reasons(&attachments),
                [
                    ("vide.txt".to_owned(), Sending::Refused(EMPTY)),
                    ("lourd.png".to_owned(), Sending::Refused(TOO_LARGE)),
                    ("film.mkv".to_owned(), Sending::Refused(TOO_LARGE)),
                ]
            );
            // Seul le deuxième est parti.
            let sent = api.received_requests().await.unwrap();
            let sent = sent
                .iter()
                .filter(|request| request.url.path().ends_with("/attachments"));
            assert_eq!(sent.count(), 1);

            let key = attachments.pending(&id(1))[1].key;
            attachments.dismiss(&id(1), key);
            assert_eq!(reasons(&attachments).len(), 2);
            assert!(attachments.files(&id(1)).is_none());
        });
    }

    #[test]
    fn a_removed_file_comes_back_at_its_place() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_files(&api).await;
            api
        });
        on_main_loop(|| async {
            let attachments = attachments(&api).await;
            attachments.read(&id(1)).await;
            let first = attachments.files(&id(1)).unwrap()[0].clone();

            // Rien à remettre tant que rien n'est retiré.
            assert!(!attachments.restore().await);
            assert!(attachments.remove(&first).await);
            assert_eq!(names(&attachments), ["notes.pdf"]);

            assert!(attachments.restore().await);
            assert_eq!(names(&attachments), ["maquette.png", "notes.pdf"]);
            // Il n'est remis qu'une fois.
            assert!(!attachments.restore().await);

            // Un retrait que l'API refuse laisse le fichier.
            let second = attachments.files(&id(1)).unwrap()[1].clone();
            assert!(!attachments.remove(&second).await);
            assert_eq!(names(&attachments), ["maquette.png", "notes.pdf"]);
        });
    }

    #[test]
    fn the_content_of_a_file_is_read_once() {
        let api = runtime::block_on(async {
            let api = server().await;
            mount_files(&api).await;
            api
        });
        on_main_loop(|| async {
            let attachments = attachments(&api).await;
            let content = attachments.content(&file_id(1)).await;
            assert_eq!(content.as_deref(), Some(PIXEL));
            attachments.content(&file_id(1)).await;
            let reads = api
                .received_requests()
                .await
                .unwrap()
                .iter()
                .filter(|request| request.url.path().ends_with("/content"))
                .count();
            assert_eq!(reads, 1);
            // Un fichier que le serveur n'a pas.
            assert_eq!(attachments.content(&file_id(2)).await, None);
        });
    }

    #[test]
    fn an_odd_type_becomes_a_stream_of_bytes() {
        assert_eq!(clean_mime("Image/PNG"), "image/png");
        assert_eq!(clean_mime("image/svg+xml"), "image/svg+xml");
        assert_eq!(
            clean_mime("text/plain; charset=utf-8"),
            "application/octet-stream"
        );
        assert_eq!(clean_mime(""), "application/octet-stream");
        assert_eq!(clean_mime("pas un type"), "application/octet-stream");
    }
}
