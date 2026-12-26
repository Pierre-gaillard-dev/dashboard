//! La fenêtre : la bienvenue et la connexion tant que personne n'est connecté,
//! puis la coque (barre latérale, en-tête) et la pile des pages.
//!
//! Elle porte les actions de la coque :
//! - `win.navigate('<route>')` affiche une page ([`crate::navigation::Route`]) ;
//! - `win.sidebar-collapsed` et `win.projects-expanded` lisent et écrivent
//!   directement leur préférence.
//!
//! Un changement de thème se fait en fondu : voir [`Window::fade_from_current_look`].

mod imp;

use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use crate::application::Application;

glib::wrapper! {
    pub struct Window(ObjectSubclass<imp::Window>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
                    gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl Window {
    pub fn new(app: &Application) -> Self {
        let window: Self = glib::Object::builder().property("application", app).build();
        window.imp().setup(app);
        window
    }

    /// Fige la bienvenue et la connexion sur une étape, pour la vérifier.
    /// `false` si l'étape est inconnue.
    #[cfg(debug_assertions)]
    pub fn preview_onboarding(&self, step: &str) -> bool {
        self.imp().preview_onboarding(step)
    }

    /// Fige l'image actuelle de la fenêtre et la fait fondre. À appeler juste
    /// avant un changement de thème : l'ancien s'efface au lieu de sauter.
    pub fn fade_from_current_look(&self) {
        self.imp().fade_from_current_look();
    }
}
