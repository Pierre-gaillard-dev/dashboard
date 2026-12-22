//! La fenêtre : la coque (barre latérale, en-tête) et la pile des pages.
//!
//! Elle porte les actions de la coque :
//! - `win.navigate('<route>')` affiche une page ([`crate::navigation::Route`]) ;
//! - `win.sidebar-collapsed` et `win.projects-expanded` lisent et écrivent
//!   directement leur préférence.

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
        window.imp().setup(app.settings());
        window
    }
}
