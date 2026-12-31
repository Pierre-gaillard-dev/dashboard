//! Les contours de la liste des projets pendant sa première lecture : trois
//! cartes, deux par ligne.

use gtk::prelude::*;

use crate::ui::skeleton::{column, disc, line, part, row};

/// Pour chaque carte, la part de largeur de son nom puis de ses deux
/// tickets en cours.
const CARDS: [(f64, f64, f64); 3] = [(0.40, 0.46, 0.40), (0.24, 0.32, 0.0), (0.44, 0.20, 0.0)];

pub(super) fn contours() -> gtk::Widget {
    let grid = gtk::Grid::builder()
        .column_homogeneous(true)
        .column_spacing(18)
        .row_spacing(18)
        .valign(gtk::Align::Start)
        .build();
    for (place, (name, first, second)) in (0..).zip(CARDS) {
        grid.attach(&card(name, first, second), place % 2, place / 2, 1, 1);
    }
    grid.upcast()
}

fn card(name: f64, first: f64, second: f64) -> gtk::Widget {
    let planet = disc(128);
    planet.set_halign(gtk::Align::End);
    planet.set_valign(gtk::Align::Start);
    planet.set_margin_top(22);
    planet.set_margin_end(28);
    let cover = gtk::Overlay::builder()
        .height_request(104)
        .overflow(gtk::Overflow::Hidden)
        .build();
    cover.add_css_class("cover");
    cover.add_overlay(&planet);

    let body = column(
        20,
        [
            row(20, [part(name, 13), line(90, 8)]),
            part(first, 10),
            part(second, 10),
        ],
    );
    body.add_css_class("card-body");

    let card = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .overflow(gtk::Overflow::Hidden)
        .height_request(230)
        .build();
    card.add_css_class("glass-card");
    card.append(&cover);
    card.append(&body);
    card.upcast()
}
