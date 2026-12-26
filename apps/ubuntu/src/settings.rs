//! Préférences de l'app, gardées par GSettings (dconf).
//!
//! Le schéma est décrit dans `data/dev.overkill.Dashboard.gschema.xml`. S'il
//! est installé sur le système, on l'utilise. Sinon (lancement par Cargo), sa
//! version compilée, embarquée dans le binaire, est copiée dans le cache de
//! l'utilisateur : GSettings ne lit un schéma que depuis un dossier.

use std::fs;

use gtk::{gio, glib};

use crate::config::APP_ID;

const COMPILED_SCHEMA: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/schemas/gschemas.compiled"));

pub fn load() -> gio::Settings {
    let system = gio::SettingsSchemaSource::default();
    let schema = system
        .as_ref()
        .and_then(|source| source.lookup(APP_ID, true))
        .unwrap_or_else(embedded_schema);
    gio::Settings::new_full(&schema, None::<&gio::SettingsBackend>, None)
}

fn embedded_schema() -> gio::SettingsSchema {
    let directory = glib::user_cache_dir().join("overkill").join("schemas");
    let path = directory.join("gschemas.compiled");
    if fs::read(&path).map_or(true, |existing| existing != COMPILED_SCHEMA) {
        fs::create_dir_all(&directory).expect("création du dossier de cache des schémas");
        fs::write(&path, COMPILED_SCHEMA).expect("écriture du schéma des préférences");
    }

    gio::SettingsSchemaSource::from_directory(
        &directory,
        gio::SettingsSchemaSource::default().as_ref(),
        false,
    )
    .expect("le schéma embarqué est lisible")
    .lookup(APP_ID, false)
    .expect("le schéma embarqué décrit l'app")
}

/// Des préférences à leurs valeurs par défaut, qui ne touchent pas à celles
/// de l'utilisateur.
#[cfg(test)]
pub fn in_memory() -> gio::Settings {
    let schema = gio::SettingsSchemaSource::from_directory(
        concat!(env!("OUT_DIR"), "/schemas"),
        None,
        false,
    )
    .expect("le schéma compilé est lisible")
    .lookup(APP_ID, false)
    .expect("le schéma compilé décrit l'app");
    gio::Settings::new_full(&schema, Some(&gio::memory_settings_backend_new()), None)
}
