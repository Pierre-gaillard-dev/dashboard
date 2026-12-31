//! La fenêtre « Connexion perdue » (`docs/chargement-et-erreurs.md`) : elle
//! s'ouvre quand une relecture échoue alors que la page a des données.
//!
//! « Continuer en lecture », comme Échap, la ferme pour toute la coupure :
//! « Hors ligne » reste sous le nom du compte. « Réessayer » lance l'action
//! `win.retry-link` et dit « Essai en cours » tant que l'essai dure. La
//! fenêtre de l'app la ferme quand le serveur répond.

use adw::prelude::*;
use chrono::{DateTime, Local};
use gtk::glib;

use crate::dates;
use crate::services::link::Link;

const TITLE: &str = "Connexion perdue";

/// Ce que dit la fenêtre : le serveur se tait, et de quand datent les
/// données. Un autre jour que `now` est nommé.
fn text(read_at: Option<DateTime<Local>>, now: DateTime<Local>) -> String {
    let silent = "Le serveur ne répond pas.";
    let Some(read_at) = read_at else {
        return silent.to_owned();
    };
    let hour = read_at.format("%-H h %M");
    if read_at.date_naive() == now.date_naive() {
        format!("{silent} Les données affichées datent de {hour}.")
    } else {
        let day = dates::long(read_at.date_naive(), now.date_naive());
        format!("{silent} Les données affichées datent du {day} à {hour}.")
    }
}

/// La fenêtre de la coupure que `link` vient d'apprendre.
pub fn dialog(link: &Link) -> adw::Dialog {
    let heading = gtk::Label::builder().label(TITLE).xalign(0.0).build();
    heading.add_css_class("confirm-title");
    let told = gtk::Label::builder()
        .label(text(link.read_at(), Local::now()))
        .xalign(0.0)
        .wrap(true)
        .build();

    let go_on = gtk::Button::with_label("Continuer en lecture");
    go_on.add_css_class("btn");
    go_on.add_css_class("btn-ghost");

    let icon = gtk::Image::from_icon_name("ph-arrow-clockwise-symbolic");
    icon.set_accessible_role(gtk::AccessibleRole::Presentation);
    let retry_label = gtk::Label::new(None);
    let content = gtk::Box::default();
    content.append(&icon);
    content.append(&retry_label);
    let retry = gtk::Button::builder()
        .child(&content)
        .action_name("win.retry-link")
        .build();
    retry.add_css_class("btn");
    retry.add_css_class("btn-primary");
    retry.add_css_class("retry");

    let buttons = gtk::Box::builder().halign(gtk::Align::End).build();
    buttons.add_css_class("confirm-buttons");
    buttons.append(&go_on);
    buttons.append(&retry);

    let body = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    body.add_css_class("confirm-body");
    body.append(&heading);
    body.append(&told);
    body.append(&buttons);

    let dialog = adw::Dialog::builder()
        .title(TITLE)
        .content_width(440)
        .child(&body)
        .build();
    dialog.add_css_class("confirm");
    dialog.add_css_class("lost");
    dialog.set_focus(Some(&retry));

    go_on.connect_clicked(glib::clone!(
        #[weak]
        dialog,
        move |_| {
            dialog.close();
        }
    ));

    // Le bouton suit l'essai, qu'il soit demandé ici, sous le nom du compte
    // ou par l'app elle-même.
    let follow = glib::clone!(
        #[weak]
        retry,
        #[weak]
        retry_label,
        move |link: &Link| {
            let retrying = link.retrying();
            retry_label.set_label(if retrying {
                "Essai en cours"
            } else {
                "Réessayer"
            });
            if retrying {
                retry.add_css_class("turning");
            } else {
                retry.remove_css_class("turning");
            }
        }
    );
    follow(link);
    let followed = link.connect_retrying_notify(follow);
    let followed = std::cell::Cell::new(Some(followed));
    dialog.connect_closed(glib::clone!(
        #[weak]
        link,
        move |_| {
            if let Some(followed) = followed.take() {
                link.disconnect(followed);
            }
        }
    ));
    dialog
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn at(day: u32, hour: u32, minute: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 12, day, hour, minute, 0)
            .single()
            .expect("l'heure existe")
    }

    #[test]
    fn the_window_tells_when_the_data_was_read() {
        assert_eq!(
            text(Some(at(31, 14, 32)), at(31, 15, 0)),
            "Le serveur ne répond pas. Les données affichées datent de 14 h 32."
        );
        assert_eq!(
            text(Some(at(31, 9, 5)), at(31, 15, 0)),
            "Le serveur ne répond pas. Les données affichées datent de 9 h 05."
        );
        // Lues un autre jour : le jour est nommé.
        assert_eq!(
            text(Some(at(30, 14, 32)), at(31, 8, 0)),
            "Le serveur ne répond pas. Les données affichées datent du 30 décembre à 14 h 32."
        );
        assert_eq!(text(None, at(31, 8, 0)), "Le serveur ne répond pas.");
    }
}
