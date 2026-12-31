//! La période du projet : son début, sa fin, et le panneau qui les choisit
//! dans un calendrier.

use adw::prelude::*;
use chrono::NaiveDate;
use gtk::glib;
use gtk::subclass::prelude::*;

use super::super::finish::FinishProjectDialog;
use super::imp::{InfosTab, Job};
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

/// Choisir `day` comme fin termine le projet : le jour est aujourd'hui ou
/// passé, et le projet était encore en cours.
pub(super) fn finishes(ended: Option<NaiveDate>, day: NaiveDate, today: NaiveDate) -> bool {
    day <= today && !ended.is_some_and(|ended| ended <= today)
}

/// Ce que dit le toast une fois le projet terminé.
pub(super) fn finished_text(archived: usize) -> String {
    match archived {
        0 => "Projet terminé".to_owned(),
        1 => "Projet terminé, un ticket archivé".to_owned(),
        count => format!("Projet terminé, {count} tickets archivés"),
    }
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
        let Some((start, end)) = picked(started, ended, day, self.end_field.is_active()) else {
            return;
        };
        // Une fin qui termine le projet demande d'abord quoi faire des
        // tickets encore ouverts. La date attend la réponse.
        if self.end_field.is_active()
            && finishes(ended, day, self.today())
            && let Some((todo, doing)) = self.open_tickets()
            && self.ask_finish(day, todo, doing)
        {
            return;
        }
        self.apply(Change::Period { start, end });
    }

    /// Les tickets à faire et en cours du projet affiché, s'il en reste.
    fn open_tickets(&self) -> Option<(usize, usize)> {
        let board = self.board.get()?;
        if board.project() != *self.project.borrow() {
            return None;
        }
        let (todo, doing) = (board.todo().n_items(), board.doing().n_items());
        (todo + doing > 0).then_some((todo as usize, doing as usize))
    }

    /// Ouvre la fenêtre « Terminer le projet ? ». Fermée sans réponse, elle
    /// laisse le projet en cours. Rend `false` si le projet n'est plus connu :
    /// rien n'est demandé.
    fn ask_finish(&self, day: NaiveDate, todo: usize, doing: usize) -> bool {
        let project = self.target().and_then(|(projects, id)| projects.find(&id));
        let Some(project) = project else {
            return false;
        };
        self.period_panel.popdown();
        let dialog = FinishProjectDialog::new(&project.name(), &project.color(), todo, doing);
        dialog.connect_confirmed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |archive| imp.finish(day, archive)
        ));
        // Hors d'une fenêtre, dans un test, rien ne peut la montrer.
        if self.obj().root().is_some() {
            dialog.present(Some(&*self.obj()));
        }
        self.question.replace(Some(dialog));
        true
    }

    /// Termine le projet à `day` : la fiche le montre, puis l'API enregistre
    /// la date et archive les tickets ouverts si c'est demandé.
    pub(super) fn finish(&self, day: NaiveDate, archive: bool) {
        self.question.replace(None);
        let mut info = self.info.borrow().clone();
        let before = info.ended;
        info.ended = Some(day);
        self.fill(&info);
        self.enqueue(Job::Finish {
            end: day,
            archive,
            before,
        });
    }

    /// Le projet vient d'être terminé : le toast le dit, et « Annuler »
    /// remettra la date et les tickets comme avant.
    pub(super) async fn finished(&self, id: &str, before: Option<NaiveDate>, tickets: Vec<String>) {
        if !tickets.is_empty() {
            self.refresh_board(id).await;
        }
        if !self.shows(id) {
            return;
        }
        self.removed.replace(None);
        self.toast.show(&finished_text(tickets.len()), true, true);
        self.finish_undo.replace(Some((before, tickets)));
    }

    /// « Annuler » après la fin du projet. Rend `false` s'il n'y a pas de
    /// fin à défaire.
    pub(super) fn undo_finish(&self) -> bool {
        let Some((end, tickets)) = self.finish_undo.take() else {
            return false;
        };
        let mut info = self.info.borrow().clone();
        info.ended = end;
        self.fill(&info);
        self.enqueue(Job::Reopen { end, tickets });
        true
    }

    /// Relit les tickets du projet : la fin du projet en a archivé, ou son
    /// annulation les a ressortis.
    pub(super) async fn refresh_board(&self, id: &str) {
        if let Some(board) = self.board.get()
            && board.project().as_deref() == Some(id)
        {
            board.refresh().await;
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
    fn an_end_today_or_before_finishes_a_project_still_going() {
        let today = day(12, 15);
        assert!(finishes(None, today, today));
        assert!(finishes(None, day(12, 1), today));
        // Une fin à venir ne termine rien, même à la place d'une autre.
        assert!(!finishes(None, day(12, 16), today));
        assert!(finishes(Some(day(12, 31)), day(12, 10), today));
        // Un projet déjà terminé change de date sans question.
        assert!(!finishes(Some(day(12, 1)), day(12, 10), today));
        assert!(!finishes(Some(today), day(12, 10), today));
    }

    #[test]
    fn the_toast_tells_how_many_tickets_were_archived() {
        assert_eq!(finished_text(0), "Projet terminé");
        assert_eq!(finished_text(1), "Projet terminé, un ticket archivé");
        assert_eq!(finished_text(8), "Projet terminé, 8 tickets archivés");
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
