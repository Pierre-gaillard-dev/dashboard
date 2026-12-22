//! L'application : son cycle de vie, ses actions et son thème.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::config::APP_ID;
use crate::window::Window;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Application;

    #[glib::object_subclass]
    impl ObjectSubclass for Application {
        const NAME: &'static str = "OverkillApplication";
        type Type = super::Application;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for Application {}

    impl ApplicationImpl for Application {
        fn startup(&self) {
            self.parent_startup();
            let app = self.obj();
            crate::fonts::register();
            app.setup_actions();
            // Le design system pose le thème clair par défaut.
            app.apply_color_scheme("clair");
        }

        fn activate(&self) {
            self.parent_activate();
            let app = self.obj();
            let window = app
                .active_window()
                .unwrap_or_else(|| Window::new(&*app).upcast());
            window.present();

            #[cfg(debug_assertions)]
            crate::dev::install(&app, &window);
        }
    }

    impl GtkApplicationImpl for Application {}
    impl AdwApplicationImpl for Application {}
}

glib::wrapper! {
    pub struct Application(ObjectSubclass<imp::Application>)
        @extends adw::Application, gtk::Application, gio::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl Application {
    pub fn new() -> Self {
        glib::Object::builder()
            .property("application-id", APP_ID)
            .build()
    }

    /// Applique un thème : `clair`, `nuit` ou `systeme`.
    pub fn apply_color_scheme(&self, name: &str) {
        let scheme = match name {
            "nuit" => adw::ColorScheme::ForceDark,
            "systeme" => adw::ColorScheme::Default,
            _ => adw::ColorScheme::ForceLight,
        };
        self.style_manager().set_color_scheme(scheme);
    }

    fn setup_actions(&self) {
        let quit = gio::ActionEntry::builder("quit")
            .activate(|app: &Self, _, _| app.quit())
            .build();

        // `app.color-scheme` : action à état, que le menu du compte pilotera.
        let color_scheme = gio::ActionEntry::builder("color-scheme")
            .parameter_type(Some(glib::VariantTy::STRING))
            .state("clair".to_variant())
            .activate(|app: &Self, action, parameter| {
                let Some(name) = parameter.and_then(|p| p.str()) else {
                    return;
                };
                app.apply_color_scheme(name);
                action.set_state(&name.to_variant());
            })
            .build();

        self.add_action_entries([quit, color_scheme]);
        self.set_accels_for_action("app.quit", &["<Control>q"]);
    }
}
