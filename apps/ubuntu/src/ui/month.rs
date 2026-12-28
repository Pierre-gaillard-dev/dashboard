//! Un mois de calendrier : son titre, deux flèches et une grille de jours,
//! lundi en premier. Le widget ne garde pas de date : il montre celle qu'on
//! lui donne et dit quel jour a été choisi.

use std::cell::{Cell, RefCell};

use chrono::{Datelike, Days, Months, NaiveDate};
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::dates;

/// Les jours de la semaine, en tête de la grille.
const WEEKDAYS: [(&str, &str); 7] = [
    ("L", "lundi"),
    ("M", "mardi"),
    ("M", "mercredi"),
    ("J", "jeudi"),
    ("V", "vendredi"),
    ("S", "samedi"),
    ("D", "dimanche"),
];

/// Les jours affichés pour un mois : des semaines entières, du lundi qui
/// précède ou ouvre le mois au dimanche qui le ferme ou le suit.
pub fn days(month: NaiveDate) -> Vec<NaiveDate> {
    let first = month.with_day(1).unwrap_or(month);
    let start = dates::monday(first);
    let next = first + Months::new(1);
    let mut days = Vec::new();
    let mut day = start;
    while day < next || days.len() % 7 != 0 {
        days.push(day);
        day = day + Days::new(1);
    }
    days
}

/// Ce que fait le choix d'un jour.
type Picked = Box<dyn Fn(NaiveDate)>;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Month {
        pub title: gtk::Label,
        pub grid: gtk::Grid,
        /// Le premier jour du mois affiché.
        pub month: Cell<Option<NaiveDate>>,
        pub selected: Cell<Option<NaiveDate>>,
        /// Les jours d'avant ne se choisissent pas.
        pub earliest: Cell<Option<NaiveDate>>,
        pub today: Cell<Option<NaiveDate>>,
        pub picked: RefCell<Option<Picked>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Month {
        const NAME: &'static str = "OverkillMonth";
        type Type = super::Month;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("month");
        }
    }

    impl ObjectImpl for Month {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.set_orientation(gtk::Orientation::Vertical);

            self.title.set_xalign(0.0);
            self.title.set_hexpand(true);
            self.title.add_css_class("month-title");
            let head = gtk::Box::default();
            head.add_css_class("month-head");
            head.append(&self.title);
            for (tooltip, class, step) in [
                ("Mois précédent", "previous", -1),
                ("Mois suivant", "next", 1),
            ] {
                let arrow = gtk::Button::builder()
                    .icon_name("ph-caret-right-symbolic")
                    .tooltip_text(tooltip)
                    .build();
                arrow.add_css_class("btn-quiet");
                arrow.add_css_class(class);
                arrow.connect_clicked(glib::clone!(
                    #[weak]
                    obj,
                    move |_| obj.step(step)
                ));
                head.append(&arrow);
            }
            obj.append(&head);

            self.grid.set_column_homogeneous(true);
            self.grid.add_css_class("days");
            obj.append(&self.grid);
        }
    }

    impl WidgetImpl for Month {}
    impl BoxImpl for Month {}
}

glib::wrapper! {
    pub struct Month(ObjectSubclass<imp::Month>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Default for Month {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Month {
    /// Ce que fait le choix d'un jour.
    pub fn connect_picked(&self, run: impl Fn(NaiveDate) + 'static) {
        self.imp().picked.replace(Some(Box::new(run)));
    }

    /// Montre le mois de `selected`, ou celui de `fallback` sans jour choisi.
    /// Les jours d'avant `earliest` ne se choisissent pas.
    pub fn show(
        &self,
        selected: Option<NaiveDate>,
        earliest: Option<NaiveDate>,
        fallback: NaiveDate,
        today: NaiveDate,
    ) {
        let imp = self.imp();
        imp.selected.set(selected);
        imp.earliest.set(earliest);
        imp.today.set(Some(today));
        imp.month.set(selected.unwrap_or(fallback).with_day(1));
        self.render();
    }

    /// Le premier jour du mois affiché.
    pub fn month(&self) -> Option<NaiveDate> {
        self.imp().month.get()
    }

    /// Avance ou recule de `months` mois.
    pub fn step(&self, months: i32) {
        let imp = self.imp();
        let Some(month) = imp.month.get() else {
            return;
        };
        let moved = if months < 0 {
            month.checked_sub_months(Months::new(months.unsigned_abs()))
        } else {
            month.checked_add_months(Months::new(months.unsigned_abs()))
        };
        imp.month.set(moved.or(Some(month)));
        self.render();
    }

    /// Fait comme un clic sur ce jour.
    pub fn pick(&self, day: NaiveDate) {
        let imp = self.imp();
        if imp.earliest.get().is_some_and(|earliest| day < earliest) {
            return;
        }
        if let Some(picked) = imp.picked.borrow().as_ref() {
            picked(day);
        }
    }

    fn render(&self) {
        let imp = self.imp();
        let Some(month) = imp.month.get() else {
            return;
        };
        let today = imp.today.get().unwrap_or(month);
        // Le titre porte toujours son année : la période d'un projet en couvre plusieurs.
        let name = dates::month(month, month);
        imp.title.set_label(&format!("{name} {}", month.year()));

        while let Some(child) = imp.grid.first_child() {
            imp.grid.remove(&child);
        }
        for (column, (letter, name)) in WEEKDAYS.iter().enumerate() {
            let head = gtk::Label::new(Some(letter));
            head.add_css_class("weekday");
            head.update_property(&[gtk::accessible::Property::Label(name)]);
            imp.grid.attach(&head, column as i32, 0, 1, 1);
        }
        for (rank, day) in days(month).into_iter().enumerate() {
            let button = gtk::Button::with_label(&day.day().to_string());
            button.add_css_class("day");
            let long = dates::long(day, day);
            button.update_property(&[gtk::accessible::Property::Label(&format!(
                "{long} {}",
                day.year()
            ))]);
            if imp.selected.get() == Some(day) {
                button.add_css_class("selected");
                button.update_state(&[gtk::accessible::State::Pressed(
                    gtk::AccessibleTristate::True,
                )]);
            }
            if day == today {
                button.add_css_class("today");
            }
            if day.month() != month.month() {
                button.add_css_class("outside");
            }
            if imp.earliest.get().is_some_and(|earliest| day < earliest) {
                button.set_sensitive(false);
            }
            button.connect_clicked(glib::clone!(
                #[weak(rename_to = month)]
                self,
                move |_| month.pick(day)
            ));
            imp.grid
                .attach(&button, (rank % 7) as i32, (rank / 7) as i32 + 1, 1, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn a_month_is_shown_as_whole_weeks_from_monday() {
        // Décembre 2026 commence un mardi et finit un jeudi.
        let december = days(day(2026, 12, 15));
        assert_eq!(december.len(), 35);
        assert_eq!(december[0], day(2026, 11, 30));
        assert_eq!(december[34], day(2027, 1, 3));

        // Février 2027 commence un lundi et tient en quatre semaines.
        let february = days(day(2027, 2, 1));
        assert_eq!(february.len(), 28);
        assert_eq!(february[0], day(2027, 2, 1));

        // Août 2026 commence un samedi : six semaines.
        assert_eq!(days(day(2026, 8, 31)).len(), 42);
    }
}
