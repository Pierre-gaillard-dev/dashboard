//! Ce que l'app dit de l'état du serveur : un mot sous le nom du compte, une
//! phrase avec son heure dans le menu du compte et dans les paramètres.

use chrono::{DateTime, Local};

use crate::dates;
use crate::services::link::LinkState;

/// Le mot écrit sous le nom du compte.
pub fn word(state: LinkState) -> &'static str {
    match state {
        LinkState::Synced => "Synchronisé",
        LinkState::Syncing => "Synchronisation",
        LinkState::Offline => "Hors ligne",
    }
}

/// « 14 h 32 », ou « le 30 décembre à 14 h 32 » pour un autre jour que `now`.
fn hour(at: DateTime<Local>, now: DateTime<Local>) -> (bool, String) {
    let hour = at.format("%-H h %M");
    if at.date_naive() == now.date_naive() {
        (true, hour.to_string())
    } else {
        let day = dates::long(at.date_naive(), now.date_naive());
        (false, format!("{day} à {hour}"))
    }
}

/// L'état et son heure : « Synchronisé à l'instant », « Synchronisé à
/// 14 h 32 », « Hors ligne · données de 14 h 32 ». `read_at` est la dernière
/// réponse du serveur.
pub fn sentence(
    state: LinkState,
    read_at: Option<DateTime<Local>>,
    now: DateTime<Local>,
) -> String {
    let word = word(state);
    let Some(read_at) = read_at else {
        return word.to_owned();
    };
    match state {
        LinkState::Syncing => word.to_owned(),
        LinkState::Synced if (now - read_at).num_seconds() < 60 => format!("{word} à l'instant"),
        LinkState::Synced => match hour(read_at, now) {
            (true, hour) => format!("{word} à {hour}"),
            (false, day) => format!("{word} le {day}"),
        },
        LinkState::Offline => match hour(read_at, now) {
            (true, hour) => format!("{word} · données de {hour}"),
            (false, day) => format!("{word} · données du {day}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn the_state_is_told_with_its_hour() {
        let at = |day, hour, minute, second| {
            Local
                .with_ymd_and_hms(2026, 12, day, hour, minute, second)
                .unwrap()
        };
        let now = at(31, 14, 33, 0);
        let told = |state, read_at| sentence(state, read_at, now);

        assert_eq!(told(LinkState::Synced, None), "Synchronisé");
        assert_eq!(
            told(LinkState::Synced, Some(at(31, 14, 32, 30))),
            "Synchronisé à l'instant"
        );
        assert_eq!(
            told(LinkState::Synced, Some(at(31, 9, 5, 0))),
            "Synchronisé à 9 h 05"
        );
        assert_eq!(
            told(LinkState::Synced, Some(at(30, 14, 32, 0))),
            "Synchronisé le 30 décembre à 14 h 32"
        );
        assert_eq!(
            told(LinkState::Syncing, Some(at(31, 14, 32, 0))),
            "Synchronisation"
        );
        assert_eq!(
            told(LinkState::Offline, Some(at(31, 14, 32, 0))),
            "Hors ligne · données de 14 h 32"
        );
        assert_eq!(
            told(LinkState::Offline, Some(at(30, 14, 32, 0))),
            "Hors ligne · données du 30 décembre à 14 h 32"
        );
        assert_eq!(told(LinkState::Offline, None), "Hors ligne");
    }
}
