//! La zone de texte qui remplace un texte long modifié sur place.

use gtk::prelude::*;
use gtk::{gdk, glib};

/// Ctrl Entrée enregistre, Échap annule.
pub fn connect_keys(view: &gtk::TextView, save: impl Fn() + 'static, cancel: impl Fn() + 'static) {
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, modifiers| {
        let enter = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter);
        if enter && modifiers.contains(gdk::ModifierType::CONTROL_MASK) {
            save();
            return glib::Propagation::Stop;
        }
        if key == gdk::Key::Escape {
            cancel();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    view.add_controller(keys);
}

/// Le texte saisi, sans les blancs qui l'entourent.
pub fn content(view: &gtk::TextView) -> String {
    let buffer = view.buffer();
    buffer
        .text(&buffer.start_iter(), &buffer.end_iter(), false)
        .trim()
        .to_owned()
}
