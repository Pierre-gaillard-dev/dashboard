//! Ce que l'accueil calcule à partir des projets lus : ses trois chiffres,
//! la place et la taille des planètes, la courbe des tickets terminés et la
//! liste des tickets ([accueil.md](../../../docs/accueil.md)).

use chrono::{Datelike, NaiveDate};

use crate::models::{Priority, Project, TicketData};

/// Un projet en cours, tel que l'accueil le lit.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    pub id: String,
    pub name: String,
    pub color: String,
    pub doing: Vec<TicketData>,
    pub todo: Vec<TicketData>,
}

impl Known {
    pub fn of(project: &Project) -> Self {
        Self {
            id: project.id(),
            name: project.name(),
            color: project.color(),
            doing: project.doing(),
            todo: project.todo(),
        }
    }
}

/// Un chiffre du haut de la page, avec son nom et ce qui le précise.
#[derive(Debug, PartialEq, Eq)]
pub struct Figure {
    pub number: usize,
    pub label: &'static str,
    pub detail: String,
}

/// La fenêtre du troisième chiffre, en jours.
const RECENT: i64 = 30;

/// « il y a 3 mois » : depuis quand le dernier ticket a été terminé.
fn ago(days: i64) -> String {
    match days {
        ..=0 => "aujourd'hui".to_owned(),
        1 => "hier".to_owned(),
        2..=13 => format!("il y a {days} jours"),
        14..=59 => format!("il y a {} semaines", days / 7),
        _ => format!("il y a {} mois", (days as f64 / 30.4).floor() as i64),
    }
}

/// Les trois chiffres : en cours, à faire, terminés en 30 jours. `ended`
/// porte le jour de fin de tous les tickets terminés, projets terminés
/// compris.
pub fn figures(active: &[Known], ended: &[NaiveDate], today: NaiveDate) -> [Figure; 3] {
    let doing = active.iter().map(|project| project.doing.len()).sum();
    let urgent = active
        .iter()
        .flat_map(|project| &project.doing)
        .filter(|ticket| ticket.priority == Priority::Urgent)
        .count();
    let todo = active.iter().map(|project| project.todo.len()).sum();
    let holding = active
        .iter()
        .filter(|project| !project.todo.is_empty())
        .count();
    let since = |day: &NaiveDate| (today - *day).num_days();
    let recent = ended
        .iter()
        .filter(|day| (0..RECENT).contains(&since(day)))
        .count();
    let before = ended
        .iter()
        .filter(|day| (RECENT..2 * RECENT).contains(&since(day)))
        .count();
    let last = ended.iter().filter(|day| since(day) >= 0).max();

    [
        Figure {
            number: doing,
            label: "en cours",
            detail: match (doing, urgent) {
                (0, _) => "aucun ticket".to_owned(),
                (_, 0) => "aucun urgent".to_owned(),
                (_, 1) => "dont 1 urgent".to_owned(),
                (_, urgent) => format!("dont {urgent} urgents"),
            },
        },
        Figure {
            number: todo,
            label: "à faire",
            detail: match (todo, holding) {
                (0, _) => "aucun ticket".to_owned(),
                (_, 1) => "dans 1 projet".to_owned(),
                (_, holding) => format!("dans {holding} projets"),
            },
        },
        Figure {
            number: recent,
            label: if recent > 1 {
                "terminés en 30 jours"
            } else {
                "terminé en 30 jours"
            },
            detail: match (last, recent) {
                (None, _) => "aucun pour l'instant".to_owned(),
                (Some(last), 0) => format!("le dernier {}", ago(since(last))),
                (Some(_), _) => format!("{before} les 30 jours d'avant"),
            },
        },
    ]
}

/// Le côté du carré où le système est dessiné, en pixels.
pub const SIDE: f64 = 520.0;
/// Le dessin d'origine : 600 × 550, étiré dans ce carré.
const DRAWN: (f64, f64) = (600.0, 550.0);
const CENTRE: (f64, f64) = (300.0, 275.0);
/// L'inclinaison des orbites, en degrés.
pub const TILT: f64 = -14.0;
/// Les demi-axes des trois orbites, de la plus proche du soleil à la plus
/// lointaine.
pub const ORBITS: [(f64, f64); 3] = [(118.0, 64.0), (188.0, 118.0), (256.0, 176.0)];
/// Les sept places, dans l'ordre des projets : l'orbite, puis l'angle sur
/// cette orbite, en degrés. Elles sont choisies pour que ni les planètes ni
/// leurs noms ne se chevauchent.
const PLACES: [(usize, f64); 7] = [
    (2, -30.0),
    (2, 118.0),
    (1, 196.0),
    (1, 24.0),
    (2, 280.0),
    (2, 236.0),
    (2, 76.0),
];

/// Le nombre de projets que le système montre.
pub const SHOWN: usize = PLACES.len();

/// Un point du dessin d'origine, dans le carré de [`SIDE`] pixels.
fn squared(x: f64, y: f64) -> (f64, f64) {
    (x / DRAWN.0 * SIDE, y / DRAWN.1 * SIDE)
}

/// Les échelles qui étirent le dessin d'origine dans le carré.
pub fn stretch() -> (f64, f64) {
    (SIDE / DRAWN.0, SIDE / DRAWN.1)
}

/// Le centre du système dans le carré : le soleil.
pub fn centre() -> (f64, f64) {
    squared(CENTRE.0, CENTRE.1)
}

/// Le centre de la planète du projet de rang `rank`, dans le carré. Au-delà
/// de la septième place, le projet n'est pas dans le système.
pub fn place(rank: usize) -> Option<(f64, f64)> {
    let (orbit, angle) = *PLACES.get(rank)?;
    let (rx, ry) = ORBITS[orbit];
    let (angle, tilt) = (angle.to_radians(), TILT.to_radians());
    let (ex, ey) = (rx * angle.cos(), ry * angle.sin());
    Some(squared(
        CENTRE.0 + ex * tilt.cos() - ey * tilt.sin(),
        CENTRE.1 + ex * tilt.sin() + ey * tilt.cos(),
    ))
}

/// Le diamètre d'une planète : elle grossit avec les tickets en cours,
/// jusqu'à deux.
pub fn planet_size(doing: usize) -> i32 {
    46 + 13 * doing.min(2) as i32
}

/// Ce qu'une planète dit sous le nom de son projet.
pub fn state(doing: usize, todo: usize) -> String {
    match (doing, todo) {
        (0, 0) => "Aucun ticket".to_owned(),
        (0, todo) => format!("{todo} à faire"),
        (doing, _) => format!("{doing} en cours"),
    }
}

/// Un ticket de la carte de droite, avec le rang de son projet dans la liste
/// reçue.
#[derive(Debug, PartialEq)]
pub struct Listed {
    pub project: usize,
    pub ticket: TicketData,
}

/// Le titre de la carte et ses tickets : tous ceux en cours, les urgents
/// d'abord ; sinon le premier ticket à faire de chaque projet.
pub fn listed(active: &[Known]) -> (&'static str, Vec<Listed>) {
    let mut doing: Vec<Listed> = active
        .iter()
        .enumerate()
        .flat_map(|(project, known)| {
            known.doing.iter().map(move |ticket| Listed {
                project,
                ticket: ticket.clone(),
            })
        })
        .collect();
    if !doing.is_empty() {
        // Le tri garde l'ordre des projets, puis celui de l'onglet Tickets.
        doing.sort_by_key(|listed| listed.ticket.priority != Priority::Urgent);
        return ("En cours", doing);
    }
    let next: Vec<Listed> = active
        .iter()
        .enumerate()
        .filter_map(|(project, known)| {
            known.todo.first().map(|ticket| Listed {
                project,
                ticket: ticket.clone(),
            })
        })
        .collect();
    if next.is_empty() {
        ("Tickets", next)
    } else {
        ("À faire ensuite", next)
    }
}

const MONTHS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// La courbe couvre au moins douze mois. Au-delà de dix-huit, un point
/// compte un trimestre.
const MONTHS_MIN: i32 = 12;
const MONTHS_BY_ONE: i32 = 18;

/// Un point de la courbe : un mois, ou un trimestre.
#[derive(Debug, PartialEq, Eq)]
pub struct Period {
    pub count: usize,
    /// « mars 2024 », ou « janvier à mars 2024 ».
    pub name: String,
    /// Le repère sous le point : l'initiale du mois, ou l'année en janvier.
    /// Vide : pas de repère.
    pub mark: String,
}

/// La courbe des tickets terminés.
#[derive(Debug, PartialEq, Eq)]
pub struct Curve {
    pub periods: Vec<Period>,
    /// Ce qu'elle couvre : « 12 derniers mois », ou « Depuis mars 2024 ».
    pub span: String,
    /// Vrai si un point compte un trimestre.
    pub quarterly: bool,
}

impl Curve {
    /// Le plus grand nombre de la courbe, 1 au moins.
    pub fn top(&self) -> usize {
        self.periods
            .iter()
            .map(|period| period.count)
            .max()
            .unwrap_or(0)
            .max(1)
    }

    /// Le premier point qui porte le maximum.
    pub fn peak(&self) -> usize {
        let top = self.top();
        self.periods
            .iter()
            .position(|period| period.count == top)
            .unwrap_or(0)
    }

    /// « Tickets terminés par mois : janvier 2026, 2 ; … » pour le lecteur
    /// d'écran.
    pub fn told(&self) -> String {
        let periods: Vec<String> = self
            .periods
            .iter()
            .map(|period| format!("{}, {}", period.name, period.count))
            .collect();
        let step = if self.quarterly { "trimestre" } else { "mois" };
        format!("Tickets terminés par {step} : {}", periods.join(" ; "))
    }
}

/// Le rang d'un mois depuis l'an zéro.
fn month_rank(day: NaiveDate) -> i32 {
    day.year() * 12 + day.month0() as i32
}

fn month_name(rank: i32) -> &'static str {
    MONTHS[rank.rem_euclid(12) as usize]
}

/// La courbe des tickets terminés, d'après leur jour de fin. Elle commence
/// au premier ticket terminé et couvre au moins douze mois. `None` : aucun
/// ticket terminé.
pub fn curve(ended: &[NaiveDate], today: NaiveDate) -> Option<Curve> {
    let now = month_rank(today);
    let ranks: Vec<i32> = ended
        .iter()
        .filter(|day| **day <= today)
        .map(|day| month_rank(*day))
        .collect();
    let first = *ranks.iter().min()?;
    let months = (now - first + 1).max(MONTHS_MIN);
    let quarterly = months > MONTHS_BY_ONE;
    let step = if quarterly { 3 } else { 1 };
    // Un trimestre commence en janvier, avril, juillet ou octobre.
    let start = now - months + 1;
    let start = start - if quarterly { start.rem_euclid(3) } else { 0 };
    let count = (now - start) / step + 1;

    let periods = (0..count)
        .map(|index| {
            let from = start + index * step;
            let year = from.div_euclid(12);
            let name = if quarterly {
                format!(
                    "{} à {} {year}",
                    month_name(from),
                    month_name(from + step - 1)
                )
            } else {
                format!("{} {year}", month_name(from))
            };
            let mark = if months > MONTHS_MIN {
                if from.rem_euclid(12) == 0 {
                    year.to_string()
                } else {
                    String::new()
                }
            } else {
                month_name(from)
                    .chars()
                    .next()
                    .map(|letter| letter.to_uppercase().collect())
                    .unwrap_or_default()
            };
            Period {
                count: ranks
                    .iter()
                    .filter(|rank| (from..from + step).contains(rank))
                    .count(),
                name,
                mark,
            }
        })
        .collect();
    let span = if months > MONTHS_MIN {
        format!("Depuis {} {}", month_name(first), first.div_euclid(12))
    } else {
        "12 derniers mois".to_owned()
    };
    Some(Curve {
        periods,
        span,
        quarterly,
    })
}

/// La pente de la courbe à chaque point. Elle est nulle à un sommet ou à un
/// creux, et bornée ailleurs : le tracé ne dépasse pas les points et ne
/// descend pas sous zéro.
pub fn slopes(values: &[f64]) -> Vec<f64> {
    let steps: Vec<f64> = values.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let last = values.len().saturating_sub(1);
    (0..values.len())
        .map(|index| match index {
            // Le tracé part à plat.
            0 => 0.0,
            index if index == last => steps[index - 1] * 0.5,
            index => {
                let (before, after) = (steps[index - 1], steps[index]);
                if before * after <= 0.0 {
                    0.0
                } else {
                    2.0 * before * after / (before + after)
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("une date du calendrier")
    }

    fn ticket(name: &str, priority: Priority) -> TicketData {
        TicketData {
            name: name.to_owned(),
            priority,
            ..Default::default()
        }
    }

    fn known(name: &str, doing: &[(&str, Priority)], todo: &[&str]) -> Known {
        Known {
            name: name.to_owned(),
            doing: doing
                .iter()
                .map(|(name, priority)| ticket(name, *priority))
                .collect(),
            todo: todo
                .iter()
                .map(|name| ticket(name, Priority::None))
                .collect(),
            ..Default::default()
        }
    }

    fn details(figures: &[Figure; 3]) -> Vec<String> {
        figures
            .iter()
            .map(|figure| format!("{} {}, {}", figure.number, figure.label, figure.detail))
            .collect()
    }

    #[test]
    fn the_figures_count_what_is_open_and_what_was_finished() {
        let today = day(2026, 12, 28);
        let active = [
            known(
                "Overkill",
                &[("Palette", Priority::Urgent), ("Routes", Priority::None)],
                &["Pièces jointes", "Version 1.0"],
            ),
            known("Portfolio", &[("Image", Priority::None)], &[]),
            known("Diagrammes", &[], &["Moteur"]),
        ];
        let ended = [
            day(2026, 12, 28),
            day(2026, 12, 1),
            // Trente jours plus tôt : la période d'avant.
            day(2026, 11, 28),
            day(2026, 10, 30),
            // Trop ancien pour les deux périodes.
            day(2026, 10, 29),
        ];
        assert_eq!(
            details(&figures(&active, &ended, today)),
            [
                "3 en cours, dont 1 urgent",
                "3 à faire, dans 2 projets",
                "2 terminés en 30 jours, 2 les 30 jours d'avant",
            ]
        );
    }

    #[test]
    fn the_figures_say_when_there_is_nothing() {
        let today = day(2026, 12, 28);
        let calm = [known(
            "Overkill",
            &[("Palette", Priority::None)],
            &["Suite"],
        )];
        assert_eq!(
            details(&figures(&calm, &[day(2026, 9, 20)], today)),
            [
                "1 en cours, aucun urgent",
                "1 à faire, dans 1 projet",
                "0 terminé en 30 jours, le dernier il y a 3 mois",
            ]
        );
        assert_eq!(
            details(&figures(&[known("Overkill", &[], &[])], &[], today)),
            [
                "0 en cours, aucun ticket",
                "0 à faire, aucun ticket",
                "0 terminé en 30 jours, aucun pour l'instant",
            ]
        );
    }

    #[test]
    fn the_last_finished_ticket_is_dated_roughly() {
        assert_eq!(ago(0), "aujourd'hui");
        assert_eq!(ago(1), "hier");
        assert_eq!(ago(13), "il y a 13 jours");
        assert_eq!(ago(14), "il y a 2 semaines");
        assert_eq!(ago(59), "il y a 8 semaines");
        assert_eq!(ago(60), "il y a 1 mois");
        assert_eq!(ago(100), "il y a 3 mois");
    }

    #[test]
    fn seven_planets_keep_apart() {
        let places: Vec<(f64, f64)> = (0..SHOWN).filter_map(place).collect();
        assert_eq!(places.len(), 7);
        assert_eq!(place(7), None);
        // La plus grosse planète fait 72 px : deux centres ne s'approchent
        // jamais à moins que cela, ni du soleil.
        let (sun_x, sun_y) = centre();
        for (index, (x, y)) in places.iter().enumerate() {
            assert!((0.0..=SIDE).contains(x) && (0.0..=SIDE).contains(y));
            assert!((x - sun_x).hypot(y - sun_y) > 44.0 + 36.0);
            for (other_x, other_y) in &places[index + 1..] {
                assert!((x - other_x).hypot(y - other_y) > 72.0);
            }
        }
        // La première place est en haut à droite du soleil.
        assert!(places[0].0 > sun_x && places[0].1 < sun_y);
    }

    #[test]
    fn a_planet_grows_with_its_tickets_in_progress() {
        assert_eq!([0, 1, 2, 5].map(planet_size), [46, 59, 72, 72]);
        assert_eq!(state(2, 6), "2 en cours");
        assert_eq!(state(0, 6), "6 à faire");
        assert_eq!(state(0, 0), "Aucun ticket");
    }

    fn names(listed: &[Listed]) -> Vec<(usize, &str)> {
        listed
            .iter()
            .map(|listed| (listed.project, listed.ticket.name.as_str()))
            .collect()
    }

    #[test]
    fn urgent_tickets_come_first() {
        let active = [
            known(
                "Overkill",
                &[("Routes", Priority::High), ("Palette", Priority::Urgent)],
                &["Pièces jointes"],
            ),
            known("Portfolio", &[("Image", Priority::Urgent)], &[]),
        ];
        let (title, tickets) = listed(&active);
        assert_eq!(title, "En cours");
        assert_eq!(
            names(&tickets),
            [(0, "Palette"), (1, "Image"), (0, "Routes")]
        );
    }

    #[test]
    fn with_nothing_in_progress_each_project_gives_its_next_ticket() {
        let active = [
            known("Overkill", &[], &["Pièces jointes", "Version 1.0"]),
            known("Portfolio", &[], &[]),
            known("Diagrammes", &[], &["Moteur"]),
        ];
        let (title, tickets) = listed(&active);
        assert_eq!(title, "À faire ensuite");
        assert_eq!(names(&tickets), [(0, "Pièces jointes"), (2, "Moteur")]);

        let (title, tickets) = listed(&[known("Portfolio", &[], &[])]);
        assert_eq!(title, "Tickets");
        assert!(tickets.is_empty());
    }

    fn counts(curve: &Curve) -> Vec<usize> {
        curve.periods.iter().map(|period| period.count).collect()
    }

    fn marks(curve: &Curve) -> String {
        let marks: Vec<&str> = curve
            .periods
            .iter()
            .map(|period| period.mark.as_str())
            .collect();
        marks.join(",")
    }

    #[test]
    fn the_curve_covers_twelve_months_at_least() {
        let today = day(2026, 12, 28);
        assert_eq!(curve(&[], today), None);
        // Un ticket daté de demain ne compte pas encore.
        assert_eq!(curve(&[day(2026, 12, 29)], today), None);

        let ended = [day(2026, 11, 3), day(2026, 12, 1), day(2026, 12, 28)];
        let curve = curve(&ended, today).expect("des tickets terminés");
        assert_eq!(counts(&curve), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2]);
        assert_eq!(marks(&curve), "J,F,M,A,M,J,J,A,S,O,N,D");
        assert_eq!(curve.span, "12 derniers mois");
        assert_eq!(curve.periods[11].name, "décembre 2026");
        assert_eq!((curve.top(), curve.peak()), (2, 11));
        assert!(
            curve
                .told()
                .starts_with("Tickets terminés par mois : janvier 2026, 0 ; ")
        );
    }

    #[test]
    fn the_curve_starts_at_the_first_finished_ticket() {
        let today = day(2026, 12, 28);
        // Dix-huit mois : encore un point par mois, l'année en janvier.
        let curve = curve(&[day(2025, 7, 14), day(2026, 2, 2)], today).expect("des tickets");
        assert_eq!(curve.periods.len(), 18);
        assert_eq!(curve.span, "Depuis juillet 2025");
        assert_eq!(marks(&curve), ",,,,,,2026,,,,,,,,,,,");
        assert_eq!(curve.periods[0].name, "juillet 2025");
        assert_eq!((curve.periods[0].count, curve.periods[7].count), (1, 1));
        assert!(!curve.quarterly);
    }

    #[test]
    fn a_long_history_counts_by_quarter() {
        let today = day(2026, 12, 28);
        let ended = [
            day(2024, 3, 9),
            day(2024, 3, 30),
            day(2024, 4, 1),
            day(2026, 10, 1),
            day(2026, 12, 28),
        ];
        let curve = curve(&ended, today).expect("des tickets");
        // De janvier 2024 à décembre 2026 : douze trimestres.
        assert_eq!(counts(&curve), [2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2]);
        assert_eq!(marks(&curve), "2024,,,,2025,,,,2026,,,");
        assert_eq!(curve.span, "Depuis mars 2024");
        assert_eq!(curve.periods[0].name, "janvier à mars 2024");
        assert_eq!(curve.periods[11].name, "octobre à décembre 2026");
        assert_eq!(curve.peak(), 0);
        assert!(
            curve
                .told()
                .starts_with("Tickets terminés par trimestre : ")
        );
    }

    #[test]
    fn the_last_quarter_may_be_unfinished() {
        // En février, le dernier point ne compte que janvier et février.
        let curve = curve(&[day(2024, 5, 2), day(2026, 2, 3)], day(2026, 2, 10)).expect("tickets");
        assert_eq!(curve.periods[0].name, "avril à juin 2024");
        let last = curve.periods.last().expect("un dernier point");
        assert_eq!((last.name.as_str(), last.count), ("janvier à mars 2026", 1));
    }

    #[test]
    fn the_curve_stays_between_its_points() {
        let values = [3.0, 1.0, 0.0, 4.0, 2.0, 2.0, 0.0, 0.0, 5.0, 4.0];
        let slopes = slopes(&values);
        assert_eq!(slopes.len(), values.len());
        for (index, pair) in values.windows(2).enumerate() {
            let (low, high) = (pair[0].min(pair[1]), pair[0].max(pair[1]));
            // Les deux poignées d'un segment, comme le tracé les pose.
            for handle in [
                pair[0] + slopes[index] / 3.0,
                pair[1] - slopes[index + 1] / 3.0,
            ] {
                assert!((low..=high).contains(&handle), "segment {index} : {handle}");
            }
        }
        // À plat à un creux et à un sommet.
        assert_eq!((slopes[2], slopes[3], slopes[8]), (0.0, 0.0, 0.0));
    }
}
