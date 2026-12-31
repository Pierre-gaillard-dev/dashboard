//! Ce que partagent les fenêtres en verre, et la fenêtre de confirmation.

use std::rc::Rc;

use adw::prelude::*;
use gtk::glib;

/// Une fenêtre en verre qui demande confirmation avant une action qui ne se
/// défait pas : un titre, une phrase, « Annuler » et le bouton de l'action,
/// en rouge. « Annuler » a le focus : Entrée ne confirme rien. `confirmed`
/// part une fois la fenêtre fermée.
pub fn confirm(
    title: &str,
    text: &str,
    action: &str,
    confirmed: impl Fn() + 'static,
) -> adw::Dialog {
    let heading = gtk::Label::builder()
        .label(title)
        .xalign(0.0)
        .wrap(true)
        .build();
    heading.add_css_class("confirm-title");
    let text = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .build();

    let cancel = gtk::Button::with_label("Annuler");
    cancel.add_css_class("btn");
    cancel.add_css_class("btn-ghost");
    let run = gtk::Button::with_label(action);
    run.add_css_class("btn");
    run.add_css_class("btn-danger");
    let buttons = gtk::Box::builder().halign(gtk::Align::End).build();
    buttons.add_css_class("confirm-buttons");
    buttons.append(&cancel);
    buttons.append(&run);

    let body = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    body.add_css_class("confirm-body");
    body.append(&heading);
    body.append(&text);
    body.append(&buttons);

    let dialog = adw::Dialog::builder()
        .title(title)
        .content_width(440)
        .child(&body)
        .build();
    dialog.add_css_class("confirm");
    dialog.set_focus(Some(&cancel));
    close_on_click_outside(&dialog);

    let close = |dialog: &adw::Dialog| {
        if dialog.root().is_some() {
            dialog.close();
        }
    };
    cancel.connect_clicked(glib::clone!(
        #[weak]
        dialog,
        move |_| close(&dialog)
    ));
    let confirmed = Rc::new(confirmed);
    run.connect_clicked(glib::clone!(
        #[weak]
        dialog,
        move |run| {
            // Un second clic ne relance pas l'action.
            run.set_sensitive(false);
            close(&dialog);
            confirmed();
        }
    ));
    dialog
}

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

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    fn button(root: &gtk::Widget, label: &str) -> Option<gtk::Button> {
        let mut child = root.first_child();
        while let Some(current) = child {
            if let Some(button) = current.downcast_ref::<gtk::Button>()
                && button.label().as_deref() == Some(label)
            {
                return Some(button.clone());
            }
            if let Some(found) = button(&current, label) {
                return Some(found);
            }
            child = current.next_sibling();
        }
        None
    }

    #[gtk::test]
    fn the_action_waits_for_its_button() {
        crate::testing::init_widgets();
        let runs = Rc::new(Cell::new(0));
        let dialog = confirm(
            "Supprimer « Tâche » ?",
            "C'est définitif.",
            "Supprimer",
            {
                let runs = runs.clone();
                move || runs.set(runs.get() + 1)
            },
        );
        let body = dialog.child().expect("la fenêtre a un contenu");
        let cancel = button(&body, "Annuler").expect("de quoi annuler");
        let run = button(&body, "Supprimer").expect("de quoi confirmer");
        assert!(run.has_css_class("btn-danger"));
        // « Annuler » a le focus à l'ouverture, et ne lance rien.
        assert_eq!(dialog.focus().as_ref(), Some(cancel.upcast_ref()));
        cancel.emit_clicked();
        assert_eq!(runs.get(), 0);

        run.emit_clicked();
        assert_eq!(runs.get(), 1);
        assert!(!run.is_sensitive());
    }
}
