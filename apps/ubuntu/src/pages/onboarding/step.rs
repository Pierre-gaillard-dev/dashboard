//! Les étapes de l'écran et ce que chacune affiche. Les textes sont ceux de
//! `docs/connexion.md`.

use crate::services::session::{SessionFailure, SessionState};

/// Durée de l'étape « Connexion réussie » avant l'ouverture de l'app.
pub const SUCCESS_HOLD_MS: u64 = 1900;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// La session enregistrée est en cours de vérification.
    Starting,
    Welcome,
    SignIn,
    /// L'utilisateur se connecte dans le navigateur.
    Waiting,
    Succeeded,
    Failed(SessionFailure),
    /// La session est ouverte : la fenêtre montre l'app.
    Done,
}

/// La page choisie par l'utilisateur tant qu'il n'est pas connecté.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    #[default]
    Welcome,
    SignIn,
}

impl Page {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "welcome" => Some(Self::Welcome),
            "sign-in" => Some(Self::SignIn),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Welcome => "welcome",
            Self::SignIn => "sign-in",
        }
    }
}

/// Ce que la session donne à voir.
pub struct Situation {
    pub state: SessionState,
    pub signing_in: bool,
    pub failure: SessionFailure,
    pub page: Page,
    /// Une connexion vient d'aboutir et l'app n'est pas encore ouverte.
    pub celebrating: bool,
}

impl Step {
    pub fn of(situation: &Situation) -> Self {
        let failed = situation.failure != SessionFailure::None;
        match situation.state {
            SessionState::Unknown if failed => Self::Failed(situation.failure),
            SessionState::Unknown => Self::Starting,
            SessionState::SignedIn if situation.celebrating => Self::Succeeded,
            SessionState::SignedIn => Self::Done,
            SessionState::SignedOut if situation.signing_in => Self::Waiting,
            SessionState::SignedOut if failed => Self::Failed(situation.failure),
            SessionState::SignedOut => match situation.page {
                Page::Welcome => Self::Welcome,
                Page::SignIn => Self::SignIn,
            },
        }
    }

    /// Une connexion qui aboutit depuis cette étape mérite « Connexion réussie ».
    /// La reprise silencieuse du démarrage, elle, ouvre l'app directement.
    pub fn is_interactive(self) -> bool {
        !matches!(self, Self::Starting | Self::Succeeded | Self::Done)
    }

    /// Les noms acceptés par `OVERKILL_ONBOARDING`.
    #[cfg(debug_assertions)]
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "demarrage" => Self::Starting,
            "bienvenue" => Self::Welcome,
            "connexion" => Self::SignIn,
            "attente" => Self::Waiting,
            "reussi" => Self::Succeeded,
            "app" => Self::Done,
            "expiree" => Self::Failed(SessionFailure::Expired),
            "refus" => Self::Failed(SessionFailure::Forbidden),
            "interrompue" => Self::Failed(SessionFailure::Interrupted),
            "serveur" => Self::Failed(SessionFailure::Unreachable),
            "trousseau" => Self::Failed(SessionFailure::Keyring),
            "sans-client" => Self::Failed(SessionFailure::Unconfigured),
            "sans-navigateur" => Self::Failed(SessionFailure::NoBrowser),
            "rejet" => Self::Failed(SessionFailure::Rejected),
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visual {
    /// Le système solaire de la bienvenue.
    Illustration,
    Logo,
    Spinner,
    /// Une pastille d'échec, avec cette icône.
    Trouble(&'static str),
    Success,
}

/// Ce qu'un bouton déclenche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    ShowSignIn,
    /// Relance la reprise du démarrage si c'est elle qui a échoué, sinon la connexion.
    Retry,
    ReopenPage,
    CancelSignIn,
    DismissFailure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub visual: Visual,
    pub title: &'static str,
    pub text: &'static str,
    /// Le grand titre de la bienvenue.
    pub large: bool,
    /// Le bouton « Continuer avec Google » et sa ligne d'aide.
    pub google: bool,
    pub primary: Option<(&'static str, Act)>,
    pub secondary: Option<(&'static str, Act)>,
    pub ghost: Option<(&'static str, Act)>,
    /// Les points d'étape, sur la bienvenue et la connexion seulement.
    pub steps: bool,
    /// À annoncer comme une alerte par un lecteur d'écran.
    pub alert: bool,
}

const X: &str = "ph-x-symbolic";
const INFO: &str = "ph-info-symbolic";

impl View {
    fn new(visual: Visual, title: &'static str, text: &'static str) -> Self {
        Self {
            visual,
            title,
            text,
            large: false,
            google: false,
            primary: None,
            secondary: None,
            ghost: None,
            steps: false,
            alert: false,
        }
    }

    fn trouble(icon: &'static str, title: &'static str, text: &'static str) -> Self {
        Self {
            alert: true,
            ..Self::new(Visual::Trouble(icon), title, text)
        }
    }

    fn with_google(self) -> Self {
        Self {
            google: true,
            ..self
        }
    }

    fn with_retry(self) -> Self {
        Self {
            primary: Some(("Réessayer", Act::Retry)),
            ghost: Some(("Annuler", Act::DismissFailure)),
            ..self
        }
    }

    /// `None` pour [`Step::Done`] : l'écran n'est plus affiché.
    pub fn of(step: Step) -> Option<Self> {
        Some(match step {
            Step::Done => return None,
            Step::Starting => Self::new(Visual::Logo, "Overkill", ""),
            Step::Welcome => Self {
                large: true,
                primary: Some(("Commencer", Act::ShowSignIn)),
                steps: true,
                ..Self::new(
                    Visual::Illustration,
                    "Bienvenue dans Overkill",
                    "Projets, tickets et diagrammes, réunis au même endroit.",
                )
            },
            Step::SignIn => Self {
                steps: true,
                ..Self::new(
                    Visual::Logo,
                    "Connexion",
                    "Avec un compte Google, sans mot de passe à créer.",
                )
                .with_google()
            },
            Step::Waiting => Self {
                secondary: Some(("Rouvrir la page", Act::ReopenPage)),
                ghost: Some(("Annuler", Act::CancelSignIn)),
                ..Self::new(
                    Visual::Spinner,
                    "Connexion dans le navigateur",
                    "Choisir un compte Google dans la page qui vient de s'ouvrir. L'app prendra la suite toute seule.",
                )
            },
            Step::Succeeded => Self::new(
                Visual::Success,
                "Connexion réussie",
                "Ouverture des projets…",
            ),
            Step::Failed(failure) => Self::of_failure(failure),
        })
    }

    fn of_failure(failure: SessionFailure) -> Self {
        match failure {
            // Sans échec, l'étape n'est pas `Failed` : la connexion tient lieu de repli.
            SessionFailure::None => Self::of(Step::SignIn).expect("la connexion a une vue"),
            SessionFailure::Expired => Self {
                alert: true,
                ..Self::new(
                    Visual::Logo,
                    "Session expirée",
                    "La session a expiré ou a été révoquée. Il faut se reconnecter.",
                )
                .with_google()
            },
            SessionFailure::Forbidden => Self::trouble(
                X,
                "Ce compte n'a pas accès",
                "Overkill est réservé à son propriétaire. Réessayer avec un autre compte Google.",
            )
            .with_google(),
            SessionFailure::Interrupted => Self::trouble(
                INFO,
                "Connexion interrompue",
                "Google n'a pas confirmé la connexion, ou le délai de 5 minutes est dépassé.",
            )
            .with_google(),
            SessionFailure::Unreachable => Self::trouble(
                INFO,
                "Le serveur ne répond pas",
                "L'API d'Overkill est injoignable. Vérifier qu'elle est lancée et que le PC est connecté au réseau.",
            )
            .with_retry(),
            SessionFailure::Keyring => Self::trouble(
                INFO,
                "Trousseau indisponible",
                "Overkill y garde la connexion. Vérifier que le trousseau d'Ubuntu est déverrouillé, puis réessayer.",
            )
            .with_retry(),
            SessionFailure::NoBrowser => Self::trouble(
                INFO,
                "Le navigateur ne s'est pas ouvert",
                "La connexion se fait dans le navigateur. Vérifier qu'un navigateur par défaut est choisi dans Ubuntu.",
            )
            .with_google(),
            SessionFailure::Rejected => Self::trouble(
                INFO,
                "Connexion refusée par le serveur",
                "L'API d'Overkill n'a pas accepté la connexion. Réessayer dans un instant.",
            )
            .with_google(),
            SessionFailure::Unconfigured => Self {
                ghost: Some(("Retour", Act::DismissFailure)),
                ..Self::trouble(
                    INFO,
                    "Connexion indisponible",
                    "Cette version d'Overkill a été compilée sans client Google. Il faut le renseigner, puis recompiler l'app.",
                )
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn situation(state: SessionState) -> Situation {
        Situation {
            state,
            signing_in: false,
            failure: SessionFailure::None,
            page: Page::SignIn,
            celebrating: false,
        }
    }

    #[test]
    fn the_startup_check_shows_the_starting_step() {
        assert_eq!(Step::of(&situation(SessionState::Unknown)), Step::Starting);
    }

    #[test]
    fn a_failed_startup_check_shows_its_failure() {
        let failed = Situation {
            failure: SessionFailure::Unreachable,
            ..situation(SessionState::Unknown)
        };
        assert_eq!(Step::of(&failed), Step::Failed(SessionFailure::Unreachable));
    }

    #[test]
    fn signed_out_shows_the_chosen_page() {
        let welcome = Situation {
            page: Page::Welcome,
            ..situation(SessionState::SignedOut)
        };
        assert_eq!(Step::of(&welcome), Step::Welcome);
        assert_eq!(Step::of(&situation(SessionState::SignedOut)), Step::SignIn);
    }

    #[test]
    fn waiting_for_the_browser_hides_an_older_failure_and_the_welcome() {
        let waiting = Situation {
            signing_in: true,
            failure: SessionFailure::Forbidden,
            page: Page::Welcome,
            ..situation(SessionState::SignedOut)
        };
        assert_eq!(Step::of(&waiting), Step::Waiting);
    }

    #[test]
    fn an_expired_session_skips_the_welcome() {
        let expired = Situation {
            failure: SessionFailure::Expired,
            page: Page::Welcome,
            ..situation(SessionState::SignedOut)
        };
        assert_eq!(Step::of(&expired), Step::Failed(SessionFailure::Expired));
    }

    #[test]
    fn signed_in_opens_the_app_after_the_success_step() {
        let celebrating = Situation {
            celebrating: true,
            ..situation(SessionState::SignedIn)
        };
        assert_eq!(Step::of(&celebrating), Step::Succeeded);
        assert_eq!(Step::of(&situation(SessionState::SignedIn)), Step::Done);
    }

    #[test]
    fn only_a_sign_in_the_user_saw_is_celebrated() {
        assert!(!Step::Starting.is_interactive());
        assert!(Step::Waiting.is_interactive());
        assert!(Step::Failed(SessionFailure::Unreachable).is_interactive());
    }

    #[test]
    fn every_failure_offers_a_way_out() {
        for failure in [
            SessionFailure::Expired,
            SessionFailure::Forbidden,
            SessionFailure::Interrupted,
            SessionFailure::Unreachable,
            SessionFailure::Keyring,
            SessionFailure::Unconfigured,
            SessionFailure::NoBrowser,
            SessionFailure::Rejected,
        ] {
            let view = View::of(Step::Failed(failure)).unwrap();
            assert!(view.alert, "{failure:?}");
            assert!(
                view.google || view.primary.is_some() || view.ghost.is_some(),
                "{failure:?}"
            );
        }
    }

    #[test]
    fn step_dots_only_show_on_the_two_pages() {
        for step in [
            Step::Starting,
            Step::Waiting,
            Step::Succeeded,
            Step::Failed(SessionFailure::Forbidden),
        ] {
            assert!(!View::of(step).unwrap().steps, "{step:?}");
        }
        assert!(View::of(Step::Welcome).unwrap().steps);
        assert!(View::of(Step::SignIn).unwrap().steps);
    }

    #[test]
    fn page_names_round_trip() {
        for page in [Page::Welcome, Page::SignIn] {
            assert_eq!(Page::parse(page.name()), Some(page));
        }
        assert_eq!(Page::parse("ailleurs"), None);
    }
}
