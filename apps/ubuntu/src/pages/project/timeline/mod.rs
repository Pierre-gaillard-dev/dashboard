//! La frise des terminés : le travail fini d'un projet, dans le temps
//! ([projets-et-tickets.md](../../../../docs/projets-et-tickets.md)).

mod contours;
mod imp;
mod panel;
mod plan;
mod row;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::services::board::Board;

glib::wrapper! {
    pub struct Timeline(ObjectSubclass<imp::Timeline>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Timeline {
    pub fn ensure_type() {
        <Self as glib::prelude::StaticType>::static_type();
    }

    /// Branche la frise sur les tickets du projet ouvert.
    pub fn setup(&self, board: &Board) {
        self.imp().setup(board);
    }

    /// Montre la période où `day` se trouve. `unfolded` : la carte à déplier
    /// sur ses sous-tickets terminés. `opened` : le ticket à ouvrir dans le
    /// panneau.
    pub fn show_day(&self, day: chrono::NaiveDate, unfolded: Option<&str>, opened: Option<&str>) {
        self.imp().show_day(day, unfolded, opened);
    }

    /// Ce qui suit l'ouverture d'un ticket dans le panneau.
    pub fn connect_opened(&self, run: impl Fn(&str) + 'static) {
        self.imp().opened_run.replace(Some(Box::new(run)));
    }

    /// Un autre projet : la période en cours, tout replié.
    pub fn reset(&self) {
        self.imp().reset();
    }
}
