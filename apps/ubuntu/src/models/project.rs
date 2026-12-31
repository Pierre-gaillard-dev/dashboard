use std::cell::RefCell;

use chrono::NaiveDate;
use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::TicketData;

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Project)]
    pub struct Project {
        /// Identifiant stable, repris dans la route `project/<id>`.
        #[property(get, construct_only)]
        id: RefCell<String>,
        #[property(get, set)]
        name: RefCell<String>,
        /// Couleur du projet, une de [`PROJECT_COLORS`] : sa planète, le fond
        /// de son image.
        #[property(get, set)]
        color: RefCell<String>,
        /// Résumé de ses tickets ouverts : « 6 à faire · 2 en cours ».
        #[property(get, set)]
        counts: RefCell<String>,
        /// L'adresse de son image principale. Vide : il n'en a pas.
        #[property(get, set)]
        cover: RefCell<String>,
        /// Ses tickets en cours, dans l'ordre de l'onglet Tickets.
        pub(super) doing: RefCell<Vec<TicketData>>,
        /// Ses tickets à faire, dans le même ordre.
        pub(super) todo: RefCell<Vec<TicketData>>,
        /// Le jour de fin de chacun de ses tickets terminés.
        pub(super) ended: RefCell<Vec<NaiveDate>>,
        pub(super) span: RefCell<ProjectSpan>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Project {
        const NAME: &'static str = "OverkillProject";
        type Type = super::Project;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Project {}
}

glib::wrapper! {
    pub struct Project(ObjectSubclass<imp::Project>);
}

impl Project {
    pub fn new(id: &str, name: &str, color: &str) -> Self {
        glib::Object::builder()
            .property("id", id)
            .property("name", name)
            .property("color", color)
            .build()
    }

    /// Ses tickets en cours : la carte du projet montre les premiers.
    pub fn doing(&self) -> Vec<TicketData> {
        self.imp().doing.borrow().clone()
    }

    /// Ses tickets à faire : l'accueil montre le premier quand rien n'est
    /// en cours.
    pub fn todo(&self) -> Vec<TicketData> {
        self.imp().todo.borrow().clone()
    }

    /// Le jour de fin de chacun de ses tickets terminés : la courbe de
    /// l'accueil les compte par mois.
    pub fn ended(&self) -> Vec<NaiveDate> {
        self.imp().ended.borrow().clone()
    }

    /// Pose le résumé de ses tickets de premier niveau. Les tickets passent
    /// avant le texte : c'est `counts` qui prévient la carte, à chaque fois.
    pub fn summarize(&self, counts: &str, tickets: Summary) {
        let imp = self.imp();
        imp.doing.replace(tickets.doing);
        imp.todo.replace(tickets.todo);
        imp.ended.replace(tickets.ended);
        self.set_counts(counts);
    }

    /// Sa place dans le temps, pour la frise et les projets terminés.
    pub fn span(&self) -> ProjectSpan {
        self.imp().span.borrow().clone()
    }

    /// Change ce que la liste sait de sa place dans le temps.
    pub fn update_span(&self, change: impl FnOnce(&mut ProjectSpan)) {
        change(&mut self.imp().span.borrow_mut());
    }

    /// Terminé : sa date de fin est ce jour ou passée.
    pub fn finished(&self, today: NaiveDate) -> bool {
        self.imp().span.borrow().finished(today)
    }
}

/// Les tickets de premier niveau d'un projet, tels que la liste des projets
/// et l'accueil les lisent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub doing: Vec<TicketData>,
    pub todo: Vec<TicketData>,
    /// Le jour de fin des tickets terminés. Un ticket terminé sans date n'y
    /// est pas.
    pub ended: Vec<NaiveDate>,
}

/// Ce que la liste des projets sait d'un projet dans le temps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectSpan {
    pub started: Option<NaiveDate>,
    pub ended: Option<NaiveDate>,
    /// Le jour de sa création dans le dashboard.
    pub created: Option<NaiveDate>,
    /// Le jour de son premier ticket, créé ou commencé.
    pub first_ticket: Option<NaiveDate>,
    /// Le nombre de ses tickets terminés.
    pub done: usize,
    /// Le nom de ses technologies.
    pub stacks: Vec<String>,
    /// La présentation de sa page de portfolio, en français.
    pub presentation: Option<String>,
}

impl ProjectSpan {
    /// Il n'y a pas d'autre statut : la date de fin, ce jour ou passée.
    pub fn finished(&self, today: NaiveDate) -> bool {
        self.ended.is_some_and(|ended| ended <= today)
    }
}

/// Les couleurs d'un projet, dans l'ordre où elles sont proposées : le nom
/// que l'API en garde, puis celui que l'app en dit.
pub const PROJECT_COLORS: [(&str, &str); 7] = [
    ("blue", "Bleu"),
    ("copper", "Cuivre"),
    ("teal", "Sarcelle"),
    ("pink", "Rose"),
    ("purple", "Violet"),
    ("olive", "Olive"),
    ("grey", "Gris"),
];

/// La couleur proposée à un nouveau projet : la première que personne n'a,
/// sinon la moins utilisée. `used` cite la couleur de chaque projet.
pub fn free_color(used: &[String]) -> &'static str {
    PROJECT_COLORS
        .iter()
        .map(|(color, _)| *color)
        .min_by_key(|color| used.iter().filter(|taken| taken == color).count())
        .unwrap_or("blue")
}

/// Ce que dit l'infobulle d'une couleur : son nom, et les projets qui l'ont
/// déjà. « Bleu, déjà pris par Overkill et Portfolio ».
pub fn color_hint(name: &str, holders: &[String]) -> String {
    match holders {
        [] => name.to_owned(),
        [only] => format!("{name}, déjà pris par {only}"),
        [first @ .., last] => format!("{name}, déjà pris par {} et {last}", first.join(", ")),
    }
}

/// Le texte d'un bloc dans une langue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocText {
    pub language: String,
    pub title: String,
    pub content: String,
}

impl BlocText {
    /// Un titre ne dépasse pas cette longueur, un contenu celle-ci.
    pub const TITLE_MAX: i32 = 200;
    pub const CONTENT_MAX: i32 = 100_000;

    /// La langue a un titre ou un contenu.
    pub fn started(&self) -> bool {
        !self.title.trim().is_empty() || !self.content.trim().is_empty()
    }

    /// La langue a son titre et son contenu : elle peut être enregistrée.
    pub fn complete(&self) -> bool {
        !self.title.trim().is_empty() && !self.content.trim().is_empty()
    }
}

/// Un bloc de la page de portfolio du projet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectBloc {
    pub id: String,
    /// Son titre en français, sinon le premier connu.
    pub title: String,
    /// `text`, `video`, `demo` ou `carousel`.
    pub kind: String,
    /// La page intégrée d'une démo ou d'une vidéo.
    pub integration_url: Option<String>,
    /// Ses textes : de quoi le recréer après une suppression annulée.
    pub texts: Vec<BlocText>,
}

/// Ce qui est saisi dans la fenêtre d'un bloc : un texte par langue du
/// projet, vide tant que la langue n'est pas écrite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocDraft {
    /// L'identifiant du bloc. Un bloc pas encore créé en porte un de
    /// passage, que l'API ne connaît pas.
    pub id: String,
    /// Le bloc n'existe pas encore : il sera créé à l'enregistrement.
    pub new: bool,
    pub kind: String,
    /// L'adresse intégrée d'une démo ou d'une vidéo.
    pub url: String,
    pub texts: Vec<BlocText>,
}

impl BlocDraft {
    /// Un bloc vide de ce type, à écrire.
    pub fn new(id: &str, kind: &str, languages: &[String]) -> Self {
        Self {
            id: id.to_owned(),
            new: true,
            kind: kind.to_owned(),
            url: String::new(),
            texts: languages
                .iter()
                .map(|language| BlocText {
                    language: language.clone(),
                    title: String::new(),
                    content: String::new(),
                })
                .collect(),
        }
    }

    /// Ce que la fenêtre montre à l'ouverture d'un bloc enregistré.
    pub fn of(bloc: &ProjectBloc, languages: &[String]) -> Self {
        let mut draft = Self::new(&bloc.id, &bloc.kind, languages);
        draft.new = false;
        draft.url = bloc.integration_url.clone().unwrap_or_default();
        for text in &mut draft.texts {
            if let Some(saved) = bloc
                .texts
                .iter()
                .find(|saved| saved.language == text.language)
            {
                *text = saved.clone();
            }
        }
        draft
    }

    /// Une démo ou une vidéo : le bloc intègre une page.
    pub fn embeds(&self) -> bool {
        matches!(self.kind.as_str(), "demo" | "video")
    }

    /// Le titre du bloc dans la liste : le premier titre écrit.
    pub fn title(&self) -> String {
        self.texts
            .iter()
            .map(|text| text.title.trim())
            .find(|title| !title.is_empty())
            .unwrap_or("Nouveau bloc")
            .to_owned()
    }

    pub fn text(&self, language: &str) -> Option<&BlocText> {
        self.texts.iter().find(|text| text.language == language)
    }

    pub fn text_mut(&mut self, language: &str) -> Option<&mut BlocText> {
        self.texts.iter_mut().find(|text| text.language == language)
    }
}

/// Un projet supprimé, encore récupérable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeletedProject {
    pub id: String,
    pub name: String,
    pub color: String,
    /// Le jour où il sera effacé pour de bon.
    pub erased: NaiveDate,
}

/// Ce qui part avec un projet supprimé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectContents {
    /// Ses tickets de premier niveau, archivés compris.
    pub tickets: usize,
    pub subtickets: usize,
    pub features: usize,
    pub blocs: usize,
    /// Le projet a un dépôt GitHub, que la suppression ne touche pas.
    pub github: bool,
}

impl ProjectContents {
    /// Une ligne par chose qui part, avec son nombre : « 17 », « tickets et
    /// leurs 10 sous-tickets ». Une ligne à zéro ne s'écrit pas.
    pub fn lines(&self) -> Vec<(usize, String)> {
        let plural =
            |count: usize, one: &str, many: &str| (if count > 1 { many } else { one }).to_owned();
        let mut tickets = plural(self.tickets, "ticket", "tickets");
        match (self.tickets, self.subtickets) {
            (_, 0) => {}
            (1, 1) => tickets.push_str(" et son sous-ticket"),
            (1, subs) => tickets.push_str(&format!(" et ses {subs} sous-tickets")),
            (_, 1) => tickets.push_str(" et leur sous-ticket"),
            (_, subs) => tickets.push_str(&format!(" et leurs {subs} sous-tickets")),
        }
        [
            (self.tickets, tickets),
            (self.features, plural(self.features, "feature", "features")),
            (
                self.blocs,
                plural(
                    self.blocs,
                    "bloc de la page de portfolio",
                    "blocs de la page de portfolio",
                ),
            ),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .collect()
    }
}

/// Ce qu'il faut pour créer un projet. Seul le nom est obligatoire : le
/// reste de la fiche se complète ensuite.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewProject {
    pub name: String,
    /// Sa couleur, une de [`PROJECT_COLORS`].
    pub color: String,
    /// L'adresse de son dépôt GitHub.
    pub github: Option<url::Url>,
    /// Les identifiants de ses technologies.
    pub stacks: Vec<String>,
    pub started: Option<NaiveDate>,
}

/// Une technologie du catalogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    pub id: String,
    pub title: String,
    /// Sa couleur, `#RRGGBB`.
    pub color: String,
}

/// La page de portfolio d'un projet dans une langue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectText {
    /// Code de la langue : `fr`, `en`.
    pub language: String,
    /// Le nom du projet et son adresse dans cette langue.
    pub title: String,
    pub slug: String,
    /// Titre de la page pour les moteurs de recherche.
    pub meta_title: Option<String>,
    pub description: Option<String>,
}

impl ProjectText {
    /// La description d'une page de portfolio ne dépasse pas cette longueur.
    pub const DESCRIPTION_MAX: i32 = 500;

    /// Titre et description renseignés : la page est publiable dans cette langue.
    pub fn complete(&self) -> bool {
        self.meta_title.is_some() && self.description.is_some()
    }
}

/// La fiche d'un projet, pour son onglet Infos.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectInfo {
    /// La page de portfolio dans chaque langue.
    pub texts: Vec<ProjectText>,
    pub public: bool,
    /// Mis en avant sur le portfolio.
    pub featured: bool,
    pub cover_url: Option<String>,
    pub github_url: Option<String>,
    pub site_url: Option<String>,
    /// Les technologies du projet, dans l'ordre choisi.
    pub stacks: Vec<Stack>,
    /// Toutes les technologies connues, par ordre alphabétique.
    pub catalog: Vec<Stack>,
    pub started: Option<chrono::NaiveDate>,
    pub ended: Option<chrono::NaiveDate>,
    pub blocs: Vec<ProjectBloc>,
}

impl ProjectInfo {
    /// Une langue au moins a son titre de page et sa présentation : le
    /// projet peut être rendu visible en ligne.
    pub fn publishable(&self) -> bool {
        self.texts.iter().any(ProjectText::complete)
    }
}

/// Un choix fait dans la fiche, appliqué tout de suite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Public(bool),
    Featured(bool),
    /// L'adresse web de l'image principale, ou aucune.
    Cover(Option<url::Url>),
    Links {
        github: Option<url::Url>,
        site: Option<url::Url>,
    },
    /// Les identifiants des technologies du projet, dans l'ordre.
    Stacks(Vec<String>),
    Period {
        start: Option<chrono::NaiveDate>,
        end: Option<chrono::NaiveDate>,
    },
}

impl Change {
    /// Montre ce choix dans une fiche, sans attendre l'API.
    pub fn show(&self, info: &mut ProjectInfo) {
        match self {
            Self::Public(public) => info.public = *public,
            Self::Featured(featured) => info.featured = *featured,
            Self::Cover(address) => info.cover_url = address.clone().map(String::from),
            Self::Links { github, site } => {
                info.github_url = github.clone().map(String::from);
                info.site_url = site.clone().map(String::from);
            }
            Self::Stacks(ids) => {
                info.stacks = ids
                    .iter()
                    .filter_map(|id| info.catalog.iter().find(|stack| &stack.id == id))
                    .cloned()
                    .collect();
            }
            Self::Period { start, end } => {
                info.started = *start;
                info.ended = *end;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn used(colors: &[&str]) -> Vec<String> {
        colors.iter().map(|color| (*color).to_owned()).collect()
    }

    #[test]
    fn a_new_project_gets_the_first_free_color() {
        assert_eq!(free_color(&[]), "blue");
        assert_eq!(free_color(&used(&["blue", "copper"])), "teal");
        // Un trou dans la rangée est comblé d'abord.
        assert_eq!(
            free_color(&used(&["blue", "teal", "copper", "purple"])),
            "pink"
        );
    }

    #[test]
    fn when_every_color_is_taken_the_least_used_is_proposed() {
        let mut taken: Vec<&str> = PROJECT_COLORS.iter().map(|(color, _)| *color).collect();
        // Toutes prises une fois : la première de la rangée.
        assert_eq!(free_color(&used(&taken)), "blue");
        taken.extend(["blue", "copper", "teal", "pink", "olive", "grey"]);
        assert_eq!(free_color(&used(&taken)), "purple");
    }

    #[test]
    fn a_deleted_project_lists_what_leaves_with_it() {
        let texts = |contents: ProjectContents| {
            contents
                .lines()
                .into_iter()
                .map(|(count, text)| format!("{count} {text}"))
                .collect::<Vec<_>>()
        };
        let full = ProjectContents {
            tickets: 17,
            subtickets: 10,
            features: 4,
            blocs: 3,
            github: true,
        };
        assert_eq!(
            texts(full),
            [
                "17 tickets et leurs 10 sous-tickets",
                "4 features",
                "3 blocs de la page de portfolio"
            ]
        );
        let small = ProjectContents {
            tickets: 1,
            subtickets: 2,
            features: 0,
            blocs: 1,
            github: false,
        };
        assert_eq!(
            texts(small),
            [
                "1 ticket et ses 2 sous-tickets",
                "1 bloc de la page de portfolio"
            ]
        );
        assert!(ProjectContents::default().lines().is_empty());
    }

    #[test]
    fn a_color_names_the_projects_that_have_it() {
        let names = |holders: &[&str]| color_hint("Bleu", &used(holders));
        assert_eq!(names(&[]), "Bleu");
        assert_eq!(names(&["Overkill"]), "Bleu, déjà pris par Overkill");
        assert_eq!(
            names(&["Overkill", "Portfolio", "Atlas"]),
            "Bleu, déjà pris par Overkill, Portfolio et Atlas"
        );
    }
}
