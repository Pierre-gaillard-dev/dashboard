//! Ce que la page des projets montre dans le temps : la frise de tous les
//! projets et la liste des projets terminés. Rien ici ne touche à l'écran.

use chrono::{Datelike, NaiveDate};

use crate::dates;
use crate::models::{Project, ProjectSpan};

/// Un projet tel que la frise et la fenêtre le lisent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Known {
    pub id: String,
    pub name: String,
    pub color: String,
    pub span: ProjectSpan,
}

impl Known {
    pub fn of(project: &Project) -> Self {
        Self {
            id: project.id(),
            name: project.name(),
            color: project.color(),
            span: project.span(),
        }
    }
}

/// Un repère de la frise : un mois ou une année.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Mark {
    /// De 0 (le début de l'échelle) à 1 (ce jour).
    pub at: f64,
    pub label: String,
}

/// La ligne d'un projet sur la frise.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Line {
    pub id: String,
    pub name: String,
    pub color: String,
    /// « depuis février 2025 », « juin à septembre 2025 ».
    pub period: String,
    pub finished: bool,
    /// Le début et la fin de sa barre, de 0 à 1. Égaux : la planète seule.
    pub from: f64,
    pub to: f64,
}

/// La frise : ses repères, puis une ligne par projet.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Frise {
    pub marks: Vec<Mark>,
    pub lines: Vec<Line>,
}

fn first_of(year: i32, month0: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(year, month0 + 1, 1).expect("le premier jour d'un mois existe")
}

/// Le nombre de mois du mois de `first` à celui de `today`, les deux compris.
fn months_between(first: NaiveDate, today: NaiveDate) -> u32 {
    let months = (today.year() - first.year()) * 12 + today.month0() as i32 - first.month0() as i32;
    months.max(0) as u32 + 1
}

/// Les repères d'une échelle qui va de `first` à `today`, et son premier
/// jour. Un par mois jusqu'à six mois, tous les deux mois jusqu'à un an,
/// tous les trois mois jusqu'à dix-huit mois, puis un par année.
fn scale(first: NaiveDate, today: NaiveDate) -> (NaiveDate, Vec<NaiveDate>, bool) {
    let months = months_between(first, today);
    if months > 18 {
        let years = (first.year()..=today.year())
            .map(|year| first_of(year, 0))
            .collect();
        return (first_of(first.year(), 0), years, false);
    }
    let step = match months {
        13.. => 3,
        7..=12 => 2,
        _ => 1,
    };
    let marks = (0..months.div_ceil(step))
        .map(|index| {
            let month = first.month0() + index * step;
            first_of(first.year() + (month / 12) as i32, month % 12)
        })
        .collect();
    (first_of(first.year(), first.month0()), marks, true)
}

/// La frise de tous les projets, en cours et terminés, du premier début à
/// `today`. Les projets en cours d'abord, du plus récent au plus ancien,
/// puis les terminés, le dernier fini en premier.
pub(super) fn frise(projects: &[Known], today: NaiveDate) -> Frise {
    // Le début et la fin de chaque barre.
    let mut dated: Vec<(&Known, bool, NaiveDate, NaiveDate)> = projects
        .iter()
        .map(|project| {
            let span = &project.span;
            let finished = span.finished(today);
            let end = span.ended.filter(|_| finished).unwrap_or(today);
            // Sans date de début, la barre part du premier ticket, sinon de
            // la création du projet. Un projet terminé n'a que sa planète.
            let start = span.started.unwrap_or_else(|| {
                if finished {
                    end
                } else {
                    span.first_ticket.or(span.created).unwrap_or(today)
                }
            });
            (project, finished, start.min(end), end)
        })
        .collect();
    dated.sort_by(|a, b| b.3.cmp(&a.3).then(b.2.cmp(&a.2)));

    let Some(first) = dated.iter().map(|(_, _, start, _)| *start).min() else {
        return Frise::default();
    };
    let (origin, marks, monthly) = scale(first, today);
    let days = (today - origin).num_days().max(1) as f64;
    let at = |day: NaiveDate| ((day - origin).num_days() as f64 / days).clamp(0.0, 1.0);

    let step = marks
        .get(1)
        .map_or(1, |second| months_between(marks[0], *second) - 1);
    Frise {
        marks: marks
            .iter()
            .enumerate()
            .map(|(index, day)| Mark {
                at: at(*day),
                label: if monthly {
                    // L'année au premier repère, puis à chaque début d'année.
                    dates::month_mark(*day, index == 0 || day.month0() < step)
                } else {
                    day.year().to_string()
                },
            })
            .collect(),
        lines: dated
            .into_iter()
            .map(|(project, finished, start, end)| Line {
                id: project.id.clone(),
                name: project.name.clone(),
                color: project.color.clone(),
                period: dates::months(Some(start), finished.then_some(end)),
                finished,
                from: at(start),
                to: at(end),
            })
            .collect(),
    }
}

/// Un projet terminé, dans la fenêtre « Projets terminés ».
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Finished {
    pub id: String,
    pub name: String,
    pub color: String,
    /// « Kotlin · SQLite ».
    pub stacks: String,
    /// « 11 tickets ».
    pub tickets: String,
    pub period: String,
}

/// Les projets terminés, rangés par année de fin, le dernier terminé en
/// premier.
pub(super) fn finished(projects: &[Known], today: NaiveDate) -> Vec<(i32, Vec<Finished>)> {
    let mut ended: Vec<(NaiveDate, &Known)> = projects
        .iter()
        .filter(|project| project.span.finished(today))
        .filter_map(|project| Some((project.span.ended?, project)))
        .collect();
    ended.sort_by_key(|(end, _)| std::cmp::Reverse(*end));

    let mut years: Vec<(i32, Vec<Finished>)> = Vec::new();
    for (end, project) in ended {
        let done = project.span.done;
        let line = Finished {
            id: project.id.clone(),
            name: project.name.clone(),
            color: project.color.clone(),
            stacks: project.span.stacks.join(" · "),
            tickets: format!("{done} {}", if done > 1 { "tickets" } else { "ticket" }),
            period: dates::months(project.span.started, Some(end)),
        };
        match years.last_mut() {
            Some((year, lines)) if *year == end.year() => lines.push(line),
            _ => years.push((end.year(), vec![line])),
        }
    }
    years
}

/// Le bouton de la page Projets qui ouvre les projets passés : son icône,
/// son libellé et son nombre. Il compte les terminés ; sans projet terminé,
/// les supprimés. `None` : pas de bouton.
pub fn past_button(finished: usize, deleted: usize) -> Option<(&'static str, &'static str, usize)> {
    match (finished, deleted) {
        (0, 0) => None,
        (0, deleted) => Some(("ph-trash-symbolic", "Supprimés", deleted)),
        (finished, _) => Some(("ph-check-circle-symbolic", "Terminés", finished)),
    }
}

/// Le titre de la fenêtre des projets passés, d'après ce qu'elle montre.
pub fn past_title(finished: usize, deleted: usize) -> &'static str {
    match (finished, deleted) {
        (_, 0) => "Projets terminés",
        (0, _) => "Projets supprimés",
        _ => "Projets terminés et supprimés",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_past_button_counts_finished_projects_or_else_deleted_ones() {
        assert_eq!(past_button(0, 0), None);
        assert_eq!(
            past_button(5, 0),
            Some(("ph-check-circle-symbolic", "Terminés", 5))
        );
        assert_eq!(
            past_button(5, 2),
            Some(("ph-check-circle-symbolic", "Terminés", 5))
        );
        assert_eq!(
            past_button(0, 2),
            Some(("ph-trash-symbolic", "Supprimés", 2))
        );
        assert_eq!(past_title(5, 0), "Projets terminés");
        assert_eq!(past_title(5, 1), "Projets terminés et supprimés");
        assert_eq!(past_title(0, 1), "Projets supprimés");
        assert_eq!(past_title(0, 0), "Projets terminés");
    }

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn project(name: &str, started: Option<NaiveDate>, ended: Option<NaiveDate>) -> Known {
        Known {
            id: name.to_lowercase(),
            name: name.to_owned(),
            color: "blue".to_owned(),
            span: ProjectSpan {
                started,
                ended,
                created: Some(day(2026, 11, 20)),
                ..ProjectSpan::default()
            },
        }
    }

    fn labels(frise: &Frise) -> Vec<&str> {
        frise.marks.iter().map(|mark| mark.label.as_str()).collect()
    }

    fn names(frise: &Frise) -> Vec<&str> {
        frise.lines.iter().map(|line| line.name.as_str()).collect()
    }

    #[test]
    fn projects_in_progress_come_first_then_the_last_finished() {
        let today = day(2026, 12, 28);
        let frise = frise(
            &[
                project("Recettes", Some(day(2024, 3, 4)), Some(day(2024, 8, 20))),
                project("Portfolio", Some(day(2025, 2, 10)), None),
                project("Gnome", Some(day(2026, 1, 5)), Some(day(2026, 3, 12))),
                project("Overkill", Some(day(2026, 11, 2)), None),
                // Une date de fin à venir : le projet est encore en cours.
                project("Diagrammes", Some(day(2026, 6, 1)), Some(day(2027, 2, 1))),
            ],
            today,
        );
        assert_eq!(
            names(&frise),
            ["Overkill", "Diagrammes", "Portfolio", "Gnome", "Recettes"]
        );
        // Plus de dix-huit mois : un repère par année, depuis le 1er janvier.
        assert_eq!(labels(&frise), ["2024", "2025", "2026"]);
        assert_eq!(frise.marks[0].at, 0.0);

        let overkill = &frise.lines[0];
        assert_eq!(overkill.period, "depuis novembre 2026");
        assert!(!overkill.finished && overkill.to == 1.0);
        let recettes = &frise.lines[4];
        assert_eq!(recettes.period, "mars à août 2024");
        assert!(recettes.finished && recettes.from < recettes.to && recettes.to < 0.3);
        assert_eq!(frise.lines[1].period, "depuis juin 2026");
    }

    #[test]
    fn a_project_without_a_start_begins_at_its_first_ticket() {
        let today = day(2026, 12, 28);
        let mut ticketed = project("Tickets", None, None);
        ticketed.span.first_ticket = Some(day(2026, 12, 1));
        let created = project("Neuf", None, None);
        let ended = project("Fini", None, Some(day(2026, 10, 9)));
        let frise = frise(&[ticketed, created, ended], today);

        assert_eq!(names(&frise), ["Tickets", "Neuf", "Fini"]);
        assert_eq!(frise.lines[0].period, "depuis décembre 2026");
        // Sans ticket, la barre part de la création du projet.
        assert_eq!(frise.lines[1].period, "depuis novembre 2026");
        // Terminé sans date de début : sa planète seule, à sa date de fin.
        let ended = &frise.lines[2];
        assert_eq!(ended.period, "octobre 2026");
        assert_eq!(ended.from, ended.to);
        // Trois mois : un repère par mois, l'année au premier.
        assert_eq!(labels(&frise), ["oct. 2026", "nov.", "déc."]);
    }

    #[test]
    fn the_marks_get_rarer_as_the_scale_grows() {
        let today = day(2026, 12, 28);
        let since = |start: NaiveDate| frise(&[project("Seul", Some(start), None)], today);

        // Six mois : un par mois.
        assert_eq!(
            labels(&since(day(2026, 7, 14))),
            ["juil. 2026", "août", "sept.", "oct.", "nov.", "déc."]
        );
        // Onze mois : tous les deux mois, l'année redite en janvier.
        assert_eq!(
            labels(&since(day(2026, 2, 3))),
            ["févr. 2026", "avr.", "juin", "août", "oct.", "déc."]
        );
        // Dix-sept mois : tous les trois mois.
        assert_eq!(
            labels(&since(day(2025, 8, 20))),
            ["août 2025", "nov.", "févr. 2026", "mai", "août", "nov."]
        );
        // Un projet commencé ce jour garde une échelle.
        let new = since(today);
        assert_eq!(labels(&new), ["déc. 2026"]);
        assert_eq!((new.lines[0].from, new.lines[0].to), (1.0, 1.0));
        assert_eq!(frise(&[], today), Frise::default());
    }

    #[test]
    fn finished_projects_are_grouped_by_the_year_they_ended() {
        let today = day(2026, 12, 28);
        let mut reading = project("Lecture", Some(day(2025, 6, 2)), Some(day(2025, 9, 30)));
        reading.span.stacks = vec!["Kotlin".to_owned(), "SQLite".to_owned()];
        reading.span.done = 11;
        let mut bot = project("Bot", Some(day(2024, 11, 4)), Some(day(2025, 4, 1)));
        bot.span.done = 1;
        let years = finished(
            &[
                project("Overkill", Some(day(2026, 11, 2)), None),
                bot,
                project("Gnome", None, Some(today)),
                reading,
                project("Plus tard", None, Some(day(2027, 1, 1))),
            ],
            today,
        );

        let read: Vec<(i32, Vec<&str>)> = years
            .iter()
            .map(|(year, lines)| (*year, lines.iter().map(|line| line.name.as_str()).collect()))
            .collect();
        assert_eq!(
            read,
            [(2026, vec!["Gnome"]), (2025, vec!["Lecture", "Bot"])]
        );
        let reading = &years[1].1[0];
        assert_eq!(reading.stacks, "Kotlin · SQLite");
        assert_eq!(reading.tickets, "11 tickets");
        assert_eq!(reading.period, "juin à septembre 2025");
        assert_eq!(years[1].1[1].tickets, "1 ticket");
        assert_eq!(years[1].1[1].period, "novembre 2024 à avril 2025");
        // Sans date de début, la fenêtre ne dit que la fin.
        assert_eq!(years[0].1[0].period, "fin en décembre 2026");
        assert_eq!(years[0].1[0].tickets, "0 ticket");
    }
}
