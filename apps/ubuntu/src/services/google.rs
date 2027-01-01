//! Connexion Google d'une app de bureau : navigateur système, PKCE, et retour
//! sur un port local. Le résultat est un ID token, que l'API échange ensuite
//! contre une session (`docs/security/owner-auth.md`).

use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::config::GoogleClient;

/// Temps laissé à l'utilisateur pour se connecter dans le navigateur.
const WAIT: Duration = Duration::from_secs(5 * 60);
const MAX_REQUEST_BYTES: usize = 8 * 1024;

/// Les deux adresses de Google. Les tests les remplacent par un faux serveur.
#[derive(Debug, Clone)]
pub struct Endpoints {
    pub authorization: String,
    pub token: String,
}

impl Default for Endpoints {
    fn default() -> Self {
        Self {
            authorization: "https://accounts.google.com/o/oauth2/v2/auth".to_owned(),
            token: "https://oauth2.googleapis.com/token".to_owned(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum GoogleError {
    #[error("impossible d'ouvrir un port local : {0}")]
    Listen(std::io::Error),
    #[error("la connexion Google n'a pas abouti à temps")]
    Timeout,
    #[error("la connexion Google a été refusée ({0})")]
    Denied(String),
    #[error("Google est injoignable : {0}")]
    Network(String),
    #[error("réponse inattendue de Google : {0}")]
    Unexpected(String),
}

/// Une tentative de connexion : le port local est ouvert, il reste à envoyer
/// l'utilisateur sur [`Attempt::authorization_url`] puis à attendre [`Attempt::finish`].
pub struct Attempt {
    client: GoogleClient,
    endpoints: Endpoints,
    listener: TcpListener,
    redirect_uri: String,
    state: String,
    verifier: String,
}

impl Attempt {
    pub async fn begin(client: GoogleClient, endpoints: Endpoints) -> Result<Self, GoogleError> {
        // Port 0 : le système en choisit un libre. Google accepte n'importe
        // quel port local pour un client « Application de bureau ».
        let listener = TcpListener::bind(("127.0.0.1", 0))
            .await
            .map_err(GoogleError::Listen)?;
        let port = listener.local_addr().map_err(GoogleError::Listen)?.port();

        Ok(Self {
            client,
            endpoints,
            listener,
            redirect_uri: format!("http://127.0.0.1:{port}"),
            state: random_token(),
            verifier: random_token(),
        })
    }

    /// L'adresse à ouvrir dans le navigateur.
    pub fn authorization_url(&self) -> String {
        let mut url =
            url::Url::parse(&self.endpoints.authorization).expect("adresse Google valide");
        url.query_pairs_mut()
            .append_pair("client_id", self.client.id)
            .append_pair("redirect_uri", &self.redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("scope", "openid email profile")
            .append_pair("code_challenge", &challenge(&self.verifier))
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", &self.state);
        url.into()
    }

    /// Attend le retour du navigateur, puis échange le code contre un ID token.
    /// L'onglet du navigateur reste en attente : à [`BrowserTab::close`] de
    /// lui dire comment la connexion s'est terminée.
    pub async fn finish(self, http: &reqwest::Client) -> Result<(String, BrowserTab), GoogleError> {
        let (code, tab) = tokio::time::timeout(WAIT, self.wait_for_code())
            .await
            .map_err(|_| GoogleError::Timeout)??;
        match self.exchange(http, &code).await {
            Ok(id_token) => Ok((id_token, tab)),
            Err(error) => {
                tab.close(false).await;
                Err(error)
            }
        }
    }

    async fn exchange(&self, http: &reqwest::Client, code: &str) -> Result<String, GoogleError> {
        let mut form = vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", self.client.id),
            ("redirect_uri", self.redirect_uri.as_str()),
            ("code_verifier", self.verifier.as_str()),
        ];
        if let Some(secret) = self.client.secret {
            form.push(("client_secret", secret));
        }

        let response = http
            .post(&self.endpoints.token)
            .form(&form)
            .send()
            .await
            .map_err(|error| GoogleError::Network(error.to_string()))?;
        let status = response.status();
        let body = response
            .text()
            .await
            .map_err(|error| GoogleError::Network(error.to_string()))?;
        if !status.is_success() {
            return Err(GoogleError::Unexpected(format!("{status} : {body}")));
        }

        #[derive(Deserialize)]
        struct TokenResponse {
            id_token: Option<String>,
        }
        serde_json::from_str::<TokenResponse>(&body)
            .ok()
            .and_then(|tokens| tokens.id_token)
            .ok_or_else(|| GoogleError::Unexpected("pas d'ID token dans la réponse".to_owned()))
    }

    /// Sert le port local jusqu'à recevoir le retour de Google. Les autres
    /// requêtes du navigateur (icône du site…) reçoivent une page vide.
    async fn wait_for_code(&self) -> Result<(String, BrowserTab), GoogleError> {
        loop {
            let (mut stream, _) = self.listener.accept().await.map_err(GoogleError::Listen)?;
            let Some(target) = read_request_target(&mut stream).await else {
                continue;
            };
            match self.read_callback(&target) {
                Some(Ok(code)) => return Ok((code, BrowserTab(stream))),
                Some(Err(error)) => {
                    respond(&mut stream, "400 Bad Request", FAILURE_PAGE).await;
                    return Err(error);
                }
                None => respond(&mut stream, "404 Not Found", "").await,
            }
        }
    }

    /// `None` si la requête n'est pas le retour de cette tentative.
    fn read_callback(&self, target: &str) -> Option<Result<String, GoogleError>> {
        let url = url::Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
        let param = |name: &str| {
            url.query_pairs()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.into_owned())
        };
        // Un `state` différent : la requête ne vient pas de notre demande.
        if param("state")? != self.state {
            return None;
        }
        if let Some(error) = param("error") {
            return Some(Err(GoogleError::Denied(error)));
        }
        param("code").map(Ok)
    }
}

/// L'onglet où l'utilisateur vient de se connecter, en attente de sa réponse.
pub struct BrowserTab(TcpStream);

impl BrowserTab {
    /// Affiche la page de fin : la connexion a abouti, ou non.
    pub async fn close(mut self, signed_in: bool) {
        if signed_in {
            respond(&mut self.0, "200 OK", SUCCESS_PAGE).await;
        } else {
            respond(&mut self.0, "400 Bad Request", FAILURE_PAGE).await;
        }
    }
}

/// La cible de la première ligne d'une requête HTTP (`GET <cible> HTTP/1.1`).
async fn read_request_target(stream: &mut TcpStream) -> Option<String> {
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    while !request.windows(4).any(|window| window == b"\r\n\r\n") {
        let read = stream.read(&mut chunk).await.ok()?;
        if read == 0 || request.len() + read > MAX_REQUEST_BYTES {
            return None;
        }
        request.extend_from_slice(&chunk[..read]);
    }
    let request = String::from_utf8_lossy(&request);
    let mut first_line = request.lines().next()?.split(' ');
    match (first_line.next()?, first_line.next()?) {
        ("GET", target) => Some(target.to_owned()),
        _ => None,
    }
}

async fn respond(stream: &mut TcpStream, status: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    // Le navigateur a pu fermer l'onglet : une écriture ratée ne change rien.
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
}

/// 32 octets aléatoires en base64 URL : 43 caractères, le minimum de PKCE.
fn random_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("le système fournit de l'aléa");
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Le `code_challenge` S256 d'un `code_verifier` (RFC 7636).
fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

const SUCCESS_PAGE: &str = include_str!("pages/connexion-reussie.html");
const FAILURE_PAGE: &str = include_str!("pages/connexion-echouee.html");

#[cfg(test)]
mod tests {
    use wiremock::matchers::{body_string_contains, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    const CLIENT: GoogleClient = GoogleClient {
        id: "client-de-test",
        secret: Some("secret-de-test"),
    };

    async fn attempt(google: &MockServer) -> Attempt {
        let endpoints = Endpoints {
            authorization: format!("{}/auth", google.uri()),
            token: format!("{}/token", google.uri()),
        };
        Attempt::begin(CLIENT, endpoints).await.unwrap()
    }

    #[test]
    fn challenge_matches_the_rfc_7636_example() {
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn random_tokens_are_long_enough_and_differ() {
        let (first, second) = (random_token(), random_token());
        assert_eq!(first.len(), 43);
        assert_ne!(first, second);
    }

    #[tokio::test]
    async fn authorization_url_carries_the_pkce_request() {
        let google = MockServer::start().await;
        let attempt = attempt(&google).await;
        let url = url::Url::parse(&attempt.authorization_url()).unwrap();
        let param = |name: &str| {
            url.query_pairs()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.into_owned())
        };

        assert_eq!(param("client_id").as_deref(), Some("client-de-test"));
        assert_eq!(param("redirect_uri"), Some(attempt.redirect_uri.clone()));
        assert!(attempt.redirect_uri.starts_with("http://127.0.0.1:"));
        assert_eq!(param("response_type").as_deref(), Some("code"));
        assert_eq!(param("scope").as_deref(), Some("openid email profile"));
        assert_eq!(param("code_challenge"), Some(challenge(&attempt.verifier)));
        assert_eq!(param("code_challenge_method").as_deref(), Some("S256"));
        assert_eq!(param("state"), Some(attempt.state.clone()));
    }

    #[tokio::test]
    async fn the_browser_callback_is_exchanged_for_an_id_token() {
        let google = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .and(body_string_contains("grant_type=authorization_code"))
            .and(body_string_contains("code=le-code"))
            .and(body_string_contains("client_secret=secret-de-test"))
            .and(body_string_contains("code_verifier="))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({ "id_token": "un-id-token" })),
            )
            .expect(1)
            .mount(&google)
            .await;

        let attempt = attempt(&google).await;
        let (redirect, state) = (attempt.redirect_uri.clone(), attempt.state.clone());
        let http = reqwest::Client::new();
        let finishing = tokio::spawn({
            let http = http.clone();
            async move { attempt.finish(&http).await }
        });

        // Une requête parasite du navigateur ne termine pas la tentative.
        let stray = http
            .get(format!("{redirect}/favicon.ico"))
            .send()
            .await
            .unwrap();
        assert_eq!(stray.status(), 404);

        let page = tokio::spawn(
            http.get(format!("{redirect}/?state={state}&code=le-code"))
                .send(),
        );
        let (id_token, tab) = finishing.await.unwrap().unwrap();
        assert_eq!(id_token, "un-id-token");

        // L'onglet attend de savoir comment la connexion s'est terminée.
        assert!(!page.is_finished());
        tab.close(true).await;
        let page = page.await.unwrap().unwrap();
        assert_eq!(page.status(), 200);
        assert!(
            page.text()
                .await
                .unwrap()
                .contains("La connexion est faite")
        );
    }

    #[tokio::test]
    async fn a_code_google_refuses_ends_on_the_failure_page() {
        let google = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .respond_with(
                ResponseTemplate::new(400)
                    .set_body_json(serde_json::json!({ "error": "invalid_grant" })),
            )
            .mount(&google)
            .await;

        let attempt = attempt(&google).await;
        let (redirect, state) = (attempt.redirect_uri.clone(), attempt.state.clone());
        let http = reqwest::Client::new();
        let finishing = tokio::spawn({
            let http = http.clone();
            async move { attempt.finish(&http).await }
        });

        let page = http
            .get(format!("{redirect}/?state={state}&code=perime"))
            .send()
            .await
            .unwrap();
        assert_eq!(page.status(), 400);
        assert!(page.text().await.unwrap().contains("Connexion refusée"));
        assert!(matches!(
            finishing.await.unwrap(),
            Err(GoogleError::Unexpected(_))
        ));
    }

    #[tokio::test]
    async fn a_callback_with_another_state_is_ignored() {
        let google = MockServer::start().await;
        let attempt = attempt(&google).await;
        let redirect = attempt.redirect_uri.clone();
        let http = reqwest::Client::new();
        let finishing = tokio::spawn({
            let http = http.clone();
            async move { attempt.finish(&http).await }
        });

        let forged = http
            .get(format!("{redirect}/?state=autre&code=vole"))
            .send()
            .await
            .unwrap();
        assert_eq!(forged.status(), 404);
        assert!(!finishing.is_finished());
        finishing.abort();
    }

    #[tokio::test]
    async fn a_refusal_in_the_browser_is_reported() {
        let google = MockServer::start().await;
        let attempt = attempt(&google).await;
        let (redirect, state) = (attempt.redirect_uri.clone(), attempt.state.clone());
        let http = reqwest::Client::new();
        let finishing = tokio::spawn({
            let http = http.clone();
            async move { attempt.finish(&http).await }
        });

        let page = http
            .get(format!("{redirect}/?state={state}&error=access_denied"))
            .send()
            .await
            .unwrap();
        assert_eq!(page.status(), 400);
        assert!(matches!(
            finishing.await.unwrap(),
            Err(GoogleError::Denied(reason)) if reason == "access_denied"
        ));
    }
}
