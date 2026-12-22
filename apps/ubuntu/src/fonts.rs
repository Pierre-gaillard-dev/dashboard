//! Déclare à Pango les polices embarquées (Inter, Montserrat).
//!
//! Pango ne charge une police que depuis un fichier : chaque police est donc
//! copiée des ressources vers le cache de l'utilisateur, puis ajoutée à la
//! table des polices de l'app. Rien n'est installé sur le système.

use std::fs;
use std::path::{Path, PathBuf};

use gtk::prelude::*;
use gtk::{gio, glib};

const FONTS: [&str; 2] = ["Inter-Variable.ttf", "Montserrat-Variable.ttf"];
const RESOURCES: &str = "/dev/overkill/Dashboard/fonts";

/// À appeler au démarrage, avant de créer la première fenêtre. Une police
/// qui ne se charge pas n'empêche pas l'app de démarrer : le texte retombe
/// sur la police du système.
pub fn register() {
    let directory = glib::user_cache_dir().join("overkill").join("fonts");
    let font_map = pangocairo::FontMap::default();

    for name in FONTS {
        let result = extract(name, &directory)
            .and_then(|path| font_map.add_font_file(path).map_err(|e| e.to_string()));
        if let Err(error) = result {
            glib::g_warning!("overkill", "police {name} indisponible : {error}");
        }
    }
}

/// Copie une police des ressources vers `directory`, sauf si elle y est déjà
/// à l'identique, et renvoie son chemin.
fn extract(name: &str, directory: &Path) -> Result<PathBuf, String> {
    let bytes = gio::resources_lookup_data(
        &format!("{RESOURCES}/{name}"),
        gio::ResourceLookupFlags::NONE,
    )
    .map_err(|e| e.to_string())?;

    let path = directory.join(name);
    let up_to_date = fs::read(&path).is_ok_and(|existing| existing == bytes.as_ref());
    if !up_to_date {
        fs::create_dir_all(directory).map_err(|e| e.to_string())?;
        fs::write(&path, &bytes).map_err(|e| e.to_string())?;
    }
    Ok(path)
}
