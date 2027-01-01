//! Outils de développement, absents des builds release.
//!
//! - `OVERKILL_THEME=clair|nuit|systeme` : thème de cette session, sans toucher à la préférence.
//! - `OVERKILL_ACTIVATE=win.navigate::projects,win.sidebar-collapsed` : actions
//!   à déclencher au démarrage. Avec `@900`, une action attend 900 ms : de quoi
//!   capturer une animation en cours (la capture part à 1200 ms). L'action
//!   d'un écran s'écrit avec son préfixe : `tickets.finish::<id>`.
//!   `win.search::diag` ouvre la recherche Ctrl K sur ce texte, et
//!   `palette.move::2` y descend de deux résultats.
//!   `tickets.attach-path::/chemin/fichier` joint ce fichier au ticket
//!   montré, `tickets.open-file::0` ouvre sa première pièce jointe et
//!   `tickets.show-file-drop` montre le cadre du dépôt d'un fichier.
//!   `menu::Changer de projet` ouvre le menu du bouton qui porte cette
//!   infobulle, ou ce libellé s'il n'en a pas ; la capture l'écrit à part,
//!   dans `capture-menu.png`.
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
//! - `OVERKILL_FOCUS_VISIBLE=1` : montre l'anneau de focus sur la capture, comme
//!   après la touche Tab.
//! - `OVERKILL_SIZE=960x600` : taille de la fenêtre pour cette session.
//! - `OVERKILL_SCREENSHOT_AT=3000` : le moment de la capture, en millisecondes
//!   (1200 par défaut). À repousser quand l'écran attend une réponse de l'API.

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

    if let Some((width, height)) = std::env::var("OVERKILL_SIZE").ok().and_then(|size| {
        let (width, height) = size.split_once('x')?;
        Some((width.parse().ok()?, height.parse().ok()?))
    }) {
        window.set_default_size(width, height);
    }

    let Some(path) = std::env::var_os("OVERKILL_SCREENSHOT") else {
        return;
    };
    let window = window.clone();
    let delay = std::env::var("OVERKILL_SCREENSHOT_AT")
        .ok()
        .and_then(|delay| delay.parse().ok())
        .unwrap_or(1200);
    if std::env::var_os("OVERKILL_FOCUS_VISIBLE").is_some() {
        let window = window.clone();
        // Peu avant la capture : le style a le temps de suivre.
        let moment = Duration::from_millis(u64::saturating_sub(delay, 300));
        glib::timeout_add_local_once(moment, move || {
            if GtkWindowExt::focus(&window).is_none() {
                window.child_focus(gtk::DirectionType::TabForward);
            }
            window.set_focus_visible(true);
        });
    }
    glib::timeout_add_local_once(Duration::from_millis(delay), move || {
        capture(&window, std::path::Path::new(&path));
        // Même chemin qu'une vraie fermeture : la fenêtre enregistre sa taille.
        window.close();
    });
}

/// Déclenche une action écrite sous sa forme détaillée (`win.navigate::projects`).
fn activate(app: &Application, window: &gtk::Window, detailed: &str) {
    if let Some(tooltip) = detailed.strip_prefix("menu::") {
        match find_menu(window.upcast_ref(), tooltip) {
            Some(button) => {
                // Sans clic réel, un menu qui se ferme tout seul ne resterait
                // pas ouvert.
                if let Some(popover) = button.popover() {
                    popover.set_autohide(false);
                }
                button.popup();
            }
            None => eprintln!("aucun menu affiché ne porte l'infobulle « {tooltip} »"),
        }
        return;
    }
    let Some((scope, rest)) = detailed.split_once('.') else {
        eprintln!("action sans préfixe app. ou win. : {detailed}");
        return;
    };
    match gio::Action::parse_detailed_name(rest) {
        Ok((name, target)) if scope == "win" => {
            WidgetExt::activate_action(window, &format!("win.{name}"), target.as_ref()).ok();
        }
        Ok((name, target)) if scope == "app" => app.activate_action(&name, target.as_ref()),
        // L'action d'un écran (`tickets.finish::<id>`) : elle n'est connue que
        // de ses widgets.
        Ok((name, target)) => {
            let name = format!("{scope}.{name}");
            if !activate_in_tree(window.upcast_ref(), &name, target.as_ref()) {
                eprintln!("aucun widget affiché ne connaît l'action {name}");
            }
        }
        Err(error) => eprintln!("action illisible « {detailed} » : {error}"),
    }
}

/// Déclenche l'action sur le premier widget de l'arbre qui la connaît.
fn activate_in_tree(root: &gtk::Widget, name: &str, target: Option<&glib::Variant>) -> bool {
    if root.activate_action(name, target).is_ok() {
        return true;
    }
    let mut child = root.first_child();
    while let Some(widget) = child {
        if activate_in_tree(&widget, name, target) {
            return true;
        }
        child = widget.next_sibling();
    }
    false
}

/// Le libellé écrit dans un widget : le sien, ou celui d'un de ses enfants.
fn label_in(root: &gtk::Widget) -> Option<glib::GString> {
    if let Some(label) = root.downcast_ref::<gtk::Label>() {
        return Some(label.label());
    }
    let mut child = root.first_child();
    while let Some(widget) = child {
        if let Some(found) = label_in(&widget) {
            return Some(found);
        }
        child = widget.next_sibling();
    }
    None
}

/// Le bouton de menu qui porte cette infobulle, ou ce libellé.
fn find_menu(root: &gtk::Widget, tooltip: &str) -> Option<gtk::MenuButton> {
    if let Some(button) = root.downcast_ref::<gtk::MenuButton>()
        && button.is_mapped()
        && (button.tooltip_text().as_deref() == Some(tooltip)
            || button.child().and_then(|child| label_in(&child)).as_deref() == Some(tooltip))
    {
        return Some(button.clone());
    }
    let mut child = root.first_child();
    while let Some(widget) = child {
        if let Some(found) = find_menu(&widget, tooltip) {
            return Some(found);
        }
        child = widget.next_sibling();
    }
    None
}

/// Le premier menu ouvert de l'arbre. Il a sa propre surface : la capture de
/// la fenêtre ne le contient pas.
fn open_popover(root: &gtk::Widget) -> Option<gtk::Popover> {
    if let Some(popover) = root.downcast_ref::<gtk::Popover>()
        && popover.is_mapped()
    {
        return Some(popover.clone());
    }
    let mut child = root.first_child();
    while let Some(widget) = child {
        if let Some(found) = open_popover(&widget) {
            return Some(found);
        }
        child = widget.next_sibling();
    }
    None
}

fn capture_popover(popover: &gtk::Popover, path: &std::path::Path) {
    let (width, height) = (popover.width(), popover.height());
    let snapshot = gtk::Snapshot::new();
    gtk::WidgetPaintable::new(Some(popover)).snapshot(&snapshot, width.into(), height.into());
    let (Some(node), Some(renderer)) = (snapshot.to_node(), popover.renderer()) else {
        eprintln!("capture impossible : le menu n'a rien rendu");
        return;
    };
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let path = path.with_file_name(format!("{stem}-menu.png"));
    match renderer.render_texture(&node, None).save_to_png(&path) {
        Ok(()) => eprintln!("capture écrite : {}", path.display()),
        Err(error) => eprintln!("capture impossible : {error}"),
    }
}

fn capture(window: &gtk::Window, path: &std::path::Path) {
    if let Some(popover) = open_popover(window.upcast_ref()) {
        capture_popover(&popover, path);
    }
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
