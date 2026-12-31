//! « Ouverts récemment » : les derniers tickets et projets ouverts sur cet
//! ordinateur, gardés dans les préférences.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::gio;
use gtk::prelude::*;

use super::search::Recent;

const KEY: &str = "recently-opened";
/// Plus que la palette n'en montre : une ouverture dont le ticket ou le
/// projet n'existe plus laisse sa place à la suivante.
const KEPT: usize = 12;

fn written(recent: &Recent) -> String {
    match recent {
        Recent::Ticket { project, ticket } => format!("ticket/{project}/{ticket}"),
        Recent::Project(id) => format!("project/{id}"),
    }
}

fn read(text: &str) -> Option<Recent> {
    let (kind, rest) = text.split_once('/')?;
    match kind {
        "ticket" => {
            let (project, ticket) = rest.split_once('/')?;
            Some(Recent::Ticket {
                project: project.to_owned(),
                ticket: ticket.to_owned(),
            })
        }
        "project" => Some(Recent::Project(rest.to_owned())),
        _ => None,
    }
}

struct Inner {
    /// Sans préférences, la liste ne vit que le temps de la session.
    settings: Option<gio::Settings>,
    list: RefCell<Vec<Recent>>,
}

/// La liste des dernières ouvertures, la plus récente d'abord.
#[derive(Clone)]
pub struct Recents(Rc<Inner>);

impl Recents {
    /// La liste gardée dans ces préférences.
    pub fn new(settings: &gio::Settings) -> Self {
        let list = settings
            .strv(KEY)
            .iter()
            .filter_map(|text| read(text))
            .collect();
        Self(Rc::new(Inner {
            settings: Some(settings.clone()),
            list: RefCell::new(list),
        }))
    }

    /// Une liste qui ne s'écrit nulle part.
    pub fn in_memory() -> Self {
        Self(Rc::new(Inner {
            settings: None,
            list: RefCell::default(),
        }))
    }

    pub fn list(&self) -> Vec<Recent> {
        self.0.list.borrow().clone()
    }

    /// Note une ouverture. Rouvrir remonte en tête, sans doublon.
    pub fn record(&self, opening: Recent) {
        {
            let mut list = self.0.list.borrow_mut();
            list.retain(|known| *known != opening);
            list.insert(0, opening);
            list.truncate(KEPT);
        }
        self.save();
    }

    /// Oublie tout : la session est fermée.
    pub fn clear(&self) {
        if self.0.list.borrow().is_empty() {
            return;
        }
        self.0.list.borrow_mut().clear();
        self.save();
    }

    fn save(&self) {
        let Some(settings) = &self.0.settings else {
            return;
        };
        let texts: Vec<String> = self.0.list.borrow().iter().map(written).collect();
        // Une préférence qui ne s'écrit pas laisse la liste en mémoire.
        let _ = settings.set_strv(KEY, texts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticket(n: u32) -> Recent {
        Recent::Ticket {
            project: "projet".to_owned(),
            ticket: format!("ticket-{n}"),
        }
    }

    #[gtk::test]
    fn openings_are_kept_between_sessions_most_recent_first() {
        let settings = crate::settings::in_memory();
        let recents = Recents::new(&settings);
        assert!(recents.list().is_empty());
        recents.record(ticket(1));
        recents.record(Recent::Project("projet".to_owned()));
        // Rouvert, le ticket remonte en tête.
        recents.record(ticket(1));

        let reread = Recents::new(&settings);
        assert_eq!(
            reread.list(),
            [ticket(1), Recent::Project("projet".to_owned())]
        );

        reread.clear();
        assert!(Recents::new(&settings).list().is_empty());
    }

    #[test]
    fn the_list_stays_short() {
        let recents = Recents::in_memory();
        for n in 0..20 {
            recents.record(ticket(n));
        }
        let list = recents.list();
        assert_eq!(list.len(), KEPT);
        assert_eq!(list[0], ticket(19));
    }

    #[test]
    fn an_unreadable_entry_is_skipped() {
        assert_eq!(read("project/abc"), Some(Recent::Project("abc".to_owned())));
        assert_eq!(read("ticket/abc"), None);
        assert_eq!(read("diagramme/abc"), None);
        assert_eq!(read(""), None);
    }
}
