//! L'application : son cycle de vie, ses actions et son thème.

use std::cell::OnceCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::config::APP_ID;
use crate::window::Window;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Application {
        pub(super) settings: OnceCell<gio::Settings>,
    }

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
            app.follow_color_scheme();
        }

        fn activate(&self) {
            self.parent_activate();
            let app = self.obj();
            let window = app
                .active_window()
                .unwrap_or_else(|| Window::new(&app).upcast());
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
        #[allow(unused_mut)]
        let mut flags = gio::ApplicationFlags::empty();
        // Une capture de développement ne doit pas réveiller l'instance déjà ouverte.
        #[cfg(debug_assertions)]
        if crate::dev::wants_own_instance() {
            flags |= gio::ApplicationFlags::NON_UNIQUE;
        }

        glib::Object::builder()
            .property("application-id", APP_ID)
            .property("flags", flags)
            .build()
    }

    /// Les préférences de l'app sur cet appareil.
    pub fn settings(&self) -> &gio::Settings {
        self.imp().settings.get_or_init(crate::settings::load)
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

    /// Applique le thème enregistré, puis le suit à chaque changement.
    fn follow_color_scheme(&self) {
        let settings = self.settings();
        self.apply_color_scheme(&settings.string("color-scheme"));
        settings.connect_changed(
            Some("color-scheme"),
            glib::clone!(
                #[weak(rename_to = app)]
                self,
                move |settings, key| {
                    // L'ancien thème s'efface en fondu au lieu de sauter.
                    for window in app.windows() {
                        if let Some(window) = window.downcast_ref::<Window>() {
                            window.fade_from_current_look();
                        }
                    }
                    app.apply_color_scheme(&settings.string(key));
                }
            ),
        );
    }

    fn setup_actions(&self) {
        let quit = gio::ActionEntry::builder("quit")
            // Fermer les fenêtres plutôt que couper l'app : chacune enregistre
            // sa taille en se fermant, et l'app s'arrête avec la dernière.
            .activate(|app: &Self, _, _| {
                for window in app.windows() {
                    window.close();
                }
            })
            .build();
        self.add_action_entries([quit]);

        // `app.color-scheme` lit et écrit directement la préférence.
        self.add_action(&self.settings().create_action("color-scheme"));

        self.set_accels_for_action("app.quit", &["<Control>q"]);
        self.set_accels_for_action("win.sidebar-collapsed", &["F9"]);
        self.set_accels_for_action("win.navigate::settings", &["<Control>comma"]);
    }
}
