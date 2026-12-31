//! Les raccourcis clavier de l'app : ceux que la rubrique Raccourcis des
//! paramètres écrit. Un raccourci n'y entre que s'il fonctionne.

/// Un raccourci : ce qu'il fait, et ses touches dans l'ordre.
pub struct Shortcut {
    pub label: &'static str,
    pub keys: &'static [&'static str],
}

pub const SHORTCUTS: [Shortcut; 6] = [
    Shortcut {
        label: "Ouvrir la recherche",
        keys: &["Ctrl", "K"],
    },
    Shortcut {
        label: "Nouveau ticket",
        keys: &["N"],
    },
    Shortcut {
        label: "Replier la barre latérale",
        keys: &["F9"],
    },
    Shortcut {
        label: "Ouvrir les paramètres",
        keys: &["Ctrl", ","],
    },
    Shortcut {
        label: "Afficher les raccourcis",
        keys: &["Ctrl", "?"],
    },
    Shortcut {
        label: "Fermer une fenêtre",
        keys: &["Échap"],
    },
];
