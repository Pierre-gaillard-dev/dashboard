//! Ce que partagent les formulaires : l'erreur écrite sous un champ.

use gtk::prelude::*;

/// Affiche ou efface l'erreur écrite sous un champ. Un lecteur d'écran
/// l'annonce quand elle apparaît.
pub fn tell(error: &gtk::Label, text: Option<&str>) {
    error.set_label(text.unwrap_or_default());
    error.set_visible(text.is_some());
    if let Some(text) = text {
        error.announce(text, gtk::AccessibleAnnouncementPriority::Medium);
    }
}
