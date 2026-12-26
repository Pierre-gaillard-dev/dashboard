//! Identifiant de l'app et réglages fixés à la compilation (voir `.env.example`).

/// Identifiant de l'app. Les ressources sont embarquées sous le chemin qui en
/// découle : `/dev/overkill/Dashboard`.
pub const APP_ID: &str = "dev.overkill.Dashboard";

/// Un build de debug vise l'API locale, quel que soit le contenu de `.env`.
#[cfg(debug_assertions)]
const DEFAULT_API_URL: &str = "http://localhost:3000";
#[cfg(not(debug_assertions))]
const DEFAULT_API_URL: &str = match option_env!("OVERKILL_API_URL") {
    Some(url) => url,
    None => "http://localhost:3000",
};

/// Adresse de l'API, sans barre finale. La variable d'environnement
/// `OVERKILL_API_URL` remplace la valeur de compilation.
pub fn api_url() -> String {
    let url = std::env::var("OVERKILL_API_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_API_URL.to_owned());
    url.trim().trim_end_matches('/').to_owned()
}

/// Le client OAuth « Application de bureau » déclaré chez Google.
#[derive(Debug, Clone, Copy)]
pub struct GoogleClient {
    pub id: &'static str,
    /// Google ne le traite pas comme un secret pour ce type de client.
    pub secret: Option<&'static str>,
}

/// `None` si l'app a été compilée sans `OVERKILL_GOOGLE_CLIENT_ID`.
pub fn google_client() -> Option<GoogleClient> {
    Some(GoogleClient {
        id: option_env!("OVERKILL_GOOGLE_CLIENT_ID")?,
        secret: option_env!("OVERKILL_GOOGLE_CLIENT_SECRET"),
    })
}
