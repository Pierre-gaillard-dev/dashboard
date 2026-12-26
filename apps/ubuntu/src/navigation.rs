//! Les routes de l'app. Une route s'écrit comme un chemin (`projects`,
//! `project/<id>`) : c'est la valeur de l'action `win.navigate`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Home,
    /// La liste des projets.
    Projects,
    /// Un projet, avec ses onglets.
    Project(String),
    Activity,
    Settings,
}

impl Route {
    pub const DEFAULT: Self = Self::Home;

    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "home" => Self::Home,
            "projects" => Self::Projects,
            "activity" => Self::Activity,
            "settings" => Self::Settings,
            _ => {
                let id = path.strip_prefix("project/")?;
                if id.is_empty() {
                    return None;
                }
                Self::Project(id.to_owned())
            }
        })
    }

    pub fn path(&self) -> String {
        match self {
            Self::Project(id) => format!("project/{id}"),
            other => other.page().to_owned(),
        }
    }

    /// Nom de la page de la pile qui affiche cette route. Tous les projets
    /// partagent la même page.
    pub fn page(&self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Projects => "projects",
            Self::Project(_) => "project",
            Self::Activity => "activity",
            Self::Settings => "settings",
        }
    }

    /// Titre affiché dans le fil d'Ariane. Un projet porte son propre nom.
    pub fn title(&self) -> &'static str {
        match self {
            Self::Home => "Accueil",
            Self::Projects => "Projets",
            Self::Project(_) => "Projet",
            Self::Activity => "Activité",
            Self::Settings => "Paramètres",
        }
    }

    /// L'entrée de la barre latérale surlignée pour cette route. Un projet
    /// ouvert garde l'entrée « Projets » : il n'a pas la sienne.
    pub fn entry(&self) -> Self {
        match self {
            Self::Project(_) => Self::Projects,
            other => other.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXED: [Route; 4] = [
        Route::Home,
        Route::Projects,
        Route::Activity,
        Route::Settings,
    ];

    #[test]
    fn fixed_routes_round_trip() {
        for route in FIXED {
            assert_eq!(Route::parse(&route.path()), Some(route));
        }
    }

    #[test]
    fn project_route_keeps_its_id() {
        let route = Route::parse("project/portfolio");
        assert_eq!(route, Some(Route::Project("portfolio".to_owned())));
        assert_eq!(
            route.map(|r| r.path()).as_deref(),
            Some("project/portfolio")
        );
    }

    #[test]
    fn unknown_paths_are_rejected() {
        assert_eq!(Route::parse("nowhere"), None);
        assert_eq!(Route::parse("project/"), None);
        assert_eq!(Route::parse("tickets"), None);
        assert_eq!(Route::parse(""), None);
    }

    #[test]
    fn an_open_project_highlights_the_projects_entry() {
        assert_eq!(
            Route::Project("portfolio".to_owned()).entry(),
            Route::Projects
        );
        assert_eq!(Route::Settings.entry(), Route::Settings);
    }
}
