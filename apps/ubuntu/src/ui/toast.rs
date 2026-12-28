//! Une confirmation flottante, qui s'efface seule et peut proposer
//! « Annuler ». Elle se pose en bas d'un `GtkOverlay`.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;

/// Le temps laissé pour lire une confirmation, ou l'annuler.
pub const SECONDS: u64 = 6;

#[derive(Clone)]
pub struct Toast {
    root: gtk::Box,
    icon: gtk::Image,
    label: gtk::Label,
    undo: gtk::Button,
    timer: Rc<RefCell<Option<glib::SourceId>>>,
}

impl Default for Toast {
    fn default() -> Self {
        Self::new()
    }
}

impl Toast {
    pub fn new() -> Self {
        let root = gtk::Box::builder()
            .visible(false)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::End)
            .build();
        root.add_css_class("toast");
        let icon = gtk::Image::new();
        let label = gtk::Label::new(None);
        let undo = gtk::Button::with_label("Annuler");
        undo.add_css_class("btn");
        undo.add_css_class("btn-ghost");
        root.append(&icon);
        root.append(&label);
        root.append(&undo);
        Self {
            root,
            icon,
            label,
            undo,
            timer: Rc::default(),
        }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    /// Ce que fait « Annuler ». La confirmation s'efface aussitôt.
    pub fn connect_undo(&self, run: impl Fn() + 'static) {
        let toast = self.clone();
        self.undo.connect_clicked(move |_| {
            toast.hide();
            run();
        });
    }

    /// Affiche `text` quelques secondes. `undo` y ajoute « Annuler ».
    pub fn show(&self, text: &str, undo: bool, success: bool) {
        self.label.set_label(text);
        self.undo.set_visible(undo);
        if success {
            self.icon.set_icon_name(Some("ph-check-circle-symbolic"));
            self.root.remove_css_class("failure");
        } else {
            self.icon.set_icon_name(Some("ph-info-symbolic"));
            self.root.add_css_class("failure");
        }
        self.root.set_visible(true);
        self.root
            .announce(text, gtk::AccessibleAnnouncementPriority::Medium);

        let toast = self.clone();
        let timer = glib::timeout_add_local_once(Duration::from_secs(SECONDS), move || {
            toast.timer.replace(None);
            toast.root.set_visible(false);
        });
        if let Some(previous) = self.timer.replace(Some(timer)) {
            previous.remove();
        }
    }

    pub fn hide(&self) {
        if let Some(timer) = self.timer.take() {
            timer.remove();
        }
        self.root.set_visible(false);
    }
}

/// Ce qu'un test lit d'une confirmation.
#[cfg(test)]
impl Toast {
    pub fn is_shown(&self) -> bool {
        self.root.is_visible()
    }

    pub fn text(&self) -> glib::GString {
        self.label.label()
    }

    /// « Annuler » est proposé.
    pub fn offers_undo(&self) -> bool {
        self.root.is_visible() && self.undo.is_visible()
    }

    /// Fait comme un clic sur « Annuler ».
    pub fn undo(&self) {
        self.undo.emit_clicked();
    }
}
