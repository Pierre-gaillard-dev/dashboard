use std::cell::RefCell;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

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
        /// Couleur de la planète du projet : `blue`, `copper` ou `teal`.
        #[property(get, set)]
        color: RefCell<String>,
        /// Résumé de ses tickets ouverts : « 6 à faire · 2 en cours ».
        #[property(get, set)]
        counts: RefCell<String>,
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
}

/// Les planètes des projets, dans l'ordre où elles sont attribuées.
const COLORS: [&str; 3] = ["blue", "copper", "teal"];

/// La couleur d'un projet d'après son rang : l'API n'en garde pas.
pub fn color_at(position: usize) -> &'static str {
    COLORS[position % COLORS.len()]
}

/// Le texte d'un bloc dans une langue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlocText {
    pub language: String,
    pub title: String,
    pub content: String,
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
