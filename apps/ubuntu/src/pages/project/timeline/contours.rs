//! Les contours de la frise des terminés pendant sa première lecture : les
//! mois, puis une barre par ticket.

use gtk::prelude::*;

use crate::ui::skeleton::{bar, column, line, row, rule};

/// Où commence chaque barre et la part de largeur qu'elle prend.
const BARS: [(f64, f64); 7] = [
    (0.04, 0.22),
    (0.14, 0.30),
    (0.33, 0.18),
    (0.40, 0.34),
    (0.62, 0.16),
    (0.58, 0.30),
    (0.76, 0.18),
];

pub(super) fn contours() -> gtk::Widget {
    let months = row(0, (0..6).map(|_| line(60, 9)));
    if let Some(months) = months.downcast_ref::<gtk::Box>() {
        months.set_homogeneous(true);
    }
    months.set_margin_top(6);
    let bars = BARS
        .into_iter()
        .map(|(from, share)| bar(from, share, 34, 10));
    let frise = column(14, [months, rule()].into_iter().chain(bars));
    frise.set_valign(gtk::Align::Start);
    frise
}
