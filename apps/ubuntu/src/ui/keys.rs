//! Les touches d'un raccourci, côte à côte : « Ctrl » « K ».

use gtk::prelude::*;

/// Une touche par élément de `keys`, dans l'ordre où elles se pressent.
pub fn keys(keys: &[&str]) -> gtk::Widget {
    let row = gtk::Box::builder().valign(gtk::Align::Center).build();
    row.add_css_class("keys");
    for key in keys {
        let label = gtk::Label::new(Some(key));
        label.add_css_class("key");
        row.append(&label);
    }
    // Un lecteur d'écran lit le raccourci d'un trait.
    row.update_property(&[gtk::accessible::Property::Label(&keys.join(" "))]);
    row.upcast()
}
