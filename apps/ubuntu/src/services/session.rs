//! La session du propriétaire, telle que l'interface la voit : un objet dont
//! les propriétés changent quand la connexion change. Les widgets s'y lient,
//! et les services de données passent par [`Session::call`] pour appeler l'API.

use std::cell::{Cell, OnceCell, RefCell};
use std::sync::Arc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::auth::{Auth, AuthError, CallError, Restored, Sent, Upload};
use super::google::{Attempt, Endpoints, GoogleError};
use super::link::{Link, Outcome};
use super::runtime;
use super::token_store::{Keyring, Store};
use crate::api::{self, ApiOpError, HttpClient};
use crate::config::{self, GoogleClient};

/// Pendant une coupure, l'app réessaie après 5, 10 puis 20 secondes, puis
/// toutes les 30 secondes.
const RETRY_SECONDS: [u32; 4] = [5, 10, 20, 30];

/// Le temps qu'un essai demandé se voit, au moins.
const RETRY_SHOWN: Duration = Duration::from_millis(600);

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum)]
#[enum_type(name = "OverkillSessionState")]
pub enum SessionState {
    /// Au démarrage, tant que la session enregistrée n'a pas été vérifiée. Si
    /// `failure` est renseignée, la vérification a échoué et peut être relancée.
    #[default]
    Unknown,
    SignedOut,
    SignedIn,
}

/// Pourquoi la dernière tentative a échoué. L'interface choisit le texte
/// (`docs/connexion.md`) ; la cause technique part dans le journal.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum)]
#[enum_type(name = "OverkillSessionFailure")]
pub enum SessionFailure {
    #[default]
    None,
    /// La session a expiré ou a été révoquée.
    Expired,
    /// L'API refuse ce compte Google.
    Forbidden,
    /// Google n'a pas confirmé la connexion : refus, délai dépassé, réponse inattendue.
    Interrupted,
    /// L'API ne répond pas.
    Unreachable,
    /// Le trousseau du système est indisponible.
    Keyring,
    /// L'app a été compilée sans client Google.
    Unconfigured,
    /// Le navigateur n'a pas pu être ouvert.
    NoBrowser,
    /// L'API a refusé la demande pour une autre raison.
    Rejected,
}

impl From<&AuthError> for SessionFailure {
    fn from(error: &AuthError) -> Self {
        match error {
            AuthError::Unreachable(_) => Self::Unreachable,
            AuthError::SignedOut => Self::Expired,
            AuthError::Forbidden => Self::Forbidden,
            AuthError::Rejected(_) => Self::Rejected,
            AuthError::Store(_) => Self::Keyring,
        }
    }
}

impl From<&GoogleError> for SessionFailure {
    fn from(_: &GoogleError) -> Self {
        Self::Interrupted
    }
}

/// Ouvre une adresse dans le navigateur.
pub(crate) type Browser = Box<dyn Fn(&str)>;

/// Ce dont la session a besoin pour parler à l'extérieur.
struct Backend {
    auth: Arc<Auth<Store>>,
    google: Option<GoogleClient>,
    endpoints: Endpoints,
    /// Remplace l'ouverture du navigateur dans les tests.
    browser: Option<Browser>,
}

/// La connexion en cours dans le navigateur.
struct Ongoing {
    task: tokio::task::AbortHandle,
    /// La page Google de cette tentative, pour la rouvrir.
    url: String,
}

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Session)]
    pub struct Session {
        #[property(get, builder(SessionState::default()))]
        pub(super) state: Cell<SessionState>,
        /// Vrai pendant que l'utilisateur se connecte dans le navigateur.
        #[property(get)]
        pub(super) signing_in: Cell<bool>,
        /// L'email du compte connecté, dès que l'API l'a confirmé.
        #[property(get, nullable)]
        pub(super) email: RefCell<Option<String>>,
        /// Le nom du compte, si l'API l'a gardé à la connexion.
        #[property(get, nullable)]
        pub(super) name: RefCell<Option<String>>,
        /// Le dernier échec. Effacé à la tentative suivante.
        #[property(get, builder(SessionFailure::default()))]
        pub(super) failure: Cell<SessionFailure>,

        pub(super) backend: OnceCell<Backend>,
        pub(super) ongoing: RefCell<Option<Ongoing>>,
        pub(super) link: Link,
        /// L'app réessaie d'elle-même pendant une coupure.
        pub(super) watching: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Session {
        const NAME: &'static str = "OverkillSession";
        type Type = super::Session;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Session {}
}

glib::wrapper! {
    pub struct Session(ObjectSubclass<imp::Session>);
}

impl Session {
    /// La session de l'app : l'API et le client Google de la configuration,
    /// le trousseau du système.
    pub fn new() -> Self {
        let api_url = config::api_url();
        #[cfg(debug_assertions)]
        let store = development_store().unwrap_or_else(|| Store::Keyring(Keyring::new(&api_url)));
        #[cfg(not(debug_assertions))]
        let store = Store::Keyring(Keyring::new(&api_url));
        Self::with_backend(Backend {
            auth: Arc::new(Auth::new(api_url, store)),
            google: config::google_client(),
            endpoints: Endpoints::default(),
            browser: None,
        })
    }

    fn with_backend(backend: Backend) -> Self {
        let session: Self = glib::Object::new();
        session.imp().backend.set(backend).ok();
        // Pendant une coupure, l'app réessaie d'elle-même.
        session.link().connect_offline_notify(glib::clone!(
            #[weak]
            session,
            move |_| session.watch_link()
        ));
        session
    }

    /// L'état du lien avec le serveur, tenu à jour par chaque appel.
    pub fn link(&self) -> &Link {
        &self.imp().link
    }

    fn backend(&self) -> &Backend {
        self.imp()
            .backend
            .get()
            .expect("la session est créée avec ses dépendances")
    }

    /// Reprend la session du lancement précédent. À appeler au démarrage, et
    /// pour réessayer quand la vérification a échoué.
    pub async fn restore(&self) {
        if self.state() != SessionState::Unknown {
            return;
        }
        self.set_failure(SessionFailure::None);

        let auth = self.backend().auth.clone();
        match runtime::run(async move { auth.restore().await }).await {
            Ok(Restored::Resumed) => {
                self.set_state(SessionState::SignedIn);
                self.fetch_email().await;
            }
            Ok(Restored::Nothing) => self.set_state(SessionState::SignedOut),
            Ok(Restored::Expired) => {
                let _together = self.freeze_notify();
                self.set_state(SessionState::SignedOut);
                self.set_failure(SessionFailure::Expired);
            }
            Err(error) => self.set_failure(failure(&error)),
        }
    }

    /// Ouvre la connexion Google dans le navigateur et attend son retour.
    pub async fn sign_in(&self) {
        if self.signing_in() || self.state() == SessionState::SignedIn {
            return;
        }
        self.set_failure(SessionFailure::None);
        let backend = self.backend();
        let Some(client) = backend.google else {
            self.set_failure(SessionFailure::Unconfigured);
            return;
        };

        self.set_signing_in(true);
        let endpoints = backend.endpoints.clone();
        let attempt = match runtime::run(Attempt::begin(client, endpoints)).await {
            Ok(attempt) => attempt,
            Err(error) => {
                self.set_signing_in(false);
                self.set_failure(failure(&error));
                return;
            }
        };
        let url = attempt.authorization_url();

        let auth = backend.auth.clone();
        let device_name = glib::host_name().to_string();
        let task = runtime::spawn(async move {
            let (id_token, tab) = attempt
                .finish(auth.http())
                .await
                .map_err(|error| failure(&error))?;
            let result = auth.sign_in(id_token, Some(device_name)).await;
            // L'onglet n'annonce la réussite qu'une fois le compte accepté par l'API.
            tab.close(result.is_ok()).await;
            result.map_err(|error| failure(&error))
        });
        self.imp().ongoing.replace(Some(Ongoing {
            task: task.abort_handle(),
            url: url.clone(),
        }));
        self.open_browser(&url);

        let outcome = task.await;
        self.imp().ongoing.take();
        let signed_in = {
            // Un observateur ne voit jamais « plus en cours » sans l'issue.
            let _together = self.freeze_notify();
            self.set_signing_in(false);
            match outcome {
                Ok(Ok(())) => self.set_state(SessionState::SignedIn),
                Ok(Err(failure)) => self.set_failure(failure),
                // Abandonnée par `cancel_sign_in`.
                Err(_) => {}
            }
            self.state() == SessionState::SignedIn
        };
        if signed_in {
            self.fetch_email().await;
        }
    }

    /// Rouvre la page Google de la connexion en cours.
    pub fn reopen_browser(&self) {
        let url = self
            .imp()
            .ongoing
            .borrow()
            .as_ref()
            .map(|ongoing| ongoing.url.clone());
        if let Some(url) = url {
            self.open_browser(&url);
        }
    }

    /// Abandonne la connexion en cours dans le navigateur.
    pub fn cancel_sign_in(&self) {
        if let Some(ongoing) = self.imp().ongoing.take() {
            ongoing.task.abort();
        }
    }

    /// Efface le dernier échec. Si c'est la vérification du démarrage qui a
    /// échoué, la session passe à « déconnecté » sans oublier ce qui est
    /// enregistré : le prochain lancement réessaiera.
    pub fn dismiss_failure(&self) {
        let _together = self.freeze_notify();
        self.set_failure(SessionFailure::None);
        if self.state() == SessionState::Unknown {
            self.set_state(SessionState::SignedOut);
        }
    }

    /// Révoque la session et l'oublie sur cet appareil.
    pub async fn sign_out(&self) {
        self.cancel_sign_in();
        self.set_failure(SessionFailure::None);
        let auth = self.backend().auth.clone();
        let result = runtime::run(async move { auth.sign_out().await }).await;
        let _together = self.freeze_notify();
        self.leave();
        if let Err(error) = result {
            self.set_failure(failure(&error));
        }
    }

    /// Fait un appel authentifié à l'API, hors du fil de l'interface. Si la
    /// session n'est plus valable, elle passe à « déconnecté ». Le lien avec
    /// le serveur apprend comment l'appel s'est terminé.
    pub async fn call<T, E, F, Fut>(&self, request: F) -> Result<T, CallError<E>>
    where
        T: Send + 'static,
        E: std::fmt::Debug + Send + 'static,
        F: Fn(HttpClient) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<T, ApiOpError<E>>> + Send,
    {
        self.call_as(request, false).await
    }

    /// Le même, pour une lecture : rien ne change sur le serveur. Le lien ne
    /// la compte pas comme une action.
    pub async fn read<T, E, F, Fut>(&self, request: F) -> Result<T, CallError<E>>
    where
        T: Send + 'static,
        E: std::fmt::Debug + Send + 'static,
        F: Fn(HttpClient) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<T, ApiOpError<E>>> + Send,
    {
        self.call_as(request, true).await
    }

    async fn call_as<T, E, F, Fut>(&self, request: F, quiet: bool) -> Result<T, CallError<E>>
    where
        T: Send + 'static,
        E: std::fmt::Debug + Send + 'static,
        F: Fn(HttpClient) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<T, ApiOpError<E>>> + Send,
    {
        let link = self.link().clone();
        link.begin(quiet);
        let auth = self.backend().auth.clone();
        let result = runtime::run(async move { auth.call(request).await }).await;
        self.heard(&result);
        result
    }

    /// Lit un fichier de l'API : une lecture qui peut être longue et lourde.
    /// `limit` borne le poids de la réponse.
    pub async fn read_file<T, E, F, Fut>(&self, limit: usize, request: F) -> Result<T, CallError<E>>
    where
        T: Send + 'static,
        E: std::fmt::Debug + Send + 'static,
        F: Fn(HttpClient) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<T, ApiOpError<E>>> + Send,
    {
        self.link().begin(true);
        let auth = self.backend().auth.clone();
        let result = runtime::run(async move {
            auth.call_file(|client| request(client.with_max_response_body_bytes(limit)))
                .await
        })
        .await;
        self.heard(&result);
        result
    }

    /// Joint un fichier à un ticket. `sent` reçoit le nombre d'octets partis,
    /// sur un fil du réseau : il ne touche à aucun widget.
    #[allow(clippy::result_large_err)]
    pub async fn upload(
        &self,
        ticket_id: uuid::Uuid,
        file: Upload,
        sent: Sent,
    ) -> Result<api::Attachment, CallError<api::CreateAttachmentApiError>> {
        self.link().begin(false);
        let auth = self.backend().auth.clone();
        let result = runtime::run(async move { auth.upload(ticket_id, &file, sent).await }).await;
        self.heard(&result);
        result
    }

    /// Ce qui suit tout appel authentifié : le lien apprend comment il s'est
    /// terminé, et une session qui n'est plus valable se ferme.
    fn heard<T, E: std::fmt::Debug>(&self, result: &Result<T, CallError<E>>) {
        self.link().end(outcome(result));
        if matches!(result, Err(CallError::Auth(AuthError::SignedOut))) {
            let _together = self.freeze_notify();
            self.leave();
            self.set_failure(SessionFailure::Expired);
        }
    }

    /// Demande au serveur s'il répond de nouveau : « Réessayer », pendant une
    /// coupure. L'essai se voit au moins [`RETRY_SHOWN`], même si le refus
    /// est immédiat. Si le serveur répond, le lien le signale (`restored`).
    pub async fn retry(&self) -> bool {
        let link = self.link().clone();
        if link.retrying() {
            return !link.offline();
        }
        link.set_retrying(true);
        let shown = glib::timeout_future(RETRY_SHOWN);
        self.probe().await;
        shown.await;
        link.set_retrying(false);
        !link.offline()
    }

    /// Un appel sans effet, pour savoir si le serveur répond.
    async fn probe(&self) {
        let _ = self
            .read(|client| async move { client.get_me().await })
            .await;
    }

    /// Réessaie tant que le serveur ne répond pas, de moins en moins souvent.
    fn watch_link(&self) {
        if !self.link().offline() || self.imp().watching.replace(true) {
            return;
        }
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = session)]
            self,
            async move {
                let mut tries = 0;
                while session.link().offline() {
                    let wait = RETRY_SECONDS[tries.min(RETRY_SECONDS.len() - 1)];
                    tries += 1;
                    glib::timeout_future_seconds(wait).await;
                    // Un essai demandé entre-temps suffit.
                    if session.link().offline() && !session.link().retrying() {
                        session.probe().await;
                    }
                }
                session.imp().watching.set(false);
            }
        ));
    }

    /// Demande à l'API l'email et le nom du compte connecté.
    async fn fetch_email(&self) {
        // Sans réponse, ils restent vides : la session, elle, est valable.
        if let Ok(me) = self
            .read(|client| async move { client.get_me().await })
            .await
        {
            self.set_name(me.name.as_deref());
            self.set_email(Some(&me.email));
        }
    }

    fn leave(&self) {
        self.link().reset();
        self.set_name(None);
        self.set_email(None);
        self.set_state(SessionState::SignedOut);
    }

    fn open_browser(&self, url: &str) {
        if let Some(browser) = &self.backend().browser {
            return browser(url);
        }
        gtk::UriLauncher::new(url).launch(
            gtk::Window::NONE,
            gio::Cancellable::NONE,
            glib::clone!(
                #[weak(rename_to = session)]
                self,
                move |result| {
                    if let Err(error) = result {
                        glib::g_warning!("overkill", "navigateur : {error}");
                        session.cancel_sign_in();
                        session.set_failure(SessionFailure::NoBrowser);
                    }
                }
            ),
        );
    }

    fn set_state(&self, state: SessionState) {
        if self.imp().state.replace(state) != state {
            self.notify_state();
        }
    }

    fn set_signing_in(&self, signing_in: bool) {
        if self.imp().signing_in.replace(signing_in) != signing_in {
            self.notify_signing_in();
        }
    }

    fn set_email(&self, email: Option<&str>) {
        let email = email.map(str::to_owned);
        if self.imp().email.replace(email.clone()) != email {
            self.notify_email();
        }
    }

    fn set_name(&self, name: Option<&str>) {
        let name = name.map(str::to_owned);
        if self.imp().name.replace(name.clone()) != name {
            self.notify_name();
        }
    }

    fn set_failure(&self, failure: SessionFailure) {
        if self.imp().failure.replace(failure) != failure {
            self.notify_failure();
        }
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

/// En développement, deux variables tiennent la session à l'écart du
/// trousseau : elle vit alors en mémoire, le temps de ce lancement.
///
/// - `OVERKILL_REFRESH_TOKEN` : part de ce jeton de renouvellement.
/// - `OVERKILL_SCREENSHOT` : une capture tourne à côté de l'app déjà ouverte.
///   Si elle partageait son trousseau, elle renouvellerait son jeton et la
///   déconnecterait.
#[cfg(debug_assertions)]
fn development_store() -> Option<Store> {
    use super::token_store::MemoryStore;

    if let Ok(refresh_token) = std::env::var("OVERKILL_REFRESH_TOKEN") {
        return Some(Store::Memory(MemoryStore::holding(&refresh_token)));
    }
    std::env::var_os("OVERKILL_SCREENSHOT").map(|_| Store::Memory(MemoryStore::default()))
}

/// Ce qu'un appel apprend au lien avec le serveur.
fn outcome<T, E: std::fmt::Debug>(result: &Result<T, CallError<E>>) -> Outcome {
    match result {
        Ok(_) => Outcome::Answered,
        Err(CallError::Unreachable(error)) if error.is_retryable() => Outcome::Unreachable,
        Err(CallError::Auth(AuthError::Unreachable(_))) => Outcome::Unreachable,
        Err(CallError::Api(error)) if error.status < 500 => Outcome::Refused,
        Err(CallError::Auth(
            AuthError::SignedOut | AuthError::Forbidden | AuthError::Rejected(..=499),
        )) => Outcome::Refused,
        // Une panne du serveur, ou une réponse que l'app n'a pas su lire.
        Err(_) => Outcome::Broken,
    }
}

/// Journalise la cause d'un échec et rend son type.
fn failure<E>(error: &E) -> SessionFailure
where
    E: std::fmt::Debug,
    for<'a> SessionFailure: From<&'a E>,
{
    glib::g_warning!("overkill", "session : {error:?}");
    error.into()
}

#[cfg(test)]
pub mod tests {
    use std::time::Duration;

    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::token_store::TokenStore;
    pub use crate::services::token_store::tests::MemoryStore;

    const CLIENT: GoogleClient = GoogleClient {
        id: "client-de-test",
        secret: None,
    };

    /// Fait tourner un test sur une boucle GLib, comme le fil de l'interface.
    pub fn on_main_loop<F: Future>(test: impl FnOnce() -> F) -> F::Output {
        let context = glib::MainContext::new();
        let _tokio = runtime::enter();
        context
            .with_thread_default(|| context.block_on(test()))
            .expect("la boucle est libre")
    }

    /// Prépare un test de widget : attend `future` sur un autre fil. Un faux
    /// serveur ne démarre pas, et ne s'arrête pas, depuis une boucle GLib.
    pub fn prepare<F>(future: F) -> F::Output
    where
        F: Future + Send,
        F::Output: Send,
    {
        std::thread::scope(|scope| scope.spawn(|| runtime::block_on(future)).join())
            .expect("la préparation du test aboutit")
    }

    /// Fait tourner un test de widget sur la boucle GLib par défaut, celle de GTK.
    pub fn on_gtk_loop<F: Future>(test: F) -> F::Output {
        let _tokio = runtime::enter();
        glib::MainContext::default().block_on(test)
    }

    /// Un faux serveur qui tient les rôles de l'API et de Google.
    pub async fn server() -> MockServer {
        serving(MockServer::start().await).await
    }

    /// Le même, à lui seul : [`stop`] l'arrête vraiment, et les appels
    /// suivants restent sans réponse. Celui de [`server`] retourne à une
    /// réserve et continue de répondre.
    pub async fn lone_server() -> MockServer {
        serving(MockServer::builder().start().await).await
    }

    /// Arrête un serveur de [`lone_server`], hors de la boucle GLib.
    pub fn stop(server: MockServer) {
        std::thread::spawn(move || drop(server))
            .join()
            .expect("le faux serveur s'arrête");
    }

    async fn serving(server: MockServer) -> MockServer {
        let tokens = crate::services::auth::tests::tokens("acces", "renouv-2", 900);
        for (route, status, body) in [
            ("/token", 200, json!({ "id_token": "id-token" })),
            ("/v1/auth/google/token", 201, tokens.clone()),
            ("/v1/auth/refresh", 200, tokens),
        ] {
            Mock::given(method("POST"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(status).set_body_json(body))
                .mount(&server)
                .await;
        }
        Mock::given(method("POST"))
            .and(path("/v1/auth/logout"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/v1/auth/me"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "email": "proprietaire@example.com",
                "name": "Ada",
                "sessionId": "3f2b1c9e-8a4d-4e6f-9b1a-2c3d4e5f6a7b",
            })))
            .mount(&server)
            .await;
        server
    }

    pub fn session(api_url: String, store: MemoryStore, browser: Option<Browser>) -> Session {
        Session::with_backend(Backend {
            endpoints: Endpoints {
                authorization: format!("{api_url}/auth"),
                token: format!("{api_url}/token"),
            },
            auth: Arc::new(Auth::new(api_url, Store::Memory(store))),
            google: Some(CLIENT),
            browser,
        })
    }

    /// Un navigateur où l'utilisateur accepte aussitôt : il appelle l'adresse
    /// de retour avec le `state` de la demande.
    pub fn consenting_browser() -> Option<Browser> {
        Some(Box::new(|authorization_url| {
            let url = url::Url::parse(authorization_url).unwrap();
            let param = |name: &str| {
                url.query_pairs()
                    .find(|(key, _)| key == name)
                    .map(|(_, value)| value.into_owned())
                    .unwrap()
            };
            let callback = format!(
                "{}/?state={}&code=un-code",
                param("redirect_uri"),
                param("state")
            );
            runtime::spawn(async move { reqwest::get(callback).await });
        }))
    }

    async fn stored(session: &Session) -> Option<String> {
        session.backend().auth.store().load().await.unwrap()
    }

    #[test]
    fn starts_unknown_then_signed_out_without_a_stored_session() {
        let api = runtime::block_on(server());
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::default(), None);
            assert_eq!(session.state(), SessionState::Unknown);

            session.restore().await;
            assert_eq!(session.state(), SessionState::SignedOut);
            assert_eq!(session.failure(), SessionFailure::None);
        });
    }

    #[test]
    fn restores_a_stored_session_and_learns_the_email() {
        let api = runtime::block_on(server());
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);

            session.restore().await;
            assert_eq!(session.state(), SessionState::SignedIn);
            assert_eq!(session.email().as_deref(), Some("proprietaire@example.com"));
            assert_eq!(session.name().as_deref(), Some("Ada"));
            assert_eq!(stored(&session).await.as_deref(), Some("renouv-2"));
        });
    }

    #[test]
    fn stays_unknown_with_an_error_when_the_api_is_down_and_can_retry() {
        on_main_loop(|| async {
            let session = session(
                "http://127.0.0.1:9".to_owned(),
                MemoryStore::holding("renouv-1"),
                None,
            );

            session.restore().await;
            assert_eq!(session.state(), SessionState::Unknown);
            assert_eq!(session.failure(), SessionFailure::Unreachable);
            assert_eq!(stored(&session).await.as_deref(), Some("renouv-1"));

            // Un nouvel essai est possible tant que l'état reste inconnu.
            session.restore().await;
            assert_eq!(session.state(), SessionState::Unknown);
            assert_eq!(session.failure(), SessionFailure::Unreachable);

            // Abandonner mène à la connexion, sans oublier la session enregistrée.
            session.dismiss_failure();
            assert_eq!(session.state(), SessionState::SignedOut);
            assert_eq!(session.failure(), SessionFailure::None);
            assert_eq!(stored(&session).await.as_deref(), Some("renouv-1"));
        });
    }

    #[test]
    fn the_link_learns_from_each_call() {
        let api = runtime::block_on(lone_server());
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let link = session.link().clone();
            assert!(!link.offline() && link.read_at().is_some());

            // Le serveur s'arrête : l'appel suivant reste sans réponse.
            stop(api);
            let me = session
                .call(|client| async move { client.get_me().await })
                .await;
            assert!(me.is_err());
            assert!(link.offline());
            assert!(link.refused());
            assert_eq!(session.state(), SessionState::SignedIn);

            // « Réessayer » se voit le temps de l'essai, et n'y change rien.
            let retry = glib::spawn_future_local({
                let session = session.clone();
                async move { session.retry().await }
            });
            glib::timeout_future(Duration::from_millis(50)).await;
            assert!(link.retrying());
            assert_eq!(link.state(), crate::services::link::LinkState::Syncing);
            assert!(!retry.await.expect("l'essai se termine"));
            assert!(!link.retrying() && link.offline());
        });
    }

    #[test]
    fn signs_in_through_the_browser() {
        let api = runtime::block_on(server());
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::default(), consenting_browser());
            session.restore().await;

            let seen = std::rc::Rc::new(RefCell::new(Vec::new()));
            session.connect_signing_in_notify({
                let seen = seen.clone();
                move |session| seen.borrow_mut().push(session.signing_in())
            });

            session.sign_in().await;
            assert_eq!(session.state(), SessionState::SignedIn);
            assert_eq!(session.email().as_deref(), Some("proprietaire@example.com"));
            assert_eq!(session.failure(), SessionFailure::None);
            assert_eq!(*seen.borrow(), [true, false]);
            assert_eq!(stored(&session).await.as_deref(), Some("renouv-2"));
        });
    }

    #[test]
    fn reports_an_account_the_api_refuses() {
        let api = runtime::block_on(async {
            let api = MockServer::start().await;
            Mock::given(method("POST"))
                .and(path("/token"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_json(json!({ "id_token": "id-token" })),
                )
                .mount(&api)
                .await;
            Mock::given(method("POST"))
                .and(path("/v1/auth/google/token"))
                .respond_with(ResponseTemplate::new(403).set_body_json(
                    json!({ "error": { "code": "forbidden", "message": "Compte non autorisé" } }),
                ))
                .mount(&api)
                .await;
            api
        });
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::default(), consenting_browser());
            session.restore().await;

            session.sign_in().await;
            assert_eq!(session.state(), SessionState::SignedOut);
            assert!(!session.signing_in());
            assert_eq!(session.failure(), SessionFailure::Forbidden);
        });
    }

    #[test]
    fn a_sign_in_can_be_cancelled() {
        let api = runtime::block_on(server());
        on_main_loop(|| async {
            // Un navigateur que l'utilisateur referme sans répondre.
            let session = session(api.uri(), MemoryStore::default(), Some(Box::new(|_| {})));
            session.restore().await;

            glib::spawn_future_local({
                let session = session.clone();
                async move {
                    glib::timeout_future(Duration::from_millis(50)).await;
                    assert!(session.signing_in());
                    session.cancel_sign_in();
                }
            });
            session.sign_in().await;

            assert_eq!(session.state(), SessionState::SignedOut);
            assert!(!session.signing_in());
            assert_eq!(session.failure(), SessionFailure::None);
        });
    }

    #[test]
    fn signing_in_without_a_google_client_explains_why() {
        let api = runtime::block_on(server());
        on_main_loop(|| async {
            let session = Session::with_backend(Backend {
                auth: Arc::new(Auth::new(api.uri(), Store::Memory(MemoryStore::default()))),
                google: None,
                endpoints: Endpoints::default(),
                browser: None,
            });
            session.restore().await;

            session.sign_in().await;
            assert_eq!(session.failure(), SessionFailure::Unconfigured);
            assert!(!session.signing_in());
        });
    }

    #[test]
    fn signs_out_and_forgets_the_account() {
        let api = runtime::block_on(server());
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;

            session.sign_out().await;
            assert_eq!(session.state(), SessionState::SignedOut);
            assert_eq!(session.email(), None);
            assert_eq!(stored(&session).await, None);
        });
    }

    #[test]
    fn a_call_on_a_revoked_session_signs_out() {
        let api = runtime::block_on(server());
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        on_main_loop(|| session.restore());
        assert_eq!(session.state(), SessionState::SignedIn);

        // La session est révoquée depuis un autre appareil.
        runtime::block_on(async {
            api.reset().await;
            for (verb, route) in [("GET", "/v1/auth/me"), ("POST", "/v1/auth/refresh")] {
                Mock::given(method(verb))
                    .and(path(route))
                    .respond_with(ResponseTemplate::new(401).set_body_json(
                        json!({ "error": { "code": "unauthorized", "message": "Non connecté" } }),
                    ))
                    .mount(&api)
                    .await;
            }
        });

        on_main_loop(|| async {
            let result = session
                .call(|client| async move { client.get_me().await })
                .await;
            assert!(matches!(result, Err(CallError::Auth(AuthError::SignedOut))));
            assert_eq!(session.state(), SessionState::SignedOut);
            assert_eq!(session.email(), None);
            assert_eq!(session.failure(), SessionFailure::Expired);
            assert_eq!(stored(&session).await, None);
        });
    }

    /// Un faux serveur où la session enregistrée n'est plus acceptée.
    pub async fn refusing_server() -> MockServer {
        let api = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/auth/refresh"))
            .respond_with(ResponseTemplate::new(401).set_body_json(
                json!({ "error": { "code": "unauthorized", "message": "Non connecté" } }),
            ))
            .mount(&api)
            .await;
        api
    }

    #[test]
    fn a_stored_session_the_api_refuses_is_reported_as_expired() {
        let api = runtime::block_on(refusing_server());
        on_main_loop(|| async {
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);

            session.restore().await;
            assert_eq!(session.state(), SessionState::SignedOut);
            assert_eq!(session.failure(), SessionFailure::Expired);
            assert_eq!(stored(&session).await, None);
        });
    }

    #[test]
    fn the_sign_in_page_can_be_reopened_while_waiting() {
        let api = runtime::block_on(server());
        on_main_loop(|| async {
            let opened = std::rc::Rc::new(RefCell::new(Vec::new()));
            let browser: Browser = Box::new({
                let opened = opened.clone();
                move |url| opened.borrow_mut().push(url.to_owned())
            });
            let session = session(api.uri(), MemoryStore::default(), Some(browser));
            session.restore().await;

            // Hors connexion en cours, il n'y a rien à rouvrir.
            session.reopen_browser();
            assert!(opened.borrow().is_empty());

            glib::spawn_future_local({
                let session = session.clone();
                async move {
                    glib::timeout_future(Duration::from_millis(50)).await;
                    session.reopen_browser();
                    session.cancel_sign_in();
                }
            });
            session.sign_in().await;

            let opened = opened.borrow();
            assert_eq!(opened.len(), 2);
            assert_eq!(opened[0], opened[1]);
        });
    }
}
