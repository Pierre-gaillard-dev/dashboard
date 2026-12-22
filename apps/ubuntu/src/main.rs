mod application;
mod config;
mod window;

use gtk::prelude::*;
use gtk::{gio, glib};

fn main() -> glib::ExitCode {
    gio::resources_register_include!("overkill.gresource")
        .expect("les ressources embarquées sont valides");

    application::Application::new().run()
}
