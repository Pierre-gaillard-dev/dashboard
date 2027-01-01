//! Les jetons de la session et leur renouvellement. Ce module tourne sur le
//! runtime réseau : il ne connaît ni GTK ni les widgets. Le service
//! [`super::session::Session`] l'expose à l'interface.

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use tokio::sync::Mutex;

use super::token_store::{StoreError, TokenStore};
use crate::api::{
    ApiError, ApiOpError, Attachment, AuthTokens, CreateAttachmentApiError, GoogleTokenExchange,
    HttpClient, HttpError, NativePlatform, RefreshRequest,
};

/// Un jeton d'accès qui expire dans moins que ça est renouvelé avant l'appel.
const EXPIRY_MARGIN_SECONDS: i64 = 60;
const REQUEST_TIMEOUT_SECONDS: u64 = 30;
/// Un fichier n'a pas de durée limite : seul un silence du serveur l'arrête.
const FILE_SILENCE_SECONDS: u64 = 30;
/// Un fichier part par morceaux de cette taille : chacun fait avancer l'envoi.
const UPLOAD_CHUNK_BYTES: usize = 64 * 1024;

/// Un fichier à joindre à un ticket.
#[derive(Debug, Clone)]
pub struct Upload {
    pub name: String,
    /// Son type, de la forme `type/sous-type`.
    pub mime: String,
    pub content: bytes::Bytes,
}

/// Reçoit le nombre d'octets partis, pendant un envoi.
pub type Sent = Arc<dyn Fn(u64) + Send + Sync>;

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("l'API est injoignable : {0}")]
    Unreachable(String),
    #[error("la session a expiré ou a été révoquée")]
    SignedOut,
    #[error("ce compte Google n'est pas autorisé")]
    Forbidden,
    #[error("l'API a refusé la demande (code {0})")]
    Rejected(u16),
    #[error(transparent)]
    Store(#[from] StoreError),
}

/// L'échec d'un appel authentifié.
#[derive(Debug, thiserror::Error)]
pub enum CallError<E: std::fmt::Debug> {
    /// La session n'a pas pu fournir de jeton d'accès.
    #[error(transparent)]
    Auth(#[from] AuthError),
    /// L'API a répondu par une erreur déclarée dans le contrat.
    #[error(transparent)]
    Api(ApiError<E>),
    #[error("l'API est injoignable : {0}")]
    Unreachable(HttpError),
}

impl<E: std::fmt::Debug> From<ApiOpError<E>> for CallError<E> {
    fn from(error: ApiOpError<E>) -> Self {
        match error {
            ApiOpError::Api(error) => Self::Api(error),
            ApiOpError::Transport(error) => Self::Unreachable(error),
        }
    }
}

/// Ce qu'a donné la reprise de la session du lancement précédent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Restored {
    /// La session continue.
    Resumed,
    /// Aucune session n'était enregistrée.
    Nothing,
    /// La session enregistrée n'est plus valable : elle a été oubliée.
    Expired,
}

struct Tokens {
    access: String,
    access_expires_at: DateTime<Utc>,
    refresh: String,
}

impl From<AuthTokens> for Tokens {
    fn from(tokens: AuthTokens) -> Self {
        Self {
            access: tokens.access_token,
            access_expires_at: tokens.access_token_expires_at,
            refresh: tokens.refresh_token,
        }
    }
}

/// Partagé entre le fil de l'interface et le runtime réseau.
pub struct Auth<S> {
    api_url: String,
    http: reqwest::Client,
    /// Le client des fichiers : un envoi ou une lecture de 20 Mo peut durer
    /// plus que le délai d'un appel ordinaire.
    file_http: reqwest::Client,
    store: S,
    /// Le verrou est gardé pendant un renouvellement : ils passent un par un,
    /// car l'API refuse un jeton de renouvellement déjà remplacé.
    tokens: Mutex<Option<Tokens>>,
}

impl<S: TokenStore> Auth<S> {
    pub fn new(api_url: String, store: S) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECONDS))
            .build()
            .expect("le client HTTP se construit");
        let silence = Duration::from_secs(FILE_SILENCE_SECONDS);
        let file_http = reqwest::Client::builder()
            .connect_timeout(silence)
            .read_timeout(silence)
            .build()
            .expect("le client HTTP se construit");
        Self {
            api_url,
            http,
            file_http,
            store,
            tokens: Mutex::new(None),
        }
    }

    /// Le client HTTP partagé, pour les appels hors API (Google).
    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    #[cfg(test)]
    pub fn store(&self) -> &S {
        &self.store
    }

    /// Reprend la session du lancement précédent. Une erreur laisse le
    /// trousseau intact : la reprise peut être retentée.
    pub async fn restore(&self) -> Result<Restored, AuthError> {
        let mut tokens = self.tokens.lock().await;
        let Some(refresh_token) = self.store.load().await? else {
            return Ok(Restored::Nothing);
        };
        match self.refresh(&refresh_token).await {
            Ok(fresh) => {
                *tokens = Some(fresh);
                Ok(Restored::Resumed)
            }
            Err(AuthError::SignedOut) => {
                self.store.clear().await?;
                Ok(Restored::Expired)
            }
            Err(error) => Err(error),
        }
    }

    /// Échange l'ID token Google contre une session de l'API.
    pub async fn sign_in(
        &self,
        id_token: String,
        device_name: Option<String>,
    ) -> Result<(), AuthError> {
        let request = GoogleTokenExchange {
            device_name,
            id_token,
            platform: NativePlatform::Ubuntu,
        };
        let granted = match self.client(&self.http, None).google_token(request).await {
            Ok(tokens) => tokens,
            Err(ApiOpError::Api(error)) if error.status == 403 => return Err(AuthError::Forbidden),
            Err(ApiOpError::Api(error)) => return Err(AuthError::Rejected(error.status)),
            Err(ApiOpError::Transport(error)) => return Err(unreachable(error)),
        };
        self.store.save(&granted.refresh_token).await?;
        *self.tokens.lock().await = Some(granted.into());
        Ok(())
    }

    /// Révoque la session côté API si elle répond, et l'oublie dans tous les cas.
    pub async fn sign_out(&self) -> Result<(), AuthError> {
        let tokens = self.tokens.lock().await.take();
        if let Some(tokens) = tokens {
            // Sans réponse de l'API, la session s'éteindra d'elle-même à son expiration.
            let _ = self.client(&self.http, Some(&tokens.access)).logout().await;
        }
        self.store.clear().await?;
        Ok(())
    }

    /// Fait un appel authentifié. `request` reçoit un client muni d'un jeton
    /// d'accès valable ; il est rappelé une fois si l'API répond 401.
    pub async fn call<T, E, F, Fut>(&self, request: F) -> Result<T, CallError<E>>
    where
        E: std::fmt::Debug,
        F: Fn(HttpClient) -> Fut,
        Fut: Future<Output = Result<T, ApiOpError<E>>>,
    {
        self.call_on(&self.http, request).await
    }

    /// Le même, pour lire un fichier : sans durée limite, et sans la limite
    /// de poids des réponses ordinaires.
    pub async fn call_file<T, E, F, Fut>(&self, request: F) -> Result<T, CallError<E>>
    where
        E: std::fmt::Debug,
        F: Fn(HttpClient) -> Fut,
        Fut: Future<Output = Result<T, ApiOpError<E>>>,
    {
        self.call_on(&self.file_http, request).await
    }

    async fn call_on<T, E, F, Fut>(
        &self,
        http: &reqwest::Client,
        request: F,
    ) -> Result<T, CallError<E>>
    where
        E: std::fmt::Debug,
        F: Fn(HttpClient) -> Fut,
        Fut: Future<Output = Result<T, ApiOpError<E>>>,
    {
        let token = self.access_token(None).await?;
        match request(self.client(http, Some(&token))).await {
            Err(ApiOpError::Api(error)) if error.status == 401 => {
                let token = self.access_token(Some(&token)).await?;
                Ok(request(self.client(http, Some(&token))).await?)
            }
            other => Ok(other?),
        }
    }

    /// Joint un fichier à un ticket. `sent` reçoit le nombre d'octets partis,
    /// à mesure que l'envoi avance.
    ///
    /// Cet appel ne passe pas par le client généré : celui-ci envoie le
    /// fichier d'un bloc, sans dire où en est l'envoi. La requête et ses
    /// réponses sont celles du contrat (`createAttachment`).
    // L'erreur porte la réponse entière, comme celles du client généré.
    #[allow(clippy::result_large_err)]
    pub async fn upload(
        &self,
        ticket_id: uuid::Uuid,
        file: &Upload,
        sent: Sent,
    ) -> Result<Attachment, CallError<CreateAttachmentApiError>> {
        let token = self.access_token(None).await?;
        match self.send_file(&token, ticket_id, file, sent.clone()).await {
            Err(ApiOpError::Api(error)) if error.status == 401 => {
                let token = self.access_token(Some(&token)).await?;
                Ok(self.send_file(&token, ticket_id, file, sent).await?)
            }
            other => Ok(other?),
        }
    }

    #[allow(clippy::result_large_err)]
    async fn send_file(
        &self,
        token: &str,
        ticket_id: uuid::Uuid,
        file: &Upload,
        sent: Sent,
    ) -> Result<Attachment, ApiOpError<CreateAttachmentApiError>> {
        let content = file.content.clone();
        let total = content.len();
        let mut gone = 0;
        let chunks =
            futures_util::stream::iter((0..total).step_by(UPLOAD_CHUNK_BYTES)).map(move |start| {
                let chunk = content.slice(start..(start + UPLOAD_CHUNK_BYTES).min(total));
                gone += chunk.len();
                sent(gone as u64);
                Ok::<_, std::io::Error>(chunk)
            });
        let part = reqwest::multipart::Part::stream_with_length(
            reqwest::Body::wrap_stream(chunks),
            total as u64,
        )
        .file_name(file.name.clone())
        .mime_str(&file.mime)
        .map_err(|error| HttpError::Config(format!("type de fichier invalide : {error}")))?;
        let response = self
            .file_http
            .post(format!(
                "{}/v1/tickets/{ticket_id}/attachments",
                self.api_url
            ))
            .bearer_auth(token)
            .header(reqwest::header::ACCEPT, "application/json")
            .multipart(reqwest::multipart::Form::new().part("file", part))
            .send()
            .await
            .map_err(HttpError::Network)?;

        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let raw_body = response.bytes().await.map_err(HttpError::Network)?.to_vec();
        let refused = |typed, parse_error| {
            ApiOpError::Api(ApiError {
                status,
                headers: headers.clone(),
                body: String::from_utf8_lossy(&raw_body).into_owned(),
                raw_body: raw_body.clone(),
                typed,
                parse_error,
            })
        };
        if status == 201 {
            return serde_json::from_slice(&raw_body)
                .map_err(|error| refused(None, Some(error.to_string())));
        }
        let typed = serde_json::from_slice(&raw_body)
            .ok()
            .and_then(|error| match status {
                400 => Some(CreateAttachmentApiError::Status400(error)),
                404 => Some(CreateAttachmentApiError::Status404(error)),
                413 => Some(CreateAttachmentApiError::Status413(error)),
                415 => Some(CreateAttachmentApiError::Status415(error)),
                422 => Some(CreateAttachmentApiError::Status422(error)),
                _ => None,
            });
        Err(refused(typed, None))
    }

    /// Un jeton d'accès valable. Il est renouvelé s'il expire bientôt, ou s'il
    /// est encore celui que l'API vient de refuser (`rejected`).
    async fn access_token(&self, rejected: Option<&str>) -> Result<String, AuthError> {
        let mut tokens = self.tokens.lock().await;
        let Some(current) = tokens.as_ref() else {
            return Err(AuthError::SignedOut);
        };
        let expiring =
            (current.access_expires_at - Utc::now()).num_seconds() < EXPIRY_MARGIN_SECONDS;
        // Un autre appel a pu renouveler le jeton pendant l'attente du verrou.
        let still_rejected = rejected == Some(current.access.as_str());
        if !expiring && !still_rejected {
            return Ok(current.access.clone());
        }

        match self.refresh(&current.refresh).await {
            Ok(fresh) => {
                let access = fresh.access.clone();
                *tokens = Some(fresh);
                Ok(access)
            }
            Err(AuthError::SignedOut) => {
                *tokens = None;
                self.store.clear().await?;
                Err(AuthError::SignedOut)
            }
            Err(error) => Err(error),
        }
    }

    /// Demande de nouveaux jetons et garde le nouveau jeton de renouvellement.
    ///
    /// Cet appel ne passe pas par le client généré. Le contrat donne deux
    /// formes à la réponse (jetons, ou session web sans jetons), et le décodeur
    /// généré pour ce cas exige qu'elle se réécrive à l'identique : il refuse
    /// une date à la seconde ronde (`…:40.000Z`), que l'API envoie toujours
    /// pour le jeton d'accès. Or un refus ici perd le jeton tout juste émis.
    async fn refresh(&self, refresh_token: &str) -> Result<Tokens, AuthError> {
        let request = RefreshRequest {
            refresh_token: Some(refresh_token.to_owned()),
        };
        let lost = |error: reqwest::Error| AuthError::Unreachable(error.to_string());
        let response = self
            .http
            .post(format!("{}/v1/auth/refresh", self.api_url))
            .json(&request)
            .send()
            .await
            .map_err(lost)?;
        match response.status().as_u16() {
            200 => {}
            401 => return Err(AuthError::SignedOut),
            status => return Err(AuthError::Rejected(status)),
        }
        let body = response.bytes().await.map_err(lost)?;
        // Sans jetons, c'est la forme « web » : ils seraient dans des cookies.
        let fresh: AuthTokens =
            serde_json::from_slice(&body).map_err(|_| AuthError::Rejected(200))?;
        self.store.save(&fresh.refresh_token).await?;
        Ok(fresh.into())
    }

    fn client(&self, http: &reqwest::Client, access_token: Option<&str>) -> HttpClient {
        let client = HttpClient::with_client(http.clone()).with_base_url(&self.api_url);
        match access_token {
            Some(token) => client.with_api_key(token),
            None => client,
        }
    }
}

fn unreachable(error: HttpError) -> AuthError {
    let cause = match &error {
        HttpError::Network(source) => source.to_string(),
        other => other.to_string(),
    };
    AuthError::Unreachable(cause)
}

#[cfg(test)]
pub mod tests {
    use std::time::Duration;

    use serde_json::json;
    use wiremock::matchers::{body_json, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::token_store::tests::MemoryStore;

    /// Une date écrite comme l'API l'écrit : `Date.toISOString()` de JavaScript.
    pub fn api_date(date: DateTime<Utc>) -> String {
        date.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
    }

    /// Les jetons tels que l'API les envoie. L'expiration du jeton d'accès
    /// tombe sur une seconde ronde, comme celle d'un JWT.
    pub fn tokens(access: &str, refresh: &str, expires_in_seconds: i64) -> serde_json::Value {
        use chrono::Timelike;

        let now = Utc::now();
        let access_expires_at = (now + chrono::Duration::seconds(expires_in_seconds))
            .with_nanosecond(0)
            .expect("zéro nanoseconde est valide");
        json!({
            "sessionId": "3f2b1c9e-8a4d-4e6f-9b1a-2c3d4e5f6a7b",
            "accessToken": access,
            "accessTokenExpiresAt": api_date(access_expires_at),
            "refreshToken": refresh,
            "refreshTokenExpiresAt": api_date(now + chrono::Duration::days(30)),
        })
    }

    fn unauthorized() -> ResponseTemplate {
        ResponseTemplate::new(401).set_body_json(
            json!({ "error": { "code": "unauthorized", "message": "Non connecté" } }),
        )
    }

    async fn sign_in_route(api: &MockServer, expires_in_seconds: i64) {
        Mock::given(method("POST"))
            .and(path("/v1/auth/google/token"))
            .and(body_json(json!({
                "idToken": "id-token",
                "platform": "ubuntu",
                "deviceName": "poste",
            })))
            .respond_with(ResponseTemplate::new(201).set_body_json(tokens(
                "acces-1",
                "renouv-1",
                expires_in_seconds,
            )))
            .mount(api)
            .await;
    }

    fn refresh_route() -> Mock {
        Mock::given(method("POST"))
            .and(path("/v1/auth/refresh"))
            .and(body_json(json!({ "refreshToken": "renouv-1" })))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(tokens("acces-2", "renouv-2", 900)),
            )
    }

    async fn me_route(api: &MockServer, access: &str) {
        Mock::given(method("GET"))
            .and(path("/v1/auth/me"))
            .and(header("authorization", format!("Bearer {access}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "email": "proprietaire@example.com",
                "sessionId": "3f2b1c9e-8a4d-4e6f-9b1a-2c3d4e5f6a7b",
            })))
            .mount(api)
            .await;
    }

    async fn signed_in(api: &MockServer, expires_in_seconds: i64) -> Auth<MemoryStore> {
        sign_in_route(api, expires_in_seconds).await;
        let auth = Auth::new(api.uri(), MemoryStore::default());
        auth.sign_in("id-token".to_owned(), Some("poste".to_owned()))
            .await
            .unwrap();
        auth
    }

    // Les erreurs du client généré sont volumineuses par nature.
    #[allow(clippy::result_large_err)]
    async fn email(
        auth: &Auth<MemoryStore>,
    ) -> Result<String, CallError<crate::api::GetMeApiError>> {
        auth.call(|client| async move { client.get_me().await })
            .await
            .map(|me| me.email)
    }

    #[tokio::test]
    async fn signing_in_keeps_the_refresh_token_and_authenticates_calls() {
        let api = MockServer::start().await;
        me_route(&api, "acces-1").await;
        let auth = signed_in(&api, 900).await;

        assert_eq!(auth.store.current().as_deref(), Some("renouv-1"));
        assert_eq!(email(&auth).await.unwrap(), "proprietaire@example.com");
    }

    #[tokio::test]
    async fn a_forbidden_account_is_reported_and_nothing_is_kept() {
        let api = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/auth/google/token"))
            .respond_with(ResponseTemplate::new(403).set_body_json(
                json!({ "error": { "code": "forbidden", "message": "Compte non autorisé" } }),
            ))
            .mount(&api)
            .await;
        let auth = Auth::new(api.uri(), MemoryStore::default());

        let result = auth.sign_in("id-token".to_owned(), None).await;
        assert!(matches!(result, Err(AuthError::Forbidden)));
        assert_eq!(auth.store.current(), None);
    }

    #[tokio::test]
    async fn an_expiring_access_token_is_renewed_before_the_call() {
        let api = MockServer::start().await;
        refresh_route().expect(1).mount(&api).await;
        me_route(&api, "acces-2").await;
        let auth = signed_in(&api, 10).await;

        assert_eq!(email(&auth).await.unwrap(), "proprietaire@example.com");
        assert_eq!(auth.store.current().as_deref(), Some("renouv-2"));
    }

    #[tokio::test]
    async fn a_renewal_accepts_a_date_on_a_whole_second() {
        let api = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/auth/refresh"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "sessionId": "3f2b1c9e-8a4d-4e6f-9b1a-2c3d4e5f6a7b",
                "accessToken": "acces-2",
                "accessTokenExpiresAt": "2099-01-01T00:15:00.000Z",
                "refreshToken": "renouv-2",
                "refreshTokenExpiresAt": "2099-01-31T00:00:00.000Z",
            })))
            .mount(&api)
            .await;
        let auth = Auth::new(api.uri(), MemoryStore::holding("renouv-1"));

        assert!(matches!(auth.restore().await, Ok(Restored::Resumed)));
        assert_eq!(auth.store.current().as_deref(), Some("renouv-2"));
    }

    #[tokio::test]
    async fn a_renewal_without_tokens_is_rejected() {
        let api = MockServer::start().await;
        // La forme « web » de la réponse : les jetons sont dans des cookies.
        Mock::given(method("POST"))
            .and(path("/v1/auth/refresh"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "sessionId": "3f2b1c9e-8a4d-4e6f-9b1a-2c3d4e5f6a7b",
                "accessTokenExpiresAt": "2099-01-01T00:15:00.000Z",
                "refreshTokenExpiresAt": "2099-01-31T00:00:00.000Z",
            })))
            .mount(&api)
            .await;
        let auth = Auth::new(api.uri(), MemoryStore::holding("renouv-1"));

        assert!(matches!(
            auth.restore().await,
            Err(AuthError::Rejected(200))
        ));
        assert_eq!(auth.store.current().as_deref(), Some("renouv-1"));
    }

    #[tokio::test]
    async fn concurrent_calls_renew_only_once() {
        let api = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/auth/refresh"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(tokens("acces-2", "renouv-2", 900))
                    .set_delay(Duration::from_millis(150)),
            )
            .expect(1)
            .mount(&api)
            .await;
        me_route(&api, "acces-2").await;
        let auth = signed_in(&api, 10).await;

        let (first, second, third) = tokio::join!(email(&auth), email(&auth), email(&auth));
        assert!(first.is_ok() && second.is_ok() && third.is_ok());
    }

    #[tokio::test]
    async fn a_rejected_access_token_is_renewed_and_the_call_retried() {
        let api = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/auth/me"))
            .and(header("authorization", "Bearer acces-1"))
            .respond_with(unauthorized())
            .expect(1)
            .mount(&api)
            .await;
        refresh_route().expect(1).mount(&api).await;
        me_route(&api, "acces-2").await;
        // Le jeton paraît encore valable : c'est l'API qui le refuse (session révoquée ailleurs, horloge…).
        let auth = signed_in(&api, 900).await;

        assert_eq!(email(&auth).await.unwrap(), "proprietaire@example.com");
    }

    #[tokio::test]
    async fn a_refused_renewal_signs_out_and_empties_the_store() {
        let api = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/auth/refresh"))
            .respond_with(unauthorized())
            .mount(&api)
            .await;
        let auth = signed_in(&api, 10).await;

        assert!(matches!(
            email(&auth).await,
            Err(CallError::Auth(AuthError::SignedOut))
        ));
        assert_eq!(auth.store.current(), None);
        // Les appels suivants échouent sans même contacter l'API.
        assert!(matches!(
            email(&auth).await,
            Err(CallError::Auth(AuthError::SignedOut))
        ));
    }

    #[tokio::test]
    async fn restoring_renews_the_stored_session() {
        let api = MockServer::start().await;
        refresh_route().expect(1).mount(&api).await;
        me_route(&api, "acces-2").await;
        let auth = Auth::new(api.uri(), MemoryStore::holding("renouv-1"));

        assert_eq!(auth.restore().await.unwrap(), Restored::Resumed);
        assert_eq!(auth.store.current().as_deref(), Some("renouv-2"));
        assert_eq!(email(&auth).await.unwrap(), "proprietaire@example.com");
    }

    #[tokio::test]
    async fn restoring_without_a_stored_session_contacts_nobody() {
        let api = MockServer::start().await;
        let auth = Auth::new(api.uri(), MemoryStore::default());

        assert_eq!(auth.restore().await.unwrap(), Restored::Nothing);
        assert!(api.received_requests().await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn restoring_a_revoked_session_empties_the_store() {
        let api = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/auth/refresh"))
            .respond_with(unauthorized())
            .mount(&api)
            .await;
        let auth = Auth::new(api.uri(), MemoryStore::holding("renouv-1"));

        assert_eq!(auth.restore().await.unwrap(), Restored::Expired);
        assert_eq!(auth.store.current(), None);
    }

    #[tokio::test]
    async fn an_unreachable_api_keeps_the_stored_session() {
        // Un port où personne n'écoute.
        let auth = Auth::new(
            "http://127.0.0.1:9".to_owned(),
            MemoryStore::holding("renouv-1"),
        );

        assert!(matches!(
            auth.restore().await,
            Err(AuthError::Unreachable(_))
        ));
        assert_eq!(auth.store.current().as_deref(), Some("renouv-1"));
    }

    #[tokio::test]
    async fn signing_out_revokes_the_session_and_empties_the_store() {
        let api = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/v1/auth/logout"))
            .and(header("authorization", "Bearer acces-1"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&api)
            .await;
        let auth = signed_in(&api, 900).await;

        auth.sign_out().await.unwrap();
        assert_eq!(auth.store.current(), None);
        assert!(matches!(
            email(&auth).await,
            Err(CallError::Auth(AuthError::SignedOut))
        ));
    }
}
