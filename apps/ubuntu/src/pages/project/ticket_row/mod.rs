//! La ligne d'un ticket ouvert : une case pour le terminer, son titre, sa
//! feature, et ses sous-tickets dépliables, qui s'ouvrent comme des tickets.
//! Ses boutons déclenchent les actions `tickets.*` de l'onglet qui la contient.

mod imp;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::models::{Ticket, TicketData};

glib::wrapper! {
    pub struct TicketRow(ObjectSubclass<imp::TicketRow>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl TicketRow {
    pub fn new(ticket: &Ticket, unfolded: bool) -> Self {
        let row: Self = glib::Object::new();
        row.imp().show(ticket.data(), unfolded);
        row
    }

    pub fn ticket_id(&self) -> String {
        self.imp().id.borrow().clone()
    }

    /// Déplie ou replie les sous-tickets.
    pub fn set_unfolded(&self, unfolded: bool) {
        self.imp().set_unfolded(unfolded);
    }

    pub fn set_selected(&self, selected: bool) {
        if selected {
            self.add_css_class("selected");
        } else {
            self.remove_css_class("selected");
        }
    }

    /// Les lignes de ses sous-tickets, avec l'identifiant de chacun.
    pub fn sub_lines(&self) -> Vec<(String, gtk::Widget)> {
        let mut lines = Vec::new();
        let mut child = self.imp().subs.first_child();
        while let Some(line) = child {
            child = line.next_sibling();
            lines.push((line.widget_name().to_string(), line));
        }
        lines
    }

    /// Marque le sous-ticket ouvert dans le détail, ou aucun.
    pub fn set_selected_sub(&self, id: Option<&str>) {
        for (sub, line) in self.sub_lines() {
            if Some(sub.as_str()) == id {
                line.add_css_class("selected");
            } else {
                line.remove_css_class("selected");
            }
        }
    }
}

/// La ligne d'un sous-ticket : une case qui le coche ou le décoche, et son
/// titre qui l'ouvre comme un ticket. Son nom de widget est son identifiant.
pub fn sub_ticket(sub: &TicketData) -> gtk::Box {
    let done = sub.is_done();
    let target = sub.id.to_variant();
    let check = gtk::Button::builder()
        .icon_name(if done {
            "ph-check-circle-symbolic"
        } else {
            "ph-circle-symbolic"
        })
        .tooltip_text(if done { "Décocher" } else { "Cocher" })
        .valign(gtk::Align::Start)
        .accessible_role(gtk::AccessibleRole::Checkbox)
        .action_name("tickets.toggle-sub")
        .action_target(&target)
        .build();
    check.add_css_class("check");
    check.update_property(&[gtk::accessible::Property::Label(&sub.name)]);
    check.update_state(&[gtk::accessible::State::Checked(if done {
        gtk::AccessibleTristate::True
    } else {
        gtk::AccessibleTristate::False
    })]);

    let name = gtk::Label::builder()
        .label(&sub.name)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(gtk::pango::WrapMode::WordChar)
        .hexpand(true)
        .build();
    let content = gtk::Box::default();
    content.append(&name);
    if !sub.subs.is_empty() {
        let progress = gtk::Label::new(Some(&format!("{}/{}", sub.subs_done(), sub.subs.len())));
        progress.set_valign(gtk::Align::Start);
        progress.add_css_class("t-label");
        progress.add_css_class("progress");
        content.append(&progress);
    }
    let open = gtk::Button::builder()
        .child(&content)
        .hexpand(true)
        .tooltip_text("Ouvrir le sous-ticket")
        .action_name("tickets.select")
        .action_target(&target)
        .build();
    open.add_css_class("open");

    let line = gtk::Box::builder().name(&sub.id).build();
    line.add_css_class("sub-ticket");
    if done {
        line.add_css_class("done");
    }
    line.append(&check);
    line.append(&open);
    line
}
