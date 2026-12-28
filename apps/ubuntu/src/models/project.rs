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

/// Un bloc de la page de portfolio du projet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectBloc {
    pub title: String,
    /// `text`, `video`, `demo` ou `carousel`.
    pub kind: String,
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
    pub github_url: Option<String>,
    pub site_url: Option<String>,
    pub stacks: Vec<String>,
    pub started: Option<chrono::NaiveDate>,
    pub ended: Option<chrono::NaiveDate>,
    pub blocs: Vec<ProjectBloc>,
}
