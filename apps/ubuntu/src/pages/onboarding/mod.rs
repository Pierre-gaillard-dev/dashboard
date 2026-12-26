//! Bienvenue et connexion : ce que la fenêtre montre tant que personne n'est
//! connecté (`docs/connexion.md`). L'écran suit la session et agit par les
//! actions de l'application ; il ne parle ni à l'API ni à Google.

mod imp;
mod step;

use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use crate::services::session::Session;

glib::wrapper! {
    pub struct Onboarding(ObjectSubclass<imp::Onboarding>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Onboarding {
    /// Branche l'écran sur la session et les préférences. Appelé une fois.
    pub fn setup(&self, session: &Session, settings: &gio::Settings) {
        self.imp().setup(session, settings);
    }

    /// Fige l'écran sur une étape, sans tenir compte de la session : pour
    /// vérifier un état difficile à provoquer. `false` si l'étape est inconnue.
    #[cfg(debug_assertions)]
    pub fn preview(&self, name: &str) -> bool {
        self.imp().preview(name)
    }
}
