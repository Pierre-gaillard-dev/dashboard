//! Les routes de l'app. Une route s'écrit comme un chemin (`tickets`,
//! `project/portfolio`) : c'est la valeur de l'action `win.navigate`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Home,
    Tickets,
    Activity,
    Project(String),
    Diagrams,
    Portfolio,
    Settings,
}

impl Route {
    pub const DEFAULT: Self = Self::Home;

    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "home" => Self::Home,
            "tickets" => Self::Tickets,
            "activity" => Self::Activity,
            "diagrams" => Self::Diagrams,
            "portfolio" => Self::Portfolio,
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
            Self::Tickets => "tickets",
            Self::Activity => "activity",
            Self::Project(_) => "project",
            Self::Diagrams => "diagrams",
            Self::Portfolio => "portfolio",
            Self::Settings => "settings",
        }
    }

    /// Titre affiché dans le fil d'Ariane. Un projet porte son propre nom.
    pub fn title(&self) -> &'static str {
        match self {
            Self::Home => "Accueil",
            Self::Tickets => "Tickets",
            Self::Activity => "Activité",
            Self::Project(_) => "Projet",
            Self::Diagrams => "Diagrammes",
            Self::Portfolio => "Contenu portfolio",
            Self::Settings => "Paramètres",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXED: [Route; 6] = [
        Route::Home,
        Route::Tickets,
        Route::Activity,
        Route::Diagrams,
        Route::Portfolio,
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
        assert_eq!(Route::parse(""), None);
    }
}
