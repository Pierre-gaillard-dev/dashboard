//! Ce que la palette trouve pour une saisie, et dans quel ordre
//! (`docs/recherche.md`). Rien ici ne touche à l'écran : la fenêtre dessine
//! ce que [`search`] et [`preview`] renvoient.

use std::rc::Rc;

use chrono::NaiveDate;

use crate::dates;
use crate::models::{Category, TicketData};
use crate::services::board::{Arranged, Located, Place};

/// Le nombre de tickets montrés avant « Voir les N tickets ».
const TICKETS_SHOWN: usize = 4;
/// Le nombre d'ouvertures récentes montrées avant la saisie.
pub const RECENT_SHOWN: usize = 5;
/// Le nombre de tickets à faire que « Nouveau ticket » rappelle.
const TODO_SHOWN: usize = 6;

/// Un projet tel que la recherche le lit.
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub color: String,
    pub finished: bool,
    pub presentation: Option<String>,
    pub stacks: Vec<String>,
    /// Ses tickets. `None` tant qu'ils ne sont pas lus.
    pub tickets: Option<Rc<Arranged>>,
}

impl Source {
    fn doing(&self) -> &[TicketData] {
        self.tickets.as_deref().map_or(&[], |all| &all.doing)
    }

    fn todo(&self) -> &[TicketData] {
        self.tickets.as_deref().map_or(&[], |all| &all.todo)
    }
}

/// Ce qui a été ouvert sur cet ordinateur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recent {
    Ticket { project: String, ticket: String },
    Project(String),
}

/// Où en est la lecture des tickets de tous les projets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unread {
    /// Tous sont lus.
    #[default]
    No,
    Loading,
    /// Le serveur ne répond pas.
    Failed,
}

/// Ce que la palette sait au moment où elle cherche.
#[derive(Clone, Debug, Default)]
pub struct Context {
    /// Les projets, supprimés exclus, dans l'ordre de leur liste.
    pub projects: Vec<Source>,
    /// Le projet en cours affiché derrière la palette, s'il y en a un.
    pub project: Option<String>,
    /// La nuit spatiale est le thème affiché.
    pub dark: bool,
    /// Les dernières ouvertures, la plus récente d'abord.
    pub recent: Vec<Recent>,
    pub unread: Unread,
    pub today: NaiveDate,
}

impl Context {
    fn source(&self, id: &str) -> Option<&Source> {
        self.projects.iter().find(|project| project.id == id)
    }

    fn name(&self, id: &str) -> &str {
        self.source(id).map_or("", |project| project.name.as_str())
    }
}

/* ───────────── Saisie ───────────── */

/// Un texte sans accents, sans capitales et sans apostrophes, et pour chacun
/// de ses caractères la place du caractère d'origine.
struct Folded {
    text: String,
    origin: Vec<usize>,
}

impl Folded {
    /// La place, en caractères d'origine, de `needle` et de sa fin.
    fn find(&self, needle: &str) -> Option<(usize, usize)> {
        if needle.is_empty() {
            return None;
        }
        let at = self.text.find(needle)?;
        let first = self.text[..at].chars().count();
        let last = first + needle.chars().count() - 1;
        Some((self.origin[first], self.origin[last] + 1))
    }
}

fn fold_char(character: char) -> Option<char> {
    // Un accent écrit à part de sa lettre.
    if ('\u{0300}'..='\u{036f}').contains(&character) {
        return None;
    }
    let lower = character.to_lowercase().next().unwrap_or(character);
    Some(match lower {
        '\'' | '’' | '‘' | 'ʼ' => ' ',
        'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' | 'ā' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => 'e',
        'î' | 'ï' | 'í' | 'ì' | 'ī' => 'i',
        'ñ' | 'ń' => 'n',
        'ô' | 'ö' | 'ó' | 'ò' | 'õ' | 'ō' | 'ø' => 'o',
        'ù' | 'û' | 'ü' | 'ú' | 'ū' => 'u',
        'ÿ' | 'ý' => 'y',
        'š' | 'ś' => 's',
        'ž' | 'ź' | 'ż' => 'z',
        other => other,
    })
}

fn folded(text: &str) -> Folded {
    let mut result = Folded {
        text: String::with_capacity(text.len()),
        origin: Vec::new(),
    };
    for (at, character) in text.chars().enumerate() {
        if let Some(plain) = fold_char(character) {
            result.text.push(plain);
            result.origin.push(at);
        }
    }
    result
}

/// `text` sans accents, sans capitales et sans apostrophes.
pub fn fold(text: &str) -> String {
    folded(text).text
}

/// Une saisie, prête à être cherchée.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    /// La saisie, sans les espaces qui l'entourent.
    pub text: String,
    whole: String,
    words: Vec<String>,
}

impl Query {
    pub fn new(text: &str) -> Self {
        let text = text.trim().to_owned();
        let whole = fold(&text).trim().to_owned();
        let words = whole.split_whitespace().map(str::to_owned).collect();
        Self { text, whole, words }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Le rang d'un résultat. `None` : un mot de la saisie n'est ni dans
    /// `title` ni dans `more`. Sinon 0 si le titre commence par la saisie,
    /// 1 si un de ses mots commence par elle, 2 si elle est ailleurs dans le
    /// titre, 3 si elle n'y est pas.
    pub fn rank(&self, title: &str, more: &str) -> Option<u32> {
        let (title, more) = (fold(title), fold(more));
        let found = |word: &String| title.contains(word.as_str()) || more.contains(word.as_str());
        if !self.words.iter().all(found) {
            return None;
        }
        let Some(at) = self
            .words
            .first()
            .and_then(|word| title.find(word.as_str()))
        else {
            return Some(3);
        };
        Some(match title[..at].chars().next_back() {
            None => 0,
            Some(before) if !before.is_alphanumeric() => 1,
            Some(_) => 2,
        })
    }

    /// La part de `title` que la saisie désigne, en caractères : la saisie
    /// entière si elle s'y lit, sinon son premier mot.
    pub fn found(&self, title: &str) -> Option<(usize, usize)> {
        let title = folded(title);
        title
            .find(&self.whole)
            .or_else(|| title.find(self.words.first()?))
    }
}

/* ───────────── Résultats ───────────── */

/// Ce que lance une action de la palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    NewTicket,
    NewProject,
    GoHome,
    GoProjects,
    /// Passe à l'autre thème.
    SwitchTheme,
}

impl Action {
    fn title(self, dark: bool) -> &'static str {
        match self {
            Self::NewTicket => "Nouveau ticket",
            Self::NewProject => "Nouveau projet",
            Self::GoHome => "Aller à l'accueil",
            Self::GoProjects => "Aller aux projets",
            Self::SwitchTheme if dark => "Passer au thème clair",
            Self::SwitchTheme => "Passer en nuit spatiale",
        }
    }

    fn icon(self, dark: bool) -> &'static str {
        match self {
            Self::NewTicket | Self::NewProject => "ph-plus-symbolic",
            Self::GoHome => "ph-house-symbolic",
            Self::GoProjects => "ph-planet-symbolic",
            Self::SwitchTheme if dark => "ph-sun-symbolic",
            Self::SwitchTheme => "ph-moon-symbolic",
        }
    }

    /// Son raccourci, s'il en a un qui fonctionne.
    fn keys(self) -> &'static [&'static str] {
        match self {
            Self::NewTicket => &["N"],
            _ => &[],
        }
    }
}

/// Ce qu'une ligne désigne.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Ticket {
        project: String,
        /// La section du ticket de premier niveau qui le porte.
        place: Place,
        /// Ce ticket de premier niveau.
        card: String,
        ticket: Box<TicketData>,
        /// Le ticket dont il est un sous-ticket.
        parent: Option<Box<TicketData>>,
    },
    Project(String),
    Action(Action),
    /// « Voir les N tickets ».
    More,
    /// « Créer le ticket « … » dans … ».
    Create {
        project: String,
        title: String,
    },
}

/// Le dessin à gauche d'une ligne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sign {
    /// La planète d'un projet, par sa couleur.
    Planet(String),
    /// Le rond d'un ticket ouvert.
    Open,
    /// Le rond coché d'un ticket terminé.
    Done,
    Icon(&'static str),
}

/// Ce qui s'écrit à droite d'une ligne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mark {
    None,
    /// Le badge « En cours ».
    Doing,
    Text(String),
    Keys(&'static [&'static str]),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub kind: Kind,
    pub title: String,
    /// La part trouvée du titre, en caractères.
    pub found: Option<(usize, usize)>,
    pub sign: Sign,
    pub mark: Mark,
    /// Son rang dans son groupe : le plus petit d'abord.
    rank: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// Vide : le groupe n'a pas de titre.
    pub title: &'static str,
    pub lines: Vec<Line>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Results {
    pub groups: Vec<Group>,
    /// « Aucun résultat pour « … » ».
    pub none: Option<String>,
    /// Les tickets que « Voir les N tickets » déplie.
    pub hidden: Vec<Line>,
    /// Le nombre de tickets trouvés, montrés ou non.
    pub tickets: usize,
    /// Des tickets manquent à la recherche : ils ne sont pas lus.
    pub unread: Unread,
}

impl Results {
    /// Les lignes dans l'ordre où elles se parcourent.
    pub fn lines(&self) -> impl Iterator<Item = &Line> {
        self.groups.iter().flat_map(|group| group.lines.iter())
    }
}

fn ticket_line(project: &str, found: Located<'_>, rank: u32, query: &Query) -> Line {
    let ticket = found.ticket;
    let sub = found.parent.is_some();
    let done = ticket.is_done() || (sub && found.place == Place::Done);
    // Un ticket en cours avant un ticket à faire, puis les sous-tickets, les
    // terminés, les archivés.
    let place = match found.place {
        Place::Doing => 0,
        Place::Todo => 2,
        Place::Done => 16,
        Place::Archived => 22,
    };
    let depth = match (sub, ticket.is_done()) {
        (false, _) => 0,
        (true, false) => 5,
        (true, true) => 19,
    };
    let mark = match (sub, found.place) {
        (false, Place::Doing) => Mark::Doing,
        (false, Place::Archived) => Mark::Text("Archivé".to_owned()),
        _ if done => Mark::Text("Terminé".to_owned()),
        _ => Mark::None,
    };
    Line {
        kind: Kind::Ticket {
            project: project.to_owned(),
            place: found.place,
            card: found.card.id.clone(),
            ticket: Box::new(ticket.clone()),
            parent: found.parent.cloned().map(Box::new),
        },
        title: ticket.name.clone(),
        found: query.found(&ticket.name),
        sign: if done { Sign::Done } else { Sign::Open },
        mark,
        rank: rank * 10 + place + depth,
    }
}

/// Les sous-tickets de `parent`, à tous les niveaux, qui répondent à la saisie.
fn sub_lines(
    project: &str,
    place: Place,
    card: &TicketData,
    parent: &TicketData,
    query: &Query,
    lines: &mut Vec<Line>,
) {
    for sub in &parent.subs {
        if let Some(rank) = query.rank(&sub.name, "") {
            let found = Located {
                place,
                card,
                ticket: sub,
                parent: Some(parent),
            };
            lines.push(ticket_line(project, found, rank, query));
        }
        sub_lines(project, place, card, sub, query, lines);
    }
}

fn ticket_lines(context: &Context, query: &Query) -> Vec<Line> {
    let mut lines = Vec::new();
    for project in &context.projects {
        let Some(tickets) = &project.tickets else {
            continue;
        };
        for (place, card) in tickets.cards() {
            let feature = card.feature.as_ref().map_or("", |f| f.name.as_str());
            if let Some(rank) = query.rank(&card.name, feature) {
                let found = Located {
                    place,
                    card,
                    ticket: card,
                    parent: None,
                };
                lines.push(ticket_line(&project.id, found, rank, query));
            }
            sub_lines(&project.id, place, card, card, query, &mut lines);
        }
    }
    sorted(lines)
}

fn project_line(project: &Source, rank: u32, query: &Query) -> Line {
    let doing = project.doing().len();
    let mark = match (project.finished, doing) {
        (true, _) => Mark::Text("Terminé".to_owned()),
        (false, 0) => Mark::None,
        (false, doing) => Mark::Text(format!("{doing} en cours")),
    };
    Line {
        kind: Kind::Project(project.id.clone()),
        title: project.name.clone(),
        found: query.found(&project.name),
        sign: Sign::Planet(project.color.clone()),
        mark,
        rank: rank * 10,
    }
}

fn project_lines(context: &Context, query: &Query) -> Vec<Line> {
    let lines = context
        .projects
        .iter()
        .filter_map(|project| Some(project_line(project, query.rank(&project.name, "")?, query)))
        .collect();
    sorted(lines)
}

/// Le projet où un ticket se crée : celui qui est affiché, s'il est en cours.
fn open_project(context: &Context) -> Option<&Source> {
    context
        .source(context.project.as_deref()?)
        .filter(|project| !project.finished)
}

fn action_lines(context: &Context, query: &Query) -> Vec<Line> {
    let mut actions = Vec::new();
    // Un ticket se crée dans le projet affiché.
    if open_project(context).is_some() {
        actions.push(Action::NewTicket);
    }
    actions.extend([
        Action::NewProject,
        Action::GoHome,
        Action::GoProjects,
        Action::SwitchTheme,
    ]);
    let lines = actions
        .into_iter()
        .filter_map(|action| {
            let title = action.title(context.dark);
            Some(Line {
                kind: Kind::Action(action),
                title: title.to_owned(),
                found: query.found(title),
                sign: Sign::Icon(action.icon(context.dark)),
                mark: match action.keys() {
                    [] => Mark::None,
                    keys => Mark::Keys(keys),
                },
                rank: query.rank(title, "")? * 10,
            })
        })
        .collect();
    sorted(lines)
}

/// Trie par rang, sans changer l'ordre des lignes de même rang.
fn sorted(mut lines: Vec<Line>) -> Vec<Line> {
    lines.sort_by_key(|line| line.rank);
    lines
}

/// Les dernières ouvertures qui existent encore.
fn recent_lines(context: &Context, query: &Query) -> Vec<Line> {
    context
        .recent
        .iter()
        .filter_map(|recent| match recent {
            Recent::Ticket { project, ticket } => {
                let tickets = context.source(project)?.tickets.as_ref()?;
                Some(ticket_line(project, tickets.locate(ticket)?, 0, query))
            }
            Recent::Project(id) => Some(project_line(context.source(id)?, 0, query)),
        })
        .take(RECENT_SHOWN)
        .collect()
}

/// Ce que la palette montre pour `text`. `unfolded` : « Voir les N tickets »
/// a été choisi, tous les tickets trouvés sont montrés.
pub fn search(context: &Context, text: &str, unfolded: bool) -> Results {
    let query = Query::new(text);
    let actions = action_lines(context, &query);
    if query.is_empty() {
        let groups = [
            ("Ouverts récemment", recent_lines(context, &query)),
            ("Actions", actions),
        ];
        return Results {
            groups: groups
                .into_iter()
                .filter(|(_, lines)| !lines.is_empty())
                .map(|(title, lines)| Group { title, lines })
                .collect(),
            ..Results::default()
        };
    }

    let tickets = ticket_lines(context, &query);
    let projects = project_lines(context, &query);
    let found = tickets.len();
    let mut results = Results {
        tickets: found,
        unread: context.unread,
        ..Results::default()
    };
    if tickets.is_empty() && projects.is_empty() && actions.is_empty() {
        // Des tickets pas encore lus répondent peut-être à la saisie.
        if context.unread == Unread::No {
            results.none = Some(format!("Aucun résultat pour « {} »", query.text));
            if let Some(project) = open_project(context) {
                let title = format!("Créer le ticket « {} » dans {}", query.text, project.name);
                results.groups.push(Group {
                    title: "",
                    lines: vec![Line {
                        kind: Kind::Create {
                            project: project.id.clone(),
                            title: query.text.clone(),
                        },
                        title,
                        found: None,
                        sign: Sign::Icon("ph-plus-symbolic"),
                        mark: Mark::None,
                        rank: 0,
                    }],
                });
            }
        }
        return results;
    }

    // Le groupe qui a le meilleur résultat passe en premier. À rang égal :
    // les tickets, les projets, les actions.
    let best = |lines: &[Line], after: u32| lines.first().map(|line| line.rank + after);
    let mut shown = tickets;
    if !unfolded && found > TICKETS_SHOWN + 1 {
        results.hidden = shown.split_off(TICKETS_SHOWN);
        shown.push(Line {
            kind: Kind::More,
            title: format!("Voir les {found} tickets"),
            found: None,
            sign: Sign::Icon("ph-caret-down-symbolic"),
            mark: Mark::None,
            rank: u32::MAX,
        });
    }
    let mut groups = [
        (best(&shown, 0), "Tickets", shown),
        (best(&projects, 1), "Projets", projects),
        (best(&actions, 4), "Actions", actions),
    ];
    groups.sort_by_key(|(best, _, _)| *best);
    results.groups = groups
        .into_iter()
        .filter(|(_, _, lines)| !lines.is_empty())
        .map(|(_, title, lines)| Group { title, lines })
        .collect();
    results
}

/* ───────────── Aperçu ───────────── */

/// La pastille d'une information de l'aperçu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Dot {
    None,
    /// La couleur d'un projet.
    Planet(String),
    /// La couleur d'une feature, `#RRGGBB`.
    Feature(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Meta {
    pub dot: Dot,
    pub text: String,
}

impl Meta {
    fn plain(text: impl Into<String>) -> Self {
        Self {
            dot: Dot::None,
            text: text.into(),
        }
    }
}

/// Le texte d'un aperçu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Text {
    /// La description d'un ticket.
    Markdown(String),
    Plain(String),
}

/// Une ligne de la liste d'un aperçu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub sign: Sign,
    pub text: String,
    /// Le résultat choisi, parmi ses voisins.
    pub strong: bool,
    pub muted: bool,
    /// Ce qui s'écrit à droite.
    pub detail: String,
}

impl Item {
    fn new(sign: Sign, text: &str) -> Self {
        Self {
            sign,
            text: text.to_owned(),
            strong: false,
            muted: false,
            detail: String::new(),
        }
    }

    fn ticket(ticket: &TicketData) -> Self {
        Self::new(Sign::Open, &ticket.name)
    }
}

/// L'aperçu du résultat choisi, de haut en bas.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preview {
    /// La planète du projet, à gauche du titre.
    pub planet: Option<String>,
    pub title: String,
    pub metas: Vec<Meta>,
    pub text: Option<Text>,
    /// Le raccourci de l'action.
    pub keys: &'static [&'static str],
    /// La vignette de l'app dans l'autre thème : `true` pour la nuit.
    pub theme: Option<bool>,
    /// Les technologies d'un projet.
    pub stacks: String,
    pub list_title: String,
    pub list: Vec<Item>,
}

fn ticket_preview(
    context: &Context,
    project: &str,
    place: Place,
    ticket: &TicketData,
    parent: Option<&TicketData>,
) -> Preview {
    let color = context.source(project).map_or("", |p| p.color.as_str());
    let status = if ticket.archived {
        "Archivé"
    } else {
        ticket.category.label()
    };
    let mut metas = vec![
        Meta {
            dot: Dot::Planet(color.to_owned()),
            text: context.name(project).to_owned(),
        },
        Meta::plain(status),
    ];
    if let Some(feature) = &ticket.feature {
        metas.push(Meta {
            dot: Dot::Feature(feature.color.clone()),
            text: feature.name.clone(),
        });
    }
    let today = context.today;
    let mut preview = Preview {
        title: ticket.name.clone(),
        ..Preview::default()
    };
    match parent {
        // Un sous-ticket se lit parmi ceux de son parent.
        Some(parent) => {
            preview.list_title = format!("Dans « {} »", parent.name);
            preview.list = parent
                .subs
                .iter()
                .map(|sub| {
                    let done = sub.is_done() || place == Place::Done;
                    let chosen = sub.id == ticket.id;
                    Item {
                        sign: if done { Sign::Done } else { Sign::Open },
                        text: sub.name.clone(),
                        strong: chosen,
                        muted: done && !chosen,
                        detail: String::new(),
                    }
                })
                .collect();
        }
        None => {
            match (ticket.category, ticket.started, ticket.ended) {
                (Category::Done, started, Some(ended)) => {
                    let days = match started.filter(|started| *started != ended) {
                        Some(started) => format!(
                            "{} – {}",
                            dates::long(started, today),
                            dates::long(ended, today)
                        ),
                        None => dates::long(ended, today),
                    };
                    metas.push(Meta::plain(days));
                }
                (Category::InProgress, Some(started), _) => {
                    metas.push(Meta::plain(format!(
                        "Commencé le {}",
                        dates::long(started, today)
                    )));
                }
                _ => {}
            }
            preview.text = ticket.body.clone().map(Text::Markdown);
            if !ticket.subs.is_empty() {
                preview.list_title = "Sous-tickets".to_owned();
                preview.list = ticket
                    .subs
                    .iter()
                    .map(|sub| {
                        let done = sub.is_done() || ticket.is_done();
                        Item {
                            sign: if done { Sign::Done } else { Sign::Open },
                            muted: done,
                            ..Item::ticket(sub)
                        }
                    })
                    .collect();
            }
        }
    }
    preview.metas = metas;
    preview
}

fn project_preview(project: &Source) -> Preview {
    let mut preview = Preview {
        planet: Some(project.color.clone()),
        title: project.name.clone(),
        text: project.presentation.clone().map(Text::Plain),
        stacks: project.stacks.join(" · "),
        ..Preview::default()
    };
    // Ses compteurs ne se lisent qu'une fois ses tickets lus.
    if let Some(tickets) = &project.tickets {
        let done = tickets.done.len();
        preview.metas = vec![
            Meta::plain(format!("{} en cours", tickets.doing.len())),
            Meta::plain(format!("{} à faire", tickets.todo.len())),
            Meta::plain(format!(
                "{done} {}",
                if done > 1 { "terminés" } else { "terminé" }
            )),
        ];
        if !tickets.doing.is_empty() {
            preview.list_title = "En cours".to_owned();
            preview.list = tickets.doing.iter().map(Item::ticket).collect();
        }
    }
    preview
}

fn action_preview(context: &Context, action: Action) -> Preview {
    let mut preview = Preview {
        title: action.title(context.dark).to_owned(),
        keys: action.keys(),
        ..Preview::default()
    };
    let active = || context.projects.iter().filter(|project| !project.finished);
    match action {
        Action::NewTicket => {
            if let Some(project) = open_project(context) {
                preview.metas = vec![Meta {
                    dot: Dot::Planet(project.color.clone()),
                    text: project.name.clone(),
                }];
                preview.text = Some(Text::Plain("Ajouté dans « À faire ».".to_owned()));
                // De quoi voir un doublon avant de créer.
                if !project.todo().is_empty() {
                    preview.list_title = "Déjà à faire".to_owned();
                    preview.list = project
                        .todo()
                        .iter()
                        .take(TODO_SHOWN)
                        .map(|ticket| Item {
                            muted: true,
                            ..Item::ticket(ticket)
                        })
                        .collect();
                }
            }
        }
        Action::NewProject => {
            preview.text = Some(Text::Plain(
                "Nom, couleur, dépôt GitHub, technologies et date de début.".to_owned(),
            ));
        }
        Action::GoHome => {
            preview.list = active()
                .flat_map(|project| {
                    project.doing().iter().map(|ticket| Item {
                        detail: project.name.clone(),
                        ..Item::ticket(ticket)
                    })
                })
                .collect();
            if !preview.list.is_empty() {
                preview.list_title = "En cours".to_owned();
            }
        }
        Action::GoProjects => {
            preview.list = active()
                .map(|project| Item {
                    detail: match project.doing().len() {
                        0 => String::new(),
                        doing => format!("{doing} en cours"),
                    },
                    ..Item::new(Sign::Planet(project.color.clone()), &project.name)
                })
                .collect();
            if !preview.list.is_empty() {
                preview.list_title = "Projets en cours".to_owned();
            }
        }
        Action::SwitchTheme => preview.theme = Some(!context.dark),
    }
    preview
}

/// L'aperçu d'une ligne. « Créer le ticket » n'en a pas.
pub fn preview(context: &Context, results: &Results, line: &Line) -> Option<Preview> {
    Some(match &line.kind {
        Kind::Ticket {
            project,
            place,
            ticket,
            parent,
            ..
        } => ticket_preview(context, project, *place, ticket, parent.as_deref()),
        Kind::Project(id) => project_preview(context.source(id)?),
        Kind::Action(action) => action_preview(context, *action),
        Kind::More => Preview {
            title: format!("{} tickets", results.tickets),
            list_title: "Pas encore affichés".to_owned(),
            list: results
                .hidden
                .iter()
                .map(|hidden| Item::new(hidden.sign.clone(), &hidden.title))
                .collect(),
            ..Preview::default()
        },
        Kind::Create { .. } => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Feature;

    fn day(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).expect("un jour qui existe")
    }

    fn ticket(id: &str, name: &str, category: Category) -> TicketData {
        TicketData {
            id: id.to_owned(),
            name: name.to_owned(),
            category,
            ..TicketData::default()
        }
    }

    fn sub(parent: &str, id: &str, name: &str, category: Category) -> TicketData {
        TicketData {
            parent: Some(parent.to_owned()),
            ..ticket(id, name, category)
        }
    }

    fn feature(name: &str) -> Option<Feature> {
        Some(Feature {
            id: name.to_owned(),
            name: name.to_owned(),
            color: "#5A78C8".to_owned(),
        })
    }

    /// Un dashboard en cours, un portfolio en cours et un vieux site terminé.
    fn context() -> Context {
        let dashboard = Arranged {
            doing: vec![
                TicketData {
                    feature: feature("Diagrammes"),
                    started: Some(day(12, 17)),
                    body: Some("Les **cartes** d'abord.".to_owned()),
                    subs: vec![
                        sub("t1", "s1", "Lire le DBML", Category::Done),
                        sub("t1", "s2", "Dessiner les tables", Category::Todo),
                    ],
                    ..ticket("t1", "Éditeur de diagrammes", Category::InProgress)
                },
                ticket("t2", "Palette de commandes", Category::InProgress),
            ],
            todo: vec![
                ticket("t3", "Diagramme de séquence", Category::Todo),
                ticket("t4", "Export du portfolio", Category::Todo),
                TicketData {
                    feature: feature("Diagrammes"),
                    ..ticket("t5", "Zoom à la molette", Category::Todo)
                },
            ],
            done: vec![TicketData {
                started: Some(day(11, 3)),
                ended: Some(day(11, 12)),
                ..ticket("t6", "Diagramme d'architecture", Category::Done)
            }],
            archived: vec![TicketData {
                archived: true,
                ..ticket("t7", "Diagrammes en ASCII", Category::Todo)
            }],
        };
        let portfolio = Arranged {
            doing: vec![ticket("p1", "Page d'accueil", Category::InProgress)],
            ..Arranged::default()
        };
        Context {
            projects: vec![
                Source {
                    id: "dashboard".to_owned(),
                    name: "Dashboard Overkill".to_owned(),
                    color: "purple".to_owned(),
                    presentation: Some("Le tableau de bord.".to_owned()),
                    stacks: vec!["TypeScript".to_owned(), "Hono".to_owned()],
                    tickets: Some(Rc::new(dashboard)),
                    ..Source::default()
                },
                Source {
                    id: "portfolio".to_owned(),
                    name: "Portfolio".to_owned(),
                    color: "blue".to_owned(),
                    tickets: Some(Rc::new(portfolio)),
                    ..Source::default()
                },
                Source {
                    id: "site".to_owned(),
                    name: "Ancien site".to_owned(),
                    color: "grey".to_owned(),
                    finished: true,
                    tickets: Some(Rc::new(Arranged::default())),
                    ..Source::default()
                },
            ],
            project: Some("dashboard".to_owned()),
            today: day(12, 31),
            ..Context::default()
        }
    }

    fn titles(group: &Group) -> Vec<&str> {
        group.lines.iter().map(|line| line.title.as_str()).collect()
    }

    fn groups(results: &Results) -> Vec<&str> {
        results.groups.iter().map(|group| group.title).collect()
    }

    fn group<'a>(results: &'a Results, title: &str) -> &'a Group {
        results
            .groups
            .iter()
            .find(|group| group.title == title)
            .unwrap_or_else(|| panic!("pas de groupe « {title} »"))
    }

    #[test]
    fn accents_capitals_and_apostrophes_do_not_count() {
        assert_eq!(fold("Éditeur d’Été"), "editeur d ete");
        assert_eq!(fold("L'ÎLE"), "l ile");
        // Un accent écrit à part de sa lettre.
        assert_eq!(fold("e\u{301}te\u{301}"), "ete");

        let query = Query::new("  d'ete ");
        assert_eq!(query.text, "d'ete");
        assert_eq!(query.rank("Éditeur d’Été", ""), Some(2));
        assert_eq!(query.found("Éditeur d’Été"), Some((8, 13)));
        // La place se compte dans le titre tel qu'il est écrit.
        assert_eq!(
            Query::new("ete").found("e\u{301}te\u{301} 2026"),
            Some((0, 4))
        );
    }

    #[test]
    fn every_word_must_be_found() {
        let query = Query::new("zoom diag");
        // Le second mot est dans la feature.
        assert_eq!(query.rank("Zoom à la molette", "Diagrammes"), Some(0));
        assert_eq!(query.rank("Zoom à la molette", ""), None);
        // La saisie entière n'est pas dans le titre : son premier mot l'est.
        assert_eq!(query.found("Zoom à la molette"), Some((0, 4)));
        assert_eq!(
            Query::new("molette zoom").found("Zoom à la molette"),
            Some((10, 17))
        );
    }

    #[test]
    fn a_title_that_starts_with_the_text_comes_first() {
        let query = Query::new("diag");
        assert_eq!(query.rank("Diagramme de séquence", ""), Some(0));
        assert_eq!(query.rank("Éditeur de diagrammes", ""), Some(1));
        assert_eq!(query.rank("Schéma (diagramme)", ""), Some(1));
        assert_eq!(query.rank("Autodiagnostic", ""), Some(2));
        assert_eq!(query.rank("Zoom à la molette", "Diagrammes"), Some(3));
        assert_eq!(query.rank("Palette", ""), None);
    }

    #[test]
    fn before_typing_recent_openings_then_actions() {
        let mut context = context();
        context.recent = vec![
            Recent::Ticket {
                project: "dashboard".to_owned(),
                ticket: "s2".to_owned(),
            },
            Recent::Project("portfolio".to_owned()),
            // Supprimés depuis : ils ne se montrent plus.
            Recent::Project("perdu".to_owned()),
            Recent::Ticket {
                project: "dashboard".to_owned(),
                ticket: "perdu".to_owned(),
            },
            Recent::Ticket {
                project: "dashboard".to_owned(),
                ticket: "t6".to_owned(),
            },
        ];
        let results = search(&context, "", false);
        assert_eq!(groups(&results), ["Ouverts récemment", "Actions"]);
        let recent = group(&results, "Ouverts récemment");
        assert_eq!(
            titles(recent),
            [
                "Dessiner les tables",
                "Portfolio",
                "Diagramme d'architecture"
            ]
        );
        assert_eq!(recent.lines[1].mark, Mark::Text("1 en cours".to_owned()));
        assert_eq!(recent.lines[2].mark, Mark::Text("Terminé".to_owned()));
        assert_eq!(recent.lines[2].sign, Sign::Done);
        assert_eq!(
            titles(group(&results, "Actions")),
            [
                "Nouveau ticket",
                "Nouveau projet",
                "Aller à l'accueil",
                "Aller aux projets",
                "Passer en nuit spatiale"
            ]
        );
        assert_eq!(results.unread, Unread::No);
    }

    #[test]
    fn only_the_five_last_openings_are_shown() {
        let mut context = context();
        context.recent = ["t1", "t2", "t3", "t4", "t5", "t6"]
            .iter()
            .map(|ticket| Recent::Ticket {
                project: "dashboard".to_owned(),
                ticket: (*ticket).to_owned(),
            })
            .collect();
        let results = search(&context, "", false);
        assert_eq!(
            group(&results, "Ouverts récemment").lines.len(),
            RECENT_SHOWN
        );
    }

    #[test]
    fn nothing_opened_yet_leaves_the_actions_alone() {
        let results = search(&context(), "  ", false);
        assert_eq!(groups(&results), ["Actions"]);
    }

    #[test]
    fn a_ticket_is_created_in_the_shown_project_only() {
        let mut context = context();
        let first = |context: &Context| search(context, "", false).groups[0].lines[0].title.clone();
        assert_eq!(first(&context), "Nouveau ticket");
        // Hors d'un projet, ou dans un projet terminé.
        context.project = None;
        assert_eq!(first(&context), "Nouveau projet");
        context.project = Some("site".to_owned());
        assert_eq!(first(&context), "Nouveau projet");
    }

    #[test]
    fn the_theme_action_names_the_other_theme() {
        let mut context = context();
        context.dark = true;
        let results = search(&context, "thème", false);
        let line = &group(&results, "Actions").lines[0];
        assert_eq!(line.title, "Passer au thème clair");
        assert_eq!(line.found, Some((10, 15)));
        let preview = preview(&context, &results, line).expect("un aperçu");
        assert_eq!(preview.theme, Some(false));
    }

    #[test]
    fn tickets_are_ordered_by_match_then_by_state() {
        let results = search(&context(), "diag", true);
        assert_eq!(
            titles(group(&results, "Tickets")),
            [
                // Commencent par la saisie : à faire, puis terminé, archivé.
                "Diagramme de séquence",
                // Un mot commence par elle, dans un ticket en cours.
                "Éditeur de diagrammes",
                "Diagramme d'architecture",
                "Diagrammes en ASCII",
                // Dans la feature seulement.
                "Zoom à la molette",
            ]
        );
        let tickets = group(&results, "Tickets");
        assert_eq!(tickets.lines[0].found, Some((0, 4)));
        assert_eq!(tickets.lines[1].found, Some((11, 15)));
        assert_eq!(tickets.lines[1].mark, Mark::Doing);
        assert_eq!(tickets.lines[3].mark, Mark::Text("Archivé".to_owned()));
        assert_eq!(tickets.lines[4].found, None);
    }

    #[test]
    fn sub_tickets_are_searched_after_open_tickets() {
        let mut context = context();
        // Un ticket à faire du même nom qu'un sous-ticket.
        let mut dashboard = (**context.projects[0].tickets.as_ref().unwrap()).clone();
        dashboard
            .todo
            .push(ticket("t8", "Dessiner le logo", Category::Todo));
        context.projects[0].tickets = Some(Rc::new(dashboard));

        let results = search(&context, "dessiner", false);
        let tickets = group(&results, "Tickets");
        assert_eq!(titles(tickets), ["Dessiner le logo", "Dessiner les tables"]);
        let Kind::Ticket { card, parent, .. } = &tickets.lines[1].kind else {
            panic!("un ticket");
        };
        assert_eq!(card, "t1");
        assert_eq!(parent.as_ref().map(|parent| parent.id.as_str()), Some("t1"));

        // Un sous-ticket terminé se dit terminé.
        let results = search(&context, "dbml", false);
        let line = &group(&results, "Tickets").lines[0];
        assert_eq!(line.sign, Sign::Done);
        assert_eq!(line.mark, Mark::Text("Terminé".to_owned()));
    }

    #[test]
    fn the_group_with_the_best_result_comes_first() {
        let results = search(&context(), "portfolio", false);
        // Le projet avant le ticket qui le cite.
        assert_eq!(groups(&results), ["Projets", "Tickets"]);
        assert_eq!(titles(group(&results, "Tickets")), ["Export du portfolio"]);

        // À rang égal, les tickets d'abord.
        let results = search(&context(), "pa", false);
        assert_eq!(groups(&results), ["Tickets", "Actions"]);
        assert_eq!(
            titles(group(&results, "Tickets")),
            ["Palette de commandes", "Page d'accueil"]
        );
        assert_eq!(
            titles(group(&results, "Actions")),
            ["Passer en nuit spatiale"]
        );
    }

    #[test]
    fn many_tickets_fold_behind_a_line_that_shows_them() {
        let mut context = context();
        let mut dashboard = (**context.projects[0].tickets.as_ref().unwrap()).clone();
        for n in 0..8 {
            dashboard.todo.push(ticket(
                &format!("d{n}"),
                &format!("Diagramme {n}"),
                Category::Todo,
            ));
        }
        context.projects[0].tickets = Some(Rc::new(dashboard));

        let results = search(&context, "diag", false);
        let tickets = group(&results, "Tickets");
        assert_eq!(tickets.lines.len(), 5);
        assert_eq!(tickets.lines[4].title, "Voir les 13 tickets");
        assert_eq!(tickets.lines[4].kind, Kind::More);
        assert_eq!(results.hidden.len(), 9);
        let preview = preview(&context, &results, &tickets.lines[4]).expect("un aperçu");
        assert_eq!(preview.title, "13 tickets");
        assert_eq!(preview.list_title, "Pas encore affichés");
        assert_eq!(preview.list.len(), 9);

        // Dépliés, ils sont tous là, sans la ligne qui les annonçait.
        let results = search(&context, "diag", true);
        assert_eq!(group(&results, "Tickets").lines.len(), 13);
        assert!(results.hidden.is_empty());
    }

    #[test]
    fn five_tickets_are_all_shown() {
        let results = search(&context(), "diag", false);
        assert_eq!(group(&results, "Tickets").lines.len(), 5);
        assert!(results.hidden.is_empty());
    }

    #[test]
    fn a_finished_project_is_found_and_says_so() {
        let results = search(&context(), "ancien", false);
        let line = &group(&results, "Projets").lines[0];
        assert_eq!(line.kind, Kind::Project("site".to_owned()));
        assert_eq!(line.mark, Mark::Text("Terminé".to_owned()));
        assert_eq!(line.sign, Sign::Planet("grey".to_owned()));
    }

    #[test]
    fn no_result_offers_to_create_the_ticket_in_the_shown_project() {
        let mut context = context();
        let results = search(&context, " sauvegarde NAS ", false);
        assert_eq!(
            results.none.as_deref(),
            Some("Aucun résultat pour « sauvegarde NAS »")
        );
        assert_eq!(results.groups.len(), 1);
        let line = &results.groups[0].lines[0];
        assert_eq!(
            line.title,
            "Créer le ticket « sauvegarde NAS » dans Dashboard Overkill"
        );
        assert_eq!(
            line.kind,
            Kind::Create {
                project: "dashboard".to_owned(),
                title: "sauvegarde NAS".to_owned()
            }
        );
        assert!(preview(&context, &results, line).is_none());

        // Ailleurs, le message seul.
        context.project = None;
        let results = search(&context, "sauvegarde nas", false);
        assert!(results.none.is_some());
        assert!(results.groups.is_empty());
    }

    #[test]
    fn unread_tickets_are_told_instead_of_no_result() {
        let mut context = context();
        context.unread = Unread::Loading;
        for project in &mut context.projects {
            project.tickets = None;
        }
        let results = search(&context, "sauvegarde", false);
        assert_eq!(results.none, None);
        assert!(results.groups.is_empty());
        assert_eq!(results.unread, Unread::Loading);

        // Les projets et les actions se cherchent sans attendre.
        context.unread = Unread::Failed;
        let results = search(&context, "port", false);
        assert_eq!(groups(&results), ["Projets"]);
        assert_eq!(results.unread, Unread::Failed);
        let line = &results.groups[0].lines[0];
        assert_eq!(line.mark, Mark::None);
        let preview = preview(&context, &results, line).expect("un aperçu");
        assert!(preview.metas.is_empty());
    }

    #[test]
    fn a_ticket_preview_tells_its_project_state_feature_and_start() {
        let context = context();
        let results = search(&context, "éditeur", false);
        let preview = preview(&context, &results, &results.groups[0].lines[0]).expect("un aperçu");
        assert_eq!(preview.title, "Éditeur de diagrammes");
        assert_eq!(
            preview.metas,
            [
                Meta {
                    dot: Dot::Planet("purple".to_owned()),
                    text: "Dashboard Overkill".to_owned()
                },
                Meta::plain("En cours"),
                Meta {
                    dot: Dot::Feature("#5A78C8".to_owned()),
                    text: "Diagrammes".to_owned()
                },
                Meta::plain("Commencé le 17 décembre"),
            ]
        );
        assert_eq!(
            preview.text,
            Some(Text::Markdown("Les **cartes** d'abord.".to_owned()))
        );
        assert_eq!(preview.list_title, "Sous-tickets");
        assert_eq!(
            preview.list,
            [
                Item {
                    sign: Sign::Done,
                    muted: true,
                    ..Item::new(Sign::Done, "Lire le DBML")
                },
                Item::new(Sign::Open, "Dessiner les tables"),
            ]
        );
    }

    #[test]
    fn a_finished_ticket_preview_tells_both_dates() {
        let context = context();
        let results = search(&context, "architecture", false);
        let preview = preview(&context, &results, &results.groups[0].lines[0]).expect("un aperçu");
        assert_eq!(preview.metas[1], Meta::plain("Terminé"));
        assert_eq!(preview.metas[2], Meta::plain("3 novembre – 12 novembre"));

        let results = search(&context, "ascii", false);
        let archived = preview_of(&context, &results);
        assert_eq!(archived.metas[1], Meta::plain("Archivé"));
    }

    fn preview_of(context: &Context, results: &Results) -> Preview {
        preview(context, results, &results.groups[0].lines[0]).expect("un aperçu")
    }

    #[test]
    fn a_sub_ticket_preview_shows_it_among_its_siblings() {
        let context = context();
        let results = search(&context, "tables", false);
        let preview = preview_of(&context, &results);
        assert_eq!(preview.metas.len(), 2);
        assert_eq!(preview.metas[1], Meta::plain("À faire"));
        assert_eq!(preview.text, None);
        assert_eq!(preview.list_title, "Dans « Éditeur de diagrammes »");
        let strong: Vec<bool> = preview.list.iter().map(|item| item.strong).collect();
        assert_eq!(strong, [false, true]);
        assert!(preview.list[0].muted);
    }

    #[test]
    fn a_project_preview_counts_its_tickets() {
        let context = context();
        let results = search(&context, "dashboard", false);
        let preview = preview_of(&context, &results);
        assert_eq!(preview.planet.as_deref(), Some("purple"));
        assert_eq!(
            preview.metas,
            [
                Meta::plain("2 en cours"),
                Meta::plain("3 à faire"),
                Meta::plain("1 terminé"),
            ]
        );
        assert_eq!(
            preview.text,
            Some(Text::Plain("Le tableau de bord.".to_owned()))
        );
        assert_eq!(preview.stacks, "TypeScript · Hono");
        assert_eq!(preview.list_title, "En cours");
        assert_eq!(preview.list.len(), 2);
    }

    #[test]
    fn action_previews_show_what_the_action_leads_to() {
        let context = context();
        let results = search(&context, "", false);
        let of = |title: &str| {
            let line = results
                .lines()
                .find(|line| line.title == title)
                .unwrap_or_else(|| panic!("pas d'action « {title} »"));
            preview(&context, &results, line).expect("un aperçu")
        };

        let new_ticket = of("Nouveau ticket");
        assert_eq!(new_ticket.keys, ["N"]);
        assert_eq!(new_ticket.metas[0].text, "Dashboard Overkill");
        assert_eq!(new_ticket.list_title, "Déjà à faire");
        assert_eq!(new_ticket.list.len(), 3);
        assert!(new_ticket.list.iter().all(|item| item.muted));

        let home = of("Aller à l'accueil");
        assert_eq!(home.list_title, "En cours");
        let details: Vec<&str> = home.list.iter().map(|item| item.detail.as_str()).collect();
        assert_eq!(
            details,
            ["Dashboard Overkill", "Dashboard Overkill", "Portfolio"]
        );

        let projects = of("Aller aux projets");
        assert_eq!(projects.list_title, "Projets en cours");
        // Le projet terminé n'y est pas.
        assert_eq!(projects.list.len(), 2);
        assert_eq!(projects.list[0].sign, Sign::Planet("purple".to_owned()));
        assert_eq!(projects.list[0].detail, "2 en cours");

        assert_eq!(of("Passer en nuit spatiale").theme, Some(true));
        assert!(of("Nouveau projet").text.is_some());
    }
}
