//! Une action envoyée à l'API, et le message qui suit son refus.
//!
//! Une action refusée laisse l'écran tel que l'API le connaît et se dit dans
//! un toast, qui la nomme. « Réessayer » n'y figure que si la refaire peut
//! aboutir : le serveur n'a pas répondu, ou il est en panne
//! (`docs/chargement-et-erreurs.md`).

use std::rc::Rc;

use gtk::glib;

use crate::services::link::Link;
use crate::ui::{self, Toast};

/// Lance `action`, qui rend vrai si l'API l'a acceptée. Refusée, `toast`
/// affiche `refusal`. `then` reçoit ce que l'action a rendu, à chaque essai :
/// de quoi confirmer un succès ou remettre l'écran comme avant.
pub fn attempt<Fut>(
    link: &Link,
    toast: &Toast,
    refusal: &'static str,
    action: impl Fn() -> Fut + 'static,
    then: impl Fn(bool) + 'static,
) where
    Fut: Future<Output = bool> + 'static,
{
    let attempt = Rc::new(Attempt {
        link: link.clone(),
        toast: toast.clone(),
        refusal,
        action: Box::new(move || Box::pin(action())),
        then: Box::new(then),
    });
    attempt.run();
}

/// Dit qu'une action vient d'être refusée, sans la lancer : `again` la
/// refait. À appeler dès le retour de l'appel à l'API.
pub fn refuse(link: &Link, toast: &Toast, refusal: &str, again: impl Fn() + 'static) {
    let again = link.refused().then(|| Rc::new(again) as ui::toast::Again);
    toast.refuse(refusal, again);
}

struct Attempt {
    link: Link,
    toast: Toast,
    refusal: &'static str,
    action: Box<dyn Fn() -> std::pin::Pin<Box<dyn Future<Output = bool>>>>,
    then: Box<dyn Fn(bool)>,
}

impl Attempt {
    fn run(self: Rc<Self>) {
        glib::spawn_future_local(async move {
            let done = (self.action)().await;
            if !done {
                let again = self.clone();
                refuse(&self.link, &self.toast, self.refusal, move || {
                    again.clone().run()
                });
            }
            (self.then)(done);
        });
    }
}
