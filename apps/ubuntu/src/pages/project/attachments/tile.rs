//! La vignette d'un fichier joint : l'image ou l'icône de son type, son nom
//! et son poids. Un fichier en cours d'envoi y montre sa progression, un
//! fichier refusé sa raison.

use gtk::prelude::*;
use gtk::{gdk, glib, pango};

use crate::models::{Attachment, attachment_icon, weight};
use crate::services::attachments::{Pending, Sending};

#[derive(Clone)]
pub struct Tile {
    pub root: gtk::Overlay,
    /// Ouvre le fichier.
    pub open: gtk::Button,
    /// Retire le fichier, ou écarte un fichier refusé.
    pub remove: gtk::Button,
    icon: gtk::Image,
    picture: gtk::Picture,
    bar: gtk::ProgressBar,
    name: gtk::Label,
    note: gtk::Label,
}

impl Tile {
    pub fn new() -> Self {
        let icon = gtk::Image::new();
        let picture = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Cover)
            .visible(false)
            .build();
        let bar = gtk::ProgressBar::builder()
            .valign(gtk::Align::End)
            .visible(false)
            .build();
        let thumb = gtk::Overlay::builder()
            .child(&icon)
            .overflow(gtk::Overflow::Hidden)
            .build();
        thumb.add_css_class("attachment-thumb");
        thumb.add_overlay(&picture);
        thumb.add_overlay(&bar);

        let name = gtk::Label::builder()
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::Middle)
            .build();
        name.add_css_class("attachment-name");
        let note = gtk::Label::builder()
            .xalign(0.0)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        note.add_css_class("attachment-note");

        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&thumb);
        content.append(&name);
        content.append(&note);
        let open = gtk::Button::builder().child(&content).build();
        open.add_css_class("attachment-open");

        let remove = gtk::Button::builder()
            .icon_name("ph-x-symbolic")
            .halign(gtk::Align::End)
            .valign(gtk::Align::Start)
            .build();
        remove.add_css_class("attachment-remove");

        let root = gtk::Overlay::builder().child(&open).build();
        root.add_css_class("attachment");
        root.add_overlay(&remove);
        Self {
            root,
            open,
            remove,
            icon,
            picture,
            bar,
            name,
            note,
        }
    }

    fn name(&self, name: &str, mime: &str) {
        self.name.set_label(name);
        // Le nom entier, quand la vignette le coupe.
        self.open.set_tooltip_text(Some(name));
        self.icon.set_icon_name(Some(attachment_icon(mime)));
    }

    /// Un fichier joint au ticket.
    pub fn show_file(&self, file: &Attachment) {
        self.name(&file.name, &file.mime);
        self.note.set_label(&file.weight());
        self.bar.set_visible(false);
        self.open.set_sensitive(true);
        self.open
            .update_property(&[gtk::accessible::Property::Label(&format!(
                "Ouvrir {}, {}",
                file.name,
                file.weight()
            ))]);
        self.remove.set_visible(true);
        self.remove.set_tooltip_text(Some("Retirer le fichier"));
        self.remove
            .update_property(&[gtk::accessible::Property::Label(&format!(
                "Retirer {}",
                file.name
            ))]);
        self.root.remove_css_class("sending");
        self.root.remove_css_class("refused");
    }

    /// Un fichier qui part, ou qui a été refusé.
    pub fn show_pending(&self, pending: &Pending) {
        self.name(&pending.name, &pending.mime);
        // Il ne s'ouvre pas tant qu'il n'est pas joint.
        self.open.set_sensitive(false);
        match &pending.state {
            Sending::Going(part) => {
                self.note
                    .set_label(&format!("Envoi, {} %", (part * 100.0).round()));
                self.bar.set_fraction(*part);
                self.bar.set_visible(true);
                self.remove.set_visible(false);
                self.root.add_css_class("sending");
                self.root.remove_css_class("refused");
            }
            Sending::Refused(reason) => {
                self.note.set_label(reason);
                self.note
                    .set_tooltip_text(Some(&format!("{reason} ({})", weight(pending.size))));
                self.bar.set_visible(false);
                self.remove.set_visible(true);
                self.remove.set_tooltip_text(Some("Écarter"));
                self.remove
                    .update_property(&[gtk::accessible::Property::Label(&format!(
                        "Écarter {}",
                        pending.name
                    ))]);
                self.root.remove_css_class("sending");
                self.root.add_css_class("refused");
            }
        }
    }

    /// Là où se pose l'image du fichier, une fois décodée : [`set_picture`]
    /// ne fait rien si la vignette a disparu entre-temps.
    pub fn picture_slot(&self) -> glib::WeakRef<gtk::Picture> {
        self.picture.downgrade()
    }
}

/// Pose l'image d'un fichier sur sa vignette, si elle existe encore.
pub fn set_picture(slot: &glib::WeakRef<gtk::Picture>, texture: &gdk::Texture) {
    if let Some(picture) = slot.upgrade() {
        picture.set_paintable(Some(texture));
        picture.set_visible(true);
    }
}

/// Ce qu'un test lit d'une vignette.
#[cfg(test)]
impl Tile {
    pub fn title(&self) -> String {
        self.name.label().to_string()
    }

    pub fn detail(&self) -> String {
        self.note.label().to_string()
    }

    pub fn shows_picture(&self) -> bool {
        self.picture.is_visible()
    }

    pub fn is_refused(&self) -> bool {
        self.root.has_css_class("refused")
    }

    pub fn is_sending(&self) -> bool {
        self.root.has_css_class("sending")
    }
}
