//! La période du projet : son début, sa fin, et le panneau qui les choisit
//! dans un calendrier.

use chrono::NaiveDate;
use gtk::glib;
use gtk::prelude::*;

use super::imp::InfosTab;
use crate::dates;
use crate::models::{Change, ProjectInfo};

/// La période après le choix d'un jour. Un début posé après la fin retire
/// la fin ; une fin ne précède pas le début.
pub(super) fn picked(
    started: Option<NaiveDate>,
    ended: Option<NaiveDate>,
    day: NaiveDate,
    end: bool,
) -> Option<(Option<NaiveDate>, Option<NaiveDate>)> {
    if end {
        if started.is_some_and(|started| day < started) {
            return None;
        }
        return Some((started, Some(day)));
    }
    Some((Some(day), ended.filter(|ended| *ended >= day)))
}

impl InfosTab {
    pub(super) fn setup_period(&self) {
        self.period_panel.connect_show(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                imp.start_field.set_active(true);
                imp.show_period();
            }
        ));
        for field in [&*self.start_field, &*self.end_field] {
            field.connect_toggled(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |field| {
                    if field.is_active() {
                        imp.show_period();
                    }
                }
            ));
        }
        self.month.connect_picked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |day| imp.pick_day(day)
        ));
    }

    /// Le jour choisi dans le calendrier devient le début ou la fin, selon
    /// le champ ouvert. Il s'applique tout de suite.
    pub(super) fn pick_day(&self, day: NaiveDate) {
        let (started, ended) = {
            let info = self.info.borrow();
            (info.started, info.ended)
        };
        if let Some((start, end)) = picked(started, ended, day, self.end_field.is_active()) {
            self.apply(Change::Period { start, end });
        }
    }

    /// « Projet en cours, sans fin ».
    pub(super) fn set_ongoing(&self) {
        let start = self.info.borrow().started;
        self.apply(Change::Period { start, end: None });
    }

    /// Les deux champs du panneau, et le calendrier au mois du jour choisi.
    fn show_period(&self) {
        let (started, ended) = {
            let info = self.info.borrow();
            (info.started, info.ended)
        };
        let written = |day: Option<NaiveDate>, none: &str| {
            day.map(dates::short_dated)
                .unwrap_or_else(|| none.to_owned())
        };
        self.start_value.set_label(&written(started, "Choisir"));
        self.end_value.set_label(&written(ended, "En cours"));

        let end = self.end_field.is_active();
        self.ongoing.set_visible(end);
        let (selected, earliest) = if end {
            (ended, started)
        } else {
            (started, None)
        };
        let today = self.today();
        self.month
            .show(selected, earliest, started.unwrap_or(today), today);
    }

    pub(super) fn fill_period(&self, info: &ProjectInfo) {
        let written = |day: Option<NaiveDate>, none: &str| {
            day.map(dates::long_dated)
                .unwrap_or_else(|| none.to_owned())
        };
        self.started
            .set_label(&written(info.started, "Non renseigné"));
        self.ended.set_label(&written(info.ended, "En cours"));
        if self.period_panel.is_visible() {
            self.show_period();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    #[test]
    fn a_period_stays_in_order() {
        let (start, end) = (Some(day(11, 2)), Some(day(12, 15)));
        // Un début avant la fin la garde, après elle la retire.
        assert_eq!(
            picked(start, end, day(12, 1), false),
            Some((Some(day(12, 1)), end))
        );
        assert_eq!(picked(start, end, day(12, 15), false), Some((end, end)));
        assert_eq!(
            picked(start, end, day(12, 16), false),
            Some((Some(day(12, 16)), None))
        );
        // Une fin ne précède pas le début, mais peut tomber le même jour.
        assert_eq!(picked(start, None, day(11, 1), true), None);
        assert_eq!(picked(start, None, day(11, 2), true), Some((start, start)));
        // Sans début, toute fin est possible.
        assert_eq!(
            picked(None, None, day(3, 1), true),
            Some((None, Some(day(3, 1))))
        );
    }
}
