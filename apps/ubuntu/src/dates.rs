//! Les dates telles que l'interface les écrit, en français.

use chrono::{DateTime, Datelike, Local, NaiveDate, Utc};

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

const SHORT_MONTHS: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
    "déc.",
];

const WEEKDAYS: [&str; 7] = [
    "Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche",
];

/// Le jour d'un instant, dans le fuseau de l'ordinateur.
pub fn local_day(instant: DateTime<Utc>) -> NaiveDate {
    instant.with_timezone(&Local).date_naive()
}

pub fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn month_index(day: NaiveDate) -> usize {
    day.month0() as usize
}

/// L'année n'est écrite que si ce n'est pas celle en cours.
fn year_suffix(day: NaiveDate, today: NaiveDate) -> String {
    if day.year() == today.year() {
        String::new()
    } else {
        format!(" {}", day.year())
    }
}

fn day_number(day: NaiveDate) -> String {
    match day.day() {
        1 => "1er".to_owned(),
        number => number.to_string(),
    }
}

/// « 17 décembre », ou « 17 décembre 2025 » pour une autre année.
pub fn long(day: NaiveDate, today: NaiveDate) -> String {
    format!(
        "{} {}{}",
        day_number(day),
        MONTHS[month_index(day)],
        year_suffix(day, today)
    )
}

/// « Lundi 28 décembre » : le titre d'un jour.
pub fn day_title(day: NaiveDate) -> String {
    format!(
        "{} {} {}",
        WEEKDAYS[day.weekday().num_days_from_monday() as usize],
        day_number(day),
        MONTHS[month_index(day)]
    )
}

/// « 22 déc. », ou « 22 déc. 2025 » pour une autre année.
pub fn short(day: NaiveDate, today: NaiveDate) -> String {
    format!(
        "{} {}{}",
        day_number(day),
        SHORT_MONTHS[month_index(day)],
        year_suffix(day, today)
    )
}

/// « 15 décembre 2026 » : l'année est toujours écrite.
pub fn long_dated(day: NaiveDate) -> String {
    format!(
        "{} {} {}",
        day_number(day),
        MONTHS[month_index(day)],
        day.year()
    )
}

/// « 15 déc. 2026 » : l'année est toujours écrite.
pub fn short_dated(day: NaiveDate) -> String {
    format!(
        "{} {} {}",
        day_number(day),
        SHORT_MONTHS[month_index(day)],
        day.year()
    )
}

/// Le lundi de la semaine d'un jour.
pub fn monday(day: NaiveDate) -> NaiveDate {
    day - chrono::Days::new(u64::from(day.weekday().num_days_from_monday()))
}

/// Du premier au dernier jour : « 3 – 12 nov. » dans un même mois,
/// « 16 nov. – 2 déc. » sinon, et « 24 nov. » pour un jour seul.
pub fn span(start: Option<NaiveDate>, end: NaiveDate, today: NaiveDate) -> String {
    match start.filter(|start| *start < end) {
        None => short(end, today),
        Some(start) if (start.year(), start.month()) == (end.year(), end.month()) => {
            format!("{} – {}", start.day(), short(end, today))
        }
        Some(start) => format!("{} – {}", short(start, today), short(end, today)),
    }
}

/// La période d'un projet, au mois près : « depuis février 2025 »,
/// « juin à septembre 2025 », « novembre 2024 à avril 2025 », « octobre 2024 »
/// dans un seul mois, « fin en mars 2026 » sans début.
pub fn months(start: Option<NaiveDate>, end: Option<NaiveDate>) -> String {
    let named = |day: NaiveDate| format!("{} {}", MONTHS[month_index(day)], day.year());
    match (start, end) {
        (None, None) => String::new(),
        (None, Some(end)) => format!("fin en {}", named(end)),
        (Some(start), None) => format!("depuis {}", named(start)),
        (Some(start), Some(end)) if (start.year(), start.month()) == (end.year(), end.month()) => {
            named(end)
        }
        (Some(start), Some(end)) if start.year() == end.year() => {
            format!("{} à {}", MONTHS[month_index(start)], named(end))
        }
        (Some(start), Some(end)) => format!("{} à {}", named(start), named(end)),
    }
}

/// Le repère d'un mois sur une frise : « févr. », ou « févr. 2026 ».
pub fn month_mark(day: NaiveDate, dated: bool) -> String {
    let name = SHORT_MONTHS[month_index(day)];
    if dated {
        format!("{name} {}", day.year())
    } else {
        name.to_owned()
    }
}

/// Le titre d'un mois : « Décembre », ou « Décembre 2025 » pour une autre année.
pub fn month(day: NaiveDate, today: NaiveDate) -> String {
    let name = MONTHS[month_index(day)];
    let mut letters = name.chars();
    let capitalised = match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect::<String>(),
        None => String::new(),
    };
    format!("{capitalised}{}", year_suffix(day, today))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn a_period_is_told_to_the_month() {
        assert_eq!(months(None, None), "");
        assert_eq!(months(Some(day(2025, 2, 10)), None), "depuis février 2025");
        assert_eq!(months(None, Some(day(2026, 3, 2))), "fin en mars 2026");
        assert_eq!(
            months(Some(day(2025, 6, 1)), Some(day(2025, 9, 30))),
            "juin à septembre 2025"
        );
        assert_eq!(
            months(Some(day(2024, 11, 4)), Some(day(2025, 4, 1))),
            "novembre 2024 à avril 2025"
        );
        assert_eq!(
            months(Some(day(2024, 10, 2)), Some(day(2024, 10, 28))),
            "octobre 2024"
        );
        assert_eq!(month_mark(day(2026, 2, 1), false), "févr.");
        assert_eq!(month_mark(day(2026, 1, 1), true), "janv. 2026");
    }

    #[test]
    fn dates_of_the_current_year_have_no_year() {
        let today = day(2026, 12, 26);
        assert_eq!(long(day(2026, 12, 17), today), "17 décembre");
        assert_eq!(short(day(2026, 12, 22), today), "22 déc.");
        assert_eq!(month(day(2026, 11, 3), today), "Novembre");
    }

    #[test]
    fn a_span_writes_its_month_once() {
        let today = day(2026, 12, 28);
        assert_eq!(
            span(Some(day(2026, 11, 3)), day(2026, 11, 12), today),
            "3 – 12 nov."
        );
        assert_eq!(
            span(Some(day(2026, 11, 16)), day(2026, 12, 2), today),
            "16 nov. – 2 déc."
        );
        assert_eq!(
            span(Some(day(2026, 11, 24)), day(2026, 11, 24), today),
            "24 nov."
        );
        assert_eq!(span(None, day(2026, 12, 1), today), "1er déc.");
    }

    #[test]
    fn a_week_starts_on_monday() {
        assert_eq!(monday(day(2026, 12, 28)), day(2026, 12, 28));
        assert_eq!(monday(day(2027, 1, 3)), day(2026, 12, 28));
    }

    #[test]
    fn dates_of_another_year_show_it() {
        let today = day(2027, 1, 4);
        assert_eq!(long(day(2026, 12, 1), today), "1er décembre 2026");
        assert_eq!(short(day(2026, 8, 9), today), "9 août 2026");
        assert_eq!(month(day(2026, 2, 3), today), "Février 2026");
    }
}
