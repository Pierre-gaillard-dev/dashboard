//! Ce que partagent les fenêtres en verre.

use adw::prelude::*;
use gtk::glib;

/// Ferme `dialog` sur un clic à côté de sa feuille, comme Échap.
pub fn close_on_click_outside(dialog: &impl IsA<adw::Dialog>) {
    let click = gtk::GestureClick::new();
    click.connect_released(glib::clone!(
        #[weak(rename_to = dialog)]
        dialog.as_ref(),
        move |_, _, x, y| {
            if outside(&dialog, x, y) {
                dialog.close();
            }
        }
    ));
    dialog.as_ref().add_controller(click);
}

/// Le point visé est hors de la feuille de la fenêtre : sur le voile.
fn outside(dialog: &adw::Dialog, x: f64, y: f64) -> bool {
    let mut under = dialog.pick(x, y, gtk::PickFlags::DEFAULT);
    while let Some(current) = under {
        if current.css_name() == "sheet" {
            return false;
        }
        under = current.parent();
    }
    true
}
