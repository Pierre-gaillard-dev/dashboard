//! La frise des projets : une ligne par projet, en cours ou terminé, et une
//! barre de son début à sa fin sur une échelle commune.

use chrono::NaiveDate;
use gtk::prelude::*;

use super::imp::ProjectsPage;
use super::plan::{self, Line};
use super::track::Track;

impl ProjectsPage {
    /// Redessine les repères et les lignes d'après les projets connus.
    pub(super) fn fill_timeline(&self, today: NaiveDate) {
        self.marks.clear();
        while let Some(child) = self.lines.first_child() {
            self.lines.remove(&child);
        }
        let frise = plan::frise(&self.known(), today);
        for mark in &frise.marks {
            let line = gtk::Box::default();
            line.add_css_class("mark-line");
            let label = gtk::Label::builder()
                .label(&mark.label)
                .valign(gtk::Align::Start)
                .build();
            label.add_css_class("mark-name");
            let both = gtk::Box::default();
            both.append(&line);
            both.append(&label);
            self.marks.place(&both, mark.at, false);
        }
        for line in &frise.lines {
            self.lines.append(&row(line));
        }
    }
}

/// La ligne d'un projet : son nom et sa période, puis sa barre. Un clic
/// ouvre le projet.
fn row(line: &Line) -> gtk::Button {
    // Le nom est coupé à la largeur de la colonne, pas à celle du texte.
    let label = |text: &str, class: &str| {
        let label = gtk::Label::builder()
            .label(text)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .max_width_chars(1)
            .build();
        label.add_css_class(class);
        label
    };
    let names = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .valign(gtk::Align::Center)
        .build();
    names.add_css_class("names");
    names.append(&label(&line.name, "name"));
    names.append(&label(&line.period, "period"));

    let track = Track::new(line);
    track.set_hexpand(true);
    track.set_valign(gtk::Align::Center);

    let content = gtk::Box::default();
    content.append(&names);
    content.append(&track);
    let row = gtk::Button::builder()
        .child(&content)
        .tooltip_text(format!("{}, {}", line.name, line.period))
        .action_name("win.navigate")
        .action_target(&format!("project/{}", line.id).to_variant())
        .build();
    row.add_css_class("frise-row");
    row
}
