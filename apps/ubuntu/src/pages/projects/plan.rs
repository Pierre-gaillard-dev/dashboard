//! Ce que la page des projets montre dans le temps : la liste des projets
//! terminés. Rien ici ne touche à l'écran.

use chrono::{Datelike, NaiveDate};

use crate::dates;
use crate::models::{Project, ProjectSpan};

/// Un projet tel que la fenêtre des terminés le lit.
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

#[cfg(test)]
mod tests {
    use super::*;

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
