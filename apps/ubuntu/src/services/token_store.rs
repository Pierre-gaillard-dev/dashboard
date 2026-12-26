//! Où le jeton de renouvellement est gardé entre deux lancements : le
//! trousseau du système (Secret Service, GNOME Keyring sur Ubuntu).

use std::collections::HashMap;

use crate::config::APP_ID;

#[derive(Debug, thiserror::Error)]
#[error("le trousseau du système est indisponible : {0}")]
pub struct StoreError(String);

impl From<oo7::Error> for StoreError {
    fn from(error: oo7::Error) -> Self {
        Self(error.to_string())
    }
}

/// Le stockage du jeton de renouvellement. Les tests en ont un en mémoire.
pub trait TokenStore: Send + Sync + 'static {
    fn load(&self) -> impl Future<Output = Result<Option<String>, StoreError>> + Send;
    fn save(&self, refresh_token: &str) -> impl Future<Output = Result<(), StoreError>> + Send;
    fn clear(&self) -> impl Future<Output = Result<(), StoreError>> + Send;
}

/// Le stockage utilisé par la session : le trousseau, sauf dans les tests et
/// pour une session de développement.
pub enum Store {
    Keyring(Keyring),
    #[cfg(any(test, debug_assertions))]
    Memory(MemoryStore),
}

impl TokenStore for Store {
    async fn load(&self) -> Result<Option<String>, StoreError> {
        match self {
            Self::Keyring(keyring) => keyring.load().await,
            #[cfg(any(test, debug_assertions))]
            Self::Memory(memory) => memory.load().await,
        }
    }

    async fn save(&self, refresh_token: &str) -> Result<(), StoreError> {
        match self {
            Self::Keyring(keyring) => keyring.save(refresh_token).await,
            #[cfg(any(test, debug_assertions))]
            Self::Memory(memory) => memory.save(refresh_token).await,
        }
    }

    async fn clear(&self) -> Result<(), StoreError> {
        match self {
            Self::Keyring(keyring) => keyring.clear().await,
            #[cfg(any(test, debug_assertions))]
            Self::Memory(memory) => memory.clear().await,
        }
    }
}

/// Une entrée du trousseau par API : une session de développement ne remplace
/// pas celle de production.
pub struct Keyring {
    api_url: String,
    kind: &'static str,
}

impl Keyring {
    pub fn new(api_url: &str) -> Self {
        Self {
            api_url: api_url.to_owned(),
            kind: "refresh-token",
        }
    }

    fn attributes(&self) -> HashMap<&str, &str> {
        HashMap::from([
            ("application", APP_ID),
            ("kind", self.kind),
            ("api", self.api_url.as_str()),
        ])
    }

    async fn open() -> Result<oo7::Keyring, StoreError> {
        let keyring = oo7::Keyring::new().await?;
        keyring.unlock().await?;
        Ok(keyring)
    }
}

impl TokenStore for Keyring {
    async fn load(&self) -> Result<Option<String>, StoreError> {
        let items = Self::open().await?.search_items(&self.attributes()).await?;
        let Some(item) = items.first() else {
            return Ok(None);
        };
        let secret = item.secret().await?;
        Ok(String::from_utf8(secret.to_vec()).ok())
    }

    async fn save(&self, refresh_token: &str) -> Result<(), StoreError> {
        Self::open()
            .await?
            .create_item(
                "Overkill : session",
                &self.attributes(),
                refresh_token,
                true,
            )
            .await?;
        Ok(())
    }

    async fn clear(&self) -> Result<(), StoreError> {
        Self::open().await?.delete(&self.attributes()).await?;
        Ok(())
    }
}

/// Stockage en mémoire, pour les tests et pour une session de développement
/// tenue à l'écart du trousseau (voir `Session::new`).
#[cfg(any(test, debug_assertions))]
#[derive(Default)]
pub struct MemoryStore(pub std::sync::Mutex<Option<String>>);

#[cfg(any(test, debug_assertions))]
impl MemoryStore {
    pub fn holding(refresh_token: &str) -> Self {
        Self(std::sync::Mutex::new(Some(refresh_token.to_owned())))
    }

    pub fn current(&self) -> Option<String> {
        self.0.lock().unwrap().clone()
    }
}

#[cfg(any(test, debug_assertions))]
impl TokenStore for MemoryStore {
    async fn load(&self) -> Result<Option<String>, StoreError> {
        Ok(self.current())
    }

    async fn save(&self, refresh_token: &str) -> Result<(), StoreError> {
        *self.0.lock().unwrap() = Some(refresh_token.to_owned());
        Ok(())
    }

    async fn clear(&self) -> Result<(), StoreError> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

#[cfg(test)]
pub mod tests {
    pub use super::MemoryStore;
    use super::*;

    /// Écrit, relit et efface une entrée de test dans le vrai trousseau.
    /// À lancer à la main : `cargo test -- --ignored trousseau`.
    #[tokio::test]
    #[ignore = "écrit dans le trousseau de la session"]
    async fn trousseau_round_trip() {
        let store = Keyring {
            api_url: "test://overkill".to_owned(),
            kind: "test",
        };
        store.save("jeton-de-test").await.unwrap();
        assert_eq!(
            store.load().await.unwrap().as_deref(),
            Some("jeton-de-test")
        );
        store.save("jeton-remplacé").await.unwrap();
        assert_eq!(
            store.load().await.unwrap().as_deref(),
            Some("jeton-remplacé")
        );
        store.clear().await.unwrap();
        assert_eq!(store.load().await.unwrap(), None);
    }
}
