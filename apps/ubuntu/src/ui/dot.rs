//! Une pastille ronde d'une couleur donnée par les données (un label de
//! projet), donc hors des tokens.

use gtk::gdk;
use gtk::prelude::*;

/// `color` s'écrit `#RRGGBB`. Une couleur illisible donne une pastille vide.
pub fn dot(color: &str, size: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .valign(gtk::Align::Center)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    let Ok(color) = gdk::RGBA::parse(color) else {
        return area;
    };
    area.set_draw_func(move |_, cairo, width, height| {
        let radius = f64::from(width.min(height)) / 2.0;
        cairo.set_source_rgba(
            color.red().into(),
            color.green().into(),
            color.blue().into(),
            color.alpha().into(),
        );
        cairo.arc(
            f64::from(width) / 2.0,
            f64::from(height) / 2.0,
            radius,
            0.0,
            std::f64::consts::TAU,
        );
        // Un dessin qui échoue laisse la pastille vide.
        let _ = cairo.fill();
    });
    area
}
