//! Le runtime tokio des appels réseau. Il tourne dans ses propres fils : le fil
//! de l'interface n'attend jamais le réseau.

use std::sync::OnceLock;

use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("overkill-reseau")
            .enable_all()
            .build()
            .expect("le runtime tokio démarre")
    })
}

/// Lance `future` sur le runtime. Le `JoinHandle` s'attend depuis n'importe
/// quel fil, donc depuis celui de l'interface (`glib::spawn_future_local`),
/// et permet d'abandonner la tâche.
pub fn spawn<F>(future: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    runtime().spawn(future)
}

/// Donne accès au runtime depuis le fil courant : les tests qui tournent sur
/// une boucle GLib en ont besoin pour créer des ressources tokio.
#[cfg(test)]
pub fn enter() -> tokio::runtime::EnterGuard<'static> {
    runtime().enter()
}

/// Attend `future` en bloquant le fil courant : pour préparer un test.
#[cfg(test)]
pub fn block_on<F: Future>(future: F) -> F::Output {
    runtime().block_on(future)
}

/// Lance `future` sur le runtime et attend son résultat.
pub async fn run<F>(future: F) -> F::Output
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    spawn(future)
        .await
        .expect("une tâche réseau ne panique pas et n'est pas abandonnée")
}
