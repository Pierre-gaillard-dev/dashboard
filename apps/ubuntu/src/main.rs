mod application;
mod config;
mod demo;
#[cfg(debug_assertions)]
mod dev;
mod fonts;
mod models;
mod navigation;
mod pages;
mod settings;
mod shell;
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
