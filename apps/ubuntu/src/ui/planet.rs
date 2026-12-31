//! La couleur d'un projet sur un widget : sa planète, le fond de son image.

use gtk::prelude::*;

/// Donne à un widget la couleur `color` d'un projet, sous la forme d'une
/// classe `<kind>-<color>` : `planet-blue`, `cover-teal`. La classe d'une
/// autre couleur est retirée.
pub fn tint(widget: &impl IsA<gtk::Widget>, kind: &str, color: &str) {
    let prefix = format!("{kind}-");
    for class in widget.css_classes() {
        if class.starts_with(&prefix) {
            widget.remove_css_class(&class);
        }
    }
    if !color.is_empty() {
        widget.add_css_class(&format!("{prefix}{color}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gtk::test]
    fn a_tint_replaces_the_one_before() {
        let planet = gtk::Box::default();
        planet.add_css_class("planet");
        tint(&planet, "planet", "blue");
        tint(&planet, "planet", "olive");
        assert!(planet.has_css_class("planet") && planet.has_css_class("planet-olive"));
        assert!(!planet.has_css_class("planet-blue"));
        tint(&planet, "planet", "");
        assert!(planet.has_css_class("planet") && !planet.has_css_class("planet-olive"));
    }
}
