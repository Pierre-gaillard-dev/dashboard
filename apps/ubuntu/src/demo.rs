//! Données de démonstration, en attendant l'API. C'est le seul endroit où
//! l'app invente des données : le jour où `services/` existe, ce module
//! disparaît et ses appelants lisent les vraies valeurs.

use crate::models::Project;

pub const ACCOUNT_NAME: &str = "Pierre";

pub fn projects() -> Vec<Project> {
    vec![
        Project::new("dashboard", "Dashboard Overkill", "blue"),
        Project::new("portfolio", "Portfolio", "copper"),
        Project::new("diagram", "Éditeur de diagrammes", "teal"),
    ]
}
