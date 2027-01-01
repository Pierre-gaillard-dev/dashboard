//! Ce que la frise montre, calculé sans interface : la période, ses repères
//! et une ligne par ticket terminé. Une place sur la frise est une fraction
//! de sa largeur, de 0 (le début de la période) à 1 (sa fin).

use std::collections::HashSet;

use chrono::{Datelike, Days, NaiveDate};

use crate::dates;
use crate::models::{Feature, TicketData};

/// La période affichée : dix semaines.
const DAYS: i64 = 70;
/// La semaine en cours est la neuvième : huit semaines de passé avant elle.
const DAYS_BEFORE: u64 = 56;
/// Le pas des flèches : quatre semaines.
pub const STEP: i64 = 28;

/// Dix semaines, du lundi `start` compris au lundi dix semaines plus tard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Period {
    pub start: NaiveDate,
}

impl Period {
    /// La période de départ : elle finit deux semaines après celle de `today`.
    pub fn around(today: NaiveDate) -> Self {
        Self {
            start: dates::monday(today) - Days::new(DAYS_BEFORE),
        }
    }

    pub fn shifted(self, days: i64) -> Self {
        Self {
            start: self.start + chrono::Duration::days(days),
        }
    }

    /// La place d'un jour, `offset` jour après son début. Hors période, elle
    /// sort de 0 à 1.
    fn at(self, day: NaiveDate, offset: f64) -> f64 {
        ((day - self.start).num_days() as f64 + offset) / DAYS as f64
    }

    pub fn holds(self, day: NaiveDate) -> bool {
        (0..DAYS).contains(&(day - self.start).num_days())
    }

    /// Les dix lundis de la période, avec leur place et leur numéro. Le
    /// lundi qui suit `today` n'a pas de numéro : « Aujourd'hui » s'y lit.
    pub fn weeks(self, today: NaiveDate) -> Vec<(f64, Option<u32>)> {
        (0..10)
            .map(|week| {
                let day = self.start + Days::new(week * 7);
                let after_today = (1..=7).contains(&(day - today).num_days());
                let number = (!after_today || !self.holds(today)).then(|| day.day());
                (self.at(day, 0.0), number)
            })
            .collect()
    }

    /// Le nom des mois, chacun à la place de son premier jour affiché. Un
    /// mois qui n'a que quelques jours au bord de la période n'est pas nommé.
    /// Janvier porte son année, sauf près du bord droit.
    pub fn months(self) -> Vec<(f64, String)> {
        let mut months: Vec<(i64, NaiveDate)> = (0..DAYS)
            .map(|index| (index, self.start + chrono::Duration::days(index)))
            .filter(|(index, day)| *index == 0 || day.day() == 1)
            .collect();
        if months.len() > 1 && months[1].0 < 9 {
            months.remove(0);
        }
        if months
            .last()
            .is_some_and(|(index, _)| *index > DAYS * 9 / 10)
        {
            months.pop();
        }
        months
            .into_iter()
            .map(|(_, day)| {
                let at = self.at(day, 0.0);
                let name = dates::month(day, day);
                if day.month() == 1 && at < 0.8 {
                    (at, format!("{name} {}", day.year()))
                } else {
                    (at, name)
                }
            })
            .collect()
    }

    /// La place de la ligne « Aujourd'hui », si ce jour est dans la période.
    pub fn today(self, today: NaiveDate) -> Option<f64> {
        self.holds(today).then(|| self.at(today, 0.0))
    }
}

/// Ce qui marque un ticket sur la frise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    /// Du début du premier jour à la fin du dernier, coupée aux bords.
    Bar(f64, f64),
    /// Un ticket sans date de début : le milieu de son jour de fin.
    Point(f64),
    /// Rien à montrer dans la période : son titre reste au bord le plus proche.
    Outside(f64),
}

/// Une ligne de la frise : un ticket terminé, ou l'un de ses sous-tickets.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: String,
    pub name: String,
    /// 0 pour un ticket, 1 pour ses sous-tickets, et ainsi de suite.
    pub depth: usize,
    /// « 3 – 12 nov. »
    pub when: String,
    /// Ce que dit l'infobulle de la barre : le titre, les dates, la durée.
    pub hint: String,
    pub mark: Mark,
    /// Le nombre de ses sous-tickets terminés.
    pub kids: usize,
    pub open: bool,
}

/// Un ticket terminé et ses jours. Un sous-ticket sans date de fin prend
/// celle de son parent.
struct Node<'a> {
    ticket: &'a TicketData,
    start: Option<NaiveDate>,
    end: NaiveDate,
}

impl<'a> Node<'a> {
    fn new(ticket: &'a TicketData, fallback: Option<NaiveDate>) -> Option<Self> {
        let end = ticket.ended.or(fallback)?;
        Some(Self {
            ticket,
            // Un début après la fin ne dit rien : le ticket reste un point.
            start: ticket.started.filter(|start| *start <= end),
            end,
        })
    }

    /// Ses sous-tickets terminés, du plus ancien au plus récent.
    fn kids(&self) -> Vec<Node<'a>> {
        chronological(
            self.ticket
                .subs
                .iter()
                .filter(|sub| sub.is_done())
                .filter_map(|sub| Node::new(sub, Some(self.end)))
                .collect(),
        )
    }

    fn shown(&self, period: Period) -> bool {
        let last = period.start + chrono::Duration::days(DAYS - 1);
        self.end >= period.start && self.start.unwrap_or(self.end) <= last
    }

    fn mark(&self, period: Period) -> Mark {
        if !self.shown(period) {
            let edge = if self.end < period.start { 0.0 } else { 1.0 };
            return Mark::Outside(edge);
        }
        match self.start {
            Some(start) => Mark::Bar(
                period.at(start, 0.0).clamp(0.0, 1.0),
                period.at(self.end, 1.0).clamp(0.0, 1.0),
            ),
            None => Mark::Point(period.at(self.end, 0.5)),
        }
    }
}

fn chronological(mut nodes: Vec<Node<'_>>) -> Vec<Node<'_>> {
    nodes.sort_by_key(|node| (node.end, node.start.unwrap_or(node.end)));
    nodes
}

/// Les lignes de la frise : les tickets terminés qui touchent la période, du
/// plus ancien au plus récent, chacun suivi de ses sous-tickets terminés
/// s'il est déplié (`unfolded`).
pub fn rows(
    done: &[TicketData],
    period: Period,
    unfolded: &HashSet<String>,
    today: NaiveDate,
) -> Vec<Row> {
    let tops = chronological(
        done.iter()
            .filter_map(|ticket| Node::new(ticket, None))
            .filter(|node| node.shown(period))
            .collect(),
    );
    let mut rows = Vec::new();
    for node in &tops {
        push(&mut rows, node, 0, period, unfolded, today);
    }
    rows
}

fn push(
    rows: &mut Vec<Row>,
    node: &Node<'_>,
    depth: usize,
    period: Period,
    unfolded: &HashSet<String>,
    today: NaiveDate,
) {
    let kids = node.kids();
    let open = !kids.is_empty() && unfolded.contains(&node.ticket.id);
    let when = dates::span(node.start, node.end, today);
    let hint = match node.start {
        Some(start) => {
            let length = length(start, node.end);
            format!("{} : {when}, {length}", node.ticket.name)
        }
        None => format!(
            "{} : terminé le {}",
            node.ticket.name,
            dates::long(node.end, today)
        ),
    };
    rows.push(Row {
        id: node.ticket.id.clone(),
        name: node.ticket.name.clone(),
        depth,
        when,
        hint,
        mark: node.mark(period),
        kids: kids.len(),
        open,
    });
    if open {
        for kid in &kids {
            push(rows, kid, depth + 1, period, unfolded, today);
        }
    }
}

/// « 1 jour », « 21 jours » : du premier au dernier jour compris.
pub fn length(start: NaiveDate, end: NaiveDate) -> String {
    match (end - start).num_days() + 1 {
        1 => "1 jour".to_owned(),
        days => format!("{days} jours"),
    }
}

/// Un sous-ticket terminé, dans le panneau de son ticket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetSub {
    pub id: String,
    pub name: String,
    /// « 1 – 10 déc. »
    pub when: String,
}

/// Ce que le panneau montre d'un ticket ouvert depuis la frise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub id: String,
    pub name: String,
    /// Le ticket qui le porte : son identifiant et son nom.
    pub parent: Option<(String, String)>,
    pub feature: Option<Feature>,
    /// Sans début, la durée ne se dit pas.
    pub start: Option<NaiveDate>,
    pub end: NaiveDate,
    pub body: Option<String>,
    /// Ses sous-tickets terminés, du plus ancien au plus récent.
    pub subs: Vec<SheetSub>,
}

/// Le ticket terminé `id`, ou le sous-ticket terminé d'un ticket terminé,
/// tel que le panneau le montre. Rien pour un ticket que la frise n'a pas.
pub fn sheet(done: &[TicketData], id: &str, today: NaiveDate) -> Option<Sheet> {
    done.iter()
        .filter_map(|ticket| Node::new(ticket, None))
        .find_map(|node| look(&node, None, id, today))
}

fn look(node: &Node<'_>, parent: Option<&Node<'_>>, id: &str, today: NaiveDate) -> Option<Sheet> {
    let kids = node.kids();
    if node.ticket.id != id {
        return kids.iter().find_map(|kid| look(kid, Some(node), id, today));
    }
    let ticket = node.ticket;
    Some(Sheet {
        id: ticket.id.clone(),
        name: ticket.name.clone(),
        parent: parent.map(|parent| (parent.ticket.id.clone(), parent.ticket.name.clone())),
        feature: ticket.feature.clone(),
        start: node.start,
        end: node.end,
        body: ticket.body.clone().filter(|body| !body.trim().is_empty()),
        subs: kids
            .iter()
            .map(|kid| SheetSub {
                id: kid.ticket.id.clone(),
                name: kid.ticket.name.clone(),
                when: dates::span(kid.start, kid.end, today),
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Category;

    fn day(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    const TODAY: (u32, u32) = (12, 28);

    fn done(id: &str, start: Option<NaiveDate>, end: Option<NaiveDate>) -> TicketData {
        TicketData {
            id: id.to_owned(),
            name: id.to_owned(),
            category: Category::Done,
            started: start,
            ended: end,
            ..Default::default()
        }
    }

    fn period() -> Period {
        Period::around(day(TODAY.0, TODAY.1))
    }

    #[test]
    fn the_period_is_ten_weeks_with_this_week_ninth() {
        let period = period();
        assert_eq!(period.start, day(11, 2));
        assert_eq!(period.today(day(12, 28)), Some(0.8));
        // Un mercredi ne décale pas la période, seulement la ligne du jour.
        assert_eq!(Period::around(day(12, 30)), period);
        assert_eq!(period.shifted(-STEP).start, day(10, 5));
        assert_eq!(period.shifted(-STEP).today(day(12, 28)), None);

        let weeks = period.weeks(day(12, 28));
        assert_eq!(weeks.len(), 10);
        assert_eq!(weeks[7], (0.7, Some(21)));
        assert_eq!(weeks[8], (0.8, Some(28)));
        // Le lundi d'après laisse sa place à « Aujourd'hui ».
        assert_eq!(weeks[9], (0.9, None));
        assert_eq!(period.shifted(-STEP).weeks(day(12, 28))[9].1, Some(7));
    }

    #[test]
    fn months_are_named_where_they_start() {
        let names = |period: Period| -> Vec<String> {
            period.months().into_iter().map(|(_, name)| name).collect()
        };
        assert_eq!(names(period()), ["Novembre", "Décembre", "Janvier"]);
        assert_eq!(period().months()[1].0, 29.0 / 70.0);
        // Plus à gauche, janvier a la place d'écrire son année.
        assert_eq!(
            names(period().shifted(STEP)),
            ["Décembre", "Janvier 2027", "Février"]
        );
        // Octobre n'a que quelques jours au début, janvier trop peu à la fin.
        let later = Period { start: day(10, 26) };
        assert_eq!(names(later), ["Novembre", "Décembre"]);
    }

    #[test]
    fn a_ticket_is_a_bar_a_point_or_out_of_the_period() {
        let today = day(TODAY.0, TODAY.1);
        let tickets = [
            done("récent", Some(day(12, 21)), Some(day(12, 22))),
            done("ancien", Some(day(11, 3)), Some(day(11, 12))),
            done("point", None, Some(day(11, 24))),
            done("avant", Some(day(10, 1)), Some(day(10, 20))),
            done("à cheval", Some(day(10, 20)), Some(day(11, 4))),
            done("sans fin", Some(day(11, 1)), None),
        ];
        let rows = super::rows(&tickets, period(), &HashSet::new(), today);

        // Du plus ancien au plus récent, sans ce qui est hors période.
        let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["à cheval", "ancien", "point", "récent"]);

        // Les jours sont compris : du 3 au 12, dix jours.
        assert_eq!(rows[1].mark, Mark::Bar(1.0 / 70.0, 11.0 / 70.0));
        assert_eq!(rows[1].when, "3 – 12 nov.");
        assert_eq!(rows[1].hint, "ancien : 3 – 12 nov., 10 jours");
        // Une barre qui commence avant la période est coupée à son bord.
        assert_eq!(rows[0].mark, Mark::Bar(0.0, 3.0 / 70.0));
        // Sans date de début : un point au milieu du jour de fin.
        assert_eq!(rows[2].mark, Mark::Point(22.5 / 70.0));
        assert_eq!(rows[2].hint, "point : terminé le 24 novembre");
    }

    #[test]
    fn an_unfolded_ticket_shows_its_finished_sub_tickets() {
        let today = day(TODAY.0, TODAY.1);
        let mut parent = done("parent", Some(day(12, 1)), Some(day(12, 21)));
        let mut child = done("enfant", Some(day(12, 1)), Some(day(12, 10)));
        child.subs = vec![done("petit-enfant", None, Some(day(12, 5)))];
        let open = TicketData {
            category: Category::Todo,
            ..done("pas fini", None, None)
        };
        // Un sous-ticket coché sans date prend la fin de son parent.
        parent.subs = vec![done("sans date", None, None), open, child];
        let tickets = [parent];

        let folded = super::rows(&tickets, period(), &HashSet::new(), today);
        assert_eq!(folded.len(), 1);
        assert_eq!((folded[0].kids, folded[0].open), (2, false));

        let unfolded: HashSet<String> = ["parent", "enfant"].map(str::to_owned).into();
        let rows = super::rows(&tickets, period(), &unfolded, today);
        let shown: Vec<(&str, usize)> = rows
            .iter()
            .map(|row| (row.name.as_str(), row.depth))
            .collect();
        assert_eq!(
            shown,
            [
                ("parent", 0),
                ("enfant", 1),
                ("petit-enfant", 2),
                ("sans date", 1)
            ]
        );
        assert_eq!(rows[3].when, "21 déc.");
        // Un ticket sans sous-ticket terminé ne se déplie pas.
        assert_eq!((rows[2].kids, rows[2].open), (0, false));

        // Hors de la période, un sous-ticket garde sa ligne, sans barre.
        let later = Period { start: day(12, 14) };
        let cut = super::rows(&tickets, later, &unfolded, today);
        assert_eq!(cut[0].mark, Mark::Bar(0.0, 8.0 / 70.0));
        assert_eq!(cut[1].mark, Mark::Outside(0.0));
    }

    #[test]
    fn an_opened_ticket_tells_its_dates_and_its_finished_sub_tickets() {
        let today = day(TODAY.0, TODAY.1);
        let mut parent = done("parent", Some(day(12, 1)), Some(day(12, 21)));
        parent.body = Some("Le **texte**.".to_owned());
        let mut child = done("enfant", Some(day(12, 1)), Some(day(12, 10)));
        child.subs = vec![done("petit-enfant", None, Some(day(12, 5)))];
        let open = TicketData {
            category: Category::Todo,
            ..done("pas fini", None, None)
        };
        parent.subs = vec![done("sans date", None, None), open, child];
        let tickets = [parent, done("seul", None, Some(day(12, 3)))];

        let sheet = super::sheet(&tickets, "parent", today).expect("un ticket de la frise");
        assert_eq!(sheet.parent, None);
        assert_eq!((sheet.start, sheet.end), (Some(day(12, 1)), day(12, 21)));
        assert_eq!(sheet.body.as_deref(), Some("Le **texte**."));
        // Ses sous-tickets terminés, du plus ancien au plus récent.
        let subs: Vec<(&str, &str)> = sheet
            .subs
            .iter()
            .map(|sub| (sub.name.as_str(), sub.when.as_str()))
            .collect();
        assert_eq!(subs, [("enfant", "1 – 10 déc."), ("sans date", "21 déc.")]);

        // Un sous-ticket rappelle celui qui le porte, à tous les niveaux.
        let deep = super::sheet(&tickets, "petit-enfant", today).expect("un sous-ticket");
        assert_eq!(
            deep.parent,
            Some(("enfant".to_owned(), "enfant".to_owned()))
        );
        assert_eq!((deep.start, deep.end), (None, day(12, 5)));
        // Sans date, il prend la fin de son parent.
        let undated = super::sheet(&tickets, "sans date", today).expect("un sous-ticket");
        assert_eq!(undated.end, day(12, 21));

        // Un texte vide ne donne rien à lire.
        assert_eq!(super::sheet(&tickets, "seul", today).unwrap().body, None);
        // Ni un sous-ticket ouvert, ni un inconnu.
        assert!(super::sheet(&tickets, "pas fini", today).is_none());
        assert!(super::sheet(&tickets, "ailleurs", today).is_none());

        assert_eq!(length(day(12, 1), day(12, 21)), "21 jours");
        assert_eq!(length(day(12, 3), day(12, 3)), "1 jour");
    }
}
