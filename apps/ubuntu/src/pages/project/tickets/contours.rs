//! Les contours de l'onglet Tickets pendant sa première lecture : les deux
//! listes à gauche, un ticket ouvert à droite.

use gtk::prelude::*;

use crate::ui::skeleton::{column, disc, line, part, row, rule};

pub(super) fn contours() -> gtk::Widget {
    let lists = column(
        14,
        [
            section(64, &[(0.62, 0.26), (0.54, 0.30)]),
            section(
                56,
                &[(0.58, 0.22), (0.74, 0.25), (0.48, 0.20), (0.66, 0.22)],
            ),
        ],
    );
    lists.add_css_class("lists-contour");
    lists.set_size_request(394, -1);
    // Sans ça, ses lignes extensibles lui feraient prendre la place du détail.
    lists.set_hexpand(false);
    row(20, [lists, detail()])
}

/// Une liste : son nom, puis une ligne par ticket avec la part de largeur
/// de son nom et de sa feature.
fn section(name: i32, tickets: &[(f64, f64)]) -> gtk::Widget {
    let head = row(0, [line(name, 11)]);
    head.set_size_request(-1, 32);
    head.set_margin_start(14);
    let rows = tickets.iter().map(|(name, feature)| {
        let texts = column(7, [part(*name, 10), part(*feature, 8)]);
        texts.set_valign(gtk::Align::Center);
        texts.set_hexpand(true);
        let ticket = row(12, [disc(20), texts]);
        ticket.set_size_request(-1, 48);
        ticket.set_margin_start(12);
        ticket.set_margin_end(12);
        ticket
    });
    column(2, std::iter::once(head).chain(rows))
}

fn detail() -> gtk::Widget {
    let fields = [64, 58, 74, 92]
        .into_iter()
        .map(|value| column(9, [line(44, 8), line(value, 10)]));
    let subs = [0.46, 0.38, 0.42]
        .into_iter()
        .map(|name| row(12, [disc(18), part(name, 10)]));
    let detail = column(
        20,
        [
            row(12, [disc(24), part(0.52, 16)]),
            row(34, fields),
            rule(),
            column(12, [part(0.96, 10), part(0.88, 10), part(0.43, 10)]),
            line(96, 12),
        ]
        .into_iter()
        .chain(subs),
    );
    detail.add_css_class("glass-card");
    detail.add_css_class("detail-contour");
    detail.set_hexpand(true);
    detail
}
