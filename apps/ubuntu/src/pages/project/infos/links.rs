//! Les liens du projet : un bouton carré par lien, et le panneau qui en
//! change les deux adresses.

use gtk::glib;
use gtk::prelude::*;

use super::imp::{FAILURE, INCOMPLETE_ADDRESS, InfosTab, clear, tell};
use crate::models::{Change, ProjectInfo};
use crate::services::projects::web_address;

impl InfosTab {
    pub(super) fn setup_links(&self) {
        self.links_panel.connect_show(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                let (github, site) = {
                    let info = imp.info.borrow();
                    (info.github_url.clone(), info.site_url.clone())
                };
                imp.github_entry
                    .set_text(github.as_deref().unwrap_or_default());
                imp.site_entry.set_text(site.as_deref().unwrap_or_default());
                tell(&imp.github_error, None);
                tell(&imp.site_error, None);
                // Le premier lien manquant attend la saisie.
                if github.is_some() && site.is_none() {
                    imp.site_entry.grab_focus();
                } else {
                    imp.github_entry.grab_focus();
                }
            }
        ));
        for (entry, error) in [
            (&*self.github_entry, &*self.github_error),
            (&*self.site_entry, &*self.site_error),
        ] {
            entry.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.save_links()
            ));
            entry.connect_changed(glib::clone!(
                #[weak]
                error,
                move |_| tell(&error, None)
            ));
        }
    }

    /// Enregistre les deux adresses. Une adresse refusée garde le panneau
    /// ouvert, l'erreur sous son champ.
    pub(super) fn save_links(&self) {
        let Some((projects, id)) = self.target() else {
            return;
        };
        let github = web_address(&self.github_entry.text());
        let site = web_address(&self.site_entry.text());
        if github.is_err() {
            tell(&self.github_error, Some(INCOMPLETE_ADDRESS));
        }
        if site.is_err() {
            tell(&self.site_error, Some(INCOMPLETE_ADDRESS));
        }
        let (Ok(github), Ok(site)) = (github, site) else {
            return;
        };
        let change = Change::Links { github, site };
        let mut info = self.info.borrow().clone();
        change.show(&mut info);
        if info == *self.info.borrow() {
            self.links_panel.popdown();
            return;
        }
        self.links_panel.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let saved = projects.change(&id, change).await;
                imp.links_panel.set_sensitive(true);
                if !imp.shows(&id) {
                    return;
                }
                if saved {
                    imp.links_panel.popdown();
                    imp.fill(&info);
                    imp.settled();
                } else {
                    tell(&imp.site_error, Some(FAILURE));
                }
            }
        ));
    }

    /// Un bouton par lien renseigné, puis un « + » en pointillés s'il en
    /// manque un : il ouvre le panneau des liens.
    pub(super) fn fill_links(&self, info: &ProjectInfo) {
        clear(&self.links);
        if let Some(address) = &info.github_url {
            self.links.append(&link(
                "ph-github-logo-symbolic",
                "Ouvrir le dépôt GitHub",
                address,
            ));
        }
        if let Some(address) = &info.site_url {
            self.links
                .append(&link("ph-globe-symbolic", "Ouvrir le site", address));
        }
        if info.github_url.is_some() && info.site_url.is_some() {
            return;
        }
        let add = tile("ph-plus-symbolic", "Ajouter un lien");
        add.add_css_class("missing");
        // Sans fiche lue, il n'y a encore rien à compléter.
        add.set_sensitive(!info.texts.is_empty());
        add.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.links_button.popup()
        ));
        self.links.append(&add);
    }
}

/// Un bouton carré, son icône seule. Son nom est dans l'infobulle et pour
/// les lecteurs d'écran.
fn tile(icon: &str, name: &str) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(name)
        .build();
    button.add_css_class("link-tile");
    button.update_property(&[gtk::accessible::Property::Label(name)]);
    button
}

/// Un lien du projet, qui s'ouvre dans le navigateur.
fn link(icon: &str, name: &str, address: &str) -> gtk::Button {
    let button = tile(icon, name);
    let address = address.to_owned();
    button.connect_clicked(move |button| {
        let window = button.root().and_downcast::<gtk::Window>();
        gtk::UriLauncher::new(&address).launch(
            window.as_ref(),
            gtk::gio::Cancellable::NONE,
            |_| {},
        );
    });
    button
}
