//! Les contours de l'accueil pendant sa première lecture : les trois
//! chiffres, le système avec trois planètes, la courbe et trois tickets.

use gtk::prelude::*;

use super::curve::trace;
use super::plan;
use super::system::System;
use crate::ui::skeleton::{bar, block, column, disc, line, part, row};

/// La part de largeur du système et de la colonne de droite, en colonnes
/// d'une grille régulière : 1,45 pour 1.
pub(super) const SHARES: (i32, i32) = (29, 20);
/// `space-16`, entre deux cartes.
pub(super) const GAP: i32 = 16;

/// La largeur des deux lignes de chaque chiffre.
const FIGURES: [(i32, i32); 3] = [(66, 96), (58, 88), (124, 106)];
/// Les planètes montrées : leur place, leur taille et la largeur de leur nom.
const PLANETS: [(usize, i32, i32); 3] = [(0, 72, 104), (2, 46, 96), (1, 59, 66)];
/// La silhouette de la courbe.
const WAVE: [f64; 12] = [2.0, 1.4, 0.4, 2.6, 1.6, 1.5, 0.3, 3.6, 2.2, 0.4, 2.6, 4.0];
/// La part de largeur du titre et du projet de chaque ticket.
const TICKETS: [(f64, f64); 3] = [(0.56, 0.31), (0.45, 0.31), (0.40, 0.20)];

pub(super) fn contours() -> gtk::Widget {
    let figures = gtk::Box::builder().homogeneous(true).spacing(GAP).build();
    for (label, detail) in FIGURES {
        let texts = column(9, [line(label, 10), line(detail, 8)]);
        texts.set_valign(gtk::Align::Center);
        let number = block(24, 30, 6);
        number.set_valign(gtk::Align::Center);
        let figure = row(14, [number, texts]);
        // La hauteur du chiffre : la carte ne bouge pas à l'arrivée.
        figure.set_size_request(-1, 40);
        figures.append(&card("figure", figure));
    }

    let grid = gtk::Grid::builder()
        .column_homogeneous(true)
        .row_spacing(GAP)
        .vexpand(true)
        .build();
    let (wide, narrow) = SHARES;
    grid.attach(&card("system-card", system()), 0, 0, wide, 2);
    for (place, shapes) in [(0, chart()), (1, tickets())] {
        let card = card("side-card", shapes);
        card.set_vexpand(place == 1);
        grid.attach(&card, wide, place, narrow, 1);
    }

    let page = gtk::Box::new(gtk::Orientation::Vertical, GAP);
    page.append(&figures);
    page.append(&grid);
    page.upcast()
}

fn card(class: &str, shapes: gtk::Widget) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
    card.add_css_class("glass-card");
    card.add_css_class(class);
    card.append(&shapes);
    card
}

fn system() -> gtk::Widget {
    let system = System::contours();
    system.set_hexpand(true);
    system.set_vexpand(true);
    system.place(&disc(88), plan::centre(), 88);
    for (place, size, name) in PLANETS {
        let (planet, name) = (disc(size), line(name, 10));
        planet.set_halign(gtk::Align::Center);
        name.set_halign(gtk::Align::Center);
        if let Some(at) = plan::place(place) {
            system.place(&column(12, [planet, name]), at, size);
        }
    }
    system.upcast()
}

fn chart() -> gtk::Widget {
    let wave = gtk::DrawingArea::builder()
        .content_height(108)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    wave.set_draw_func(|area, cairo, width, height| {
        let color = area.color();
        cairo.set_source_rgba(
            color.red().into(),
            color.green().into(),
            color.blue().into(),
            color.alpha().into(),
        );
        cairo.set_line_width(4.0);
        cairo.set_line_cap(gtk::cairo::LineCap::Round);
        let frame = (2.0, 8.0, f64::from(width) - 4.0, f64::from(height) - 16.0);
        trace(cairo, &WAVE, 4.0, frame);
        // Un dessin qui échoue laisse la courbe vide.
        let _ = cairo.stroke();
    });
    column(14, [title(125), wave.upcast(), bar(0.0, 1.0, 6, 3)])
}

/// Le titre d'une carte, dans la hauteur de sa ligne de texte.
fn title(width: i32) -> gtk::Widget {
    let title = line(width, 10);
    title.set_margin_top(5);
    title.set_margin_bottom(5);
    title
}

fn tickets() -> gtk::Widget {
    let rows = TICKETS.into_iter().map(|(title, project)| {
        let texts = column(8, [part(title, 10), part(project, 8)]);
        texts.set_hexpand(true);
        texts.set_valign(gtk::Align::Center);
        let ticket = row(12, [disc(18), texts]);
        ticket.set_size_request(-1, 54);
        ticket
    });
    column(4, [title(86), column(0, rows)])
}
