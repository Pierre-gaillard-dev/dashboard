// Client de l'API, généré depuis le contrat OpenAPI : ne pas modifier à la main
// (voir openapi-to-rust.toml). L'app n'appelle qu'une partie de ses méthodes.
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
mod api;
mod application;
mod config;
mod dates;
mod demo;
#[cfg(debug_assertions)]
mod dev;
mod fonts;
mod models;
mod navigation;
mod pages;
mod services;
mod settings;
mod shell;
mod shortcuts;
#[cfg(test)]
mod testing;
mod tokens;
mod ui;
mod window;

use gtk::prelude::*;
use gtk::{gio, glib};

fn main() -> glib::ExitCode {
    gio::resources_register_include!("overkill.gresource")
        .expect("les ressources embarquées sont valides");

    application::Application::new().run()
}
