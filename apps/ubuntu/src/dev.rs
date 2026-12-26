//! Outils de développement, absents des builds release.
//!
//! - `OVERKILL_THEME=clair|nuit|systeme` : thème de cette session, sans toucher à la préférence.
//! - `OVERKILL_ACTIVATE=win.navigate::settings,win.sidebar-collapsed` : actions
//!   à déclencher au démarrage. Avec `@900`, une action attend 900 ms : de quoi
//!   capturer une animation en cours (la capture part à 1200 ms).
//! - `OVERKILL_ONBOARDING=connexion` : fige la bienvenue et la connexion sur une
//!   étape (`demarrage`, `bienvenue`, `connexion`, `attente`, `reussi`, `expiree`,
//!   `refus`, `interrompue`, `serveur`, `trousseau`, `sans-client`,
//!   `sans-navigateur`, `rejet`), ou les passe avec `app`. La session n'est
//!   alors plus suivie et les boutons de l'écran n'agissent pas.
//! - `OVERKILL_REFRESH_TOKEN=<jeton>` : la session part de ce jeton de
//!   renouvellement et vit en mémoire, sans lire ni écrire le trousseau.
//! - `OVERKILL_TRACE_SESSION=1` : écrit chaque changement de la session sur la sortie d'erreur.
//! - `OVERKILL_NO_BLUR=1` : retire tous les flous, pour comparer le coût du rendu.
//! - `OVERKILL_SCREENSHOT=/chemin/capture.png` : rend la fenêtre dans un PNG,
//!   affiche le temps moyen d'un rendu, puis quitte. L'app tourne alors à côté
//!   d'une instance déjà ouverte au lieu de la réveiller, et sa session vit en
//!   mémoire : elle ne touche pas au trousseau.

use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::application::Application;

const RENDERS: u32 = 30;

pub fn wants_own_instance() -> bool {
    std::env::var_os("OVERKILL_SCREENSHOT").is_some()
}

pub fn install(app: &Application, window: &gtk::Window) {
    if let Ok(theme) = std::env::var("OVERKILL_THEME") {
        app.apply_color_scheme(&theme);
    }

    if let Ok(actions) = std::env::var("OVERKILL_ACTIVATE") {
        for entry in actions.split(',') {
            let entry = entry.trim();
            let delayed = entry
                .rsplit_once('@')
                .and_then(|(detailed, delay)| Some((detailed, delay.parse::<u64>().ok()?)));
            match delayed {
                Some((detailed, delay)) => {
                    let (app, window, detailed) =
                        (app.clone(), window.clone(), detailed.to_owned());
                    glib::timeout_add_local_once(Duration::from_millis(delay), move || {
                        activate(&app, &window, &detailed);
                    });
                }
                None => activate(app, window, entry),
            }
        }
    }

    if let Ok(step) = std::env::var("OVERKILL_ONBOARDING") {
        let known = window
            .downcast_ref::<crate::window::Window>()
            .is_some_and(|window| window.preview_onboarding(&step));
        if !known {
            eprintln!("étape inconnue pour OVERKILL_ONBOARDING : {step}");
        }
    }

    if std::env::var_os("OVERKILL_TRACE_SESSION").is_some() {
        let trace = |session: &crate::services::session::Session| {
            eprintln!(
                "session : {:?}, connexion en cours : {}, email : {}, échec : {:?}",
                session.state(),
                session.signing_in(),
                // L'email n'a pas à traîner dans un journal.
                if session.email().is_some() {
                    "connu"
                } else {
                    "inconnu"
                },
                session.failure(),
            );
        };
        trace(app.session());
        app.session()
            .connect_notify_local(None, move |session, _| trace(session));
    }

    if std::env::var_os("OVERKILL_NO_BLUR").is_some() {
        let provider = gtk::CssProvider::new();
        provider.load_from_string("* { backdrop-filter: none; }");
        gtk::style_context_add_provider_for_display(
            &gdk::Display::default().expect("un écran est disponible"),
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_USER,
        );
    }

    let Some(path) = std::env::var_os("OVERKILL_SCREENSHOT") else {
        return;
    };
    let window = window.clone();
    glib::timeout_add_local_once(Duration::from_millis(1200), move || {
        capture(&window, std::path::Path::new(&path));
        // Même chemin qu'une vraie fermeture : la fenêtre enregistre sa taille.
        window.close();
    });
}

/// Déclenche une action écrite sous sa forme détaillée (`win.navigate::projects`).
fn activate(app: &Application, window: &gtk::Window, detailed: &str) {
    let Some((scope, rest)) = detailed.split_once('.') else {
        eprintln!("action sans préfixe app. ou win. : {detailed}");
        return;
    };
    match gio::Action::parse_detailed_name(rest) {
        Ok((name, target)) if scope == "win" => {
            WidgetExt::activate_action(window, &format!("win.{name}"), target.as_ref()).ok();
        }
        Ok((name, target)) => app.activate_action(&name, target.as_ref()),
        Err(error) => eprintln!("action illisible « {detailed} » : {error}"),
    }
}

fn capture(window: &gtk::Window, path: &std::path::Path) {
    let (width, height) = (window.width(), window.height());
    let snapshot = gtk::Snapshot::new();
    gtk::WidgetPaintable::new(Some(window)).snapshot(&snapshot, width.into(), height.into());
    let (Some(node), Some(renderer)) = (snapshot.to_node(), window.renderer()) else {
        eprintln!("capture impossible : la fenêtre n'a rien rendu");
        return;
    };

    // Chaque rendu est relu depuis le GPU, pour mesurer un rendu terminé.
    let start = Instant::now();
    let mut pixels = vec![0u8; (width * height * 4) as usize];
    for _ in 0..RENDERS {
        renderer
            .render_texture(&node, None)
            .download(&mut pixels, (width * 4) as usize);
    }
    let average = start.elapsed().as_secs_f64() * 1000.0 / f64::from(RENDERS);
    eprintln!("{width}×{height}, rendu + relecture : {average:.2} ms en moyenne");

    match renderer.render_texture(&node, None).save_to_png(path) {
        Ok(()) => eprintln!("capture écrite : {}", path.display()),
        Err(error) => eprintln!("capture impossible : {error}"),
    }
}
