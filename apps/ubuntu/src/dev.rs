//! Outils de développement, absents des builds release.
//!
//! - `OVERKILL_THEME=clair|nuit|systeme` : thème de cette session, sans toucher à la préférence.
//! - `OVERKILL_NO_BLUR=1` : retire tous les flous, pour comparer le coût du rendu.
//! - `OVERKILL_SCREENSHOT=/chemin/capture.png` : rend la fenêtre dans un PNG,
//!   affiche le temps moyen d'un rendu, puis quitte.

use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::application::Application;

const RENDERS: u32 = 30;

pub fn install(app: &Application, window: &gtk::Window) {
    if let Ok(theme) = std::env::var("OVERKILL_THEME") {
        app.apply_color_scheme(&theme);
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
    let (app, window) = (app.clone(), window.clone());
    glib::timeout_add_local_once(Duration::from_millis(1200), move || {
        capture(&window, std::path::Path::new(&path));
        app.quit();
    });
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
