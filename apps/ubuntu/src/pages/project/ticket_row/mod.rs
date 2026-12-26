//! La ligne d'un ticket ouvert : une case pour le terminer, son titre, sa
//! feature, et ses sous-tickets dépliables. Ses boutons déclenchent les
//! actions `tickets.*` de l'onglet qui la contient.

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
}

/// La case d'un sous-ticket, cochée s'il est terminé. Un clic la bascule.
pub fn sub_ticket(sub: &TicketData) -> gtk::Button {
    let icon = if sub.is_done() {
        "ph-check-circle-symbolic"
    } else {
        "ph-circle-symbolic"
    };
    let name = gtk::Label::builder()
        .label(&sub.name)
        .xalign(0.0)
        .wrap(true)
        .hexpand(true)
        .build();
    let content = gtk::Box::default();
    content.append(&gtk::Image::from_icon_name(icon));
    content.append(&name);

    let button = gtk::Button::builder()
        .child(&content)
        .action_name("tickets.toggle-sub")
        .action_target(&sub.id.to_variant())
        .build();
    button.add_css_class("sub-ticket");
    if sub.is_done() {
        button.add_css_class("done");
    }
    button.update_property(&[gtk::accessible::Property::Label(&sub.name)]);
    button.set_accessible_role(gtk::AccessibleRole::Checkbox);
    button
}
