//! Ce dont un test de widget a besoin avant de créer le sien.

use std::sync::Once;

use gtk::gio;

/// Initialise GTK et libadwaita, et charge les gabarits de l'app. Un test de
/// widget passe par `#[gtk::test]` et a besoin d'un écran.
pub fn init_widgets() {
    static RESOURCES: Once = Once::new();
    adw::init().expect("un écran est disponible");
    RESOURCES.call_once(|| {
        gio::resources_register_include!("overkill.gresource")
            .expect("les ressources sont lisibles");
    });
}
