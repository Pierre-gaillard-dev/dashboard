use std::cell::RefCell;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use super::sub_ticket;
use crate::models::{Priority, TicketData};
use crate::ui;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/ticket_row.ui")]
pub struct TicketRow {
    #[template_child]
    check: TemplateChild<gtk::Button>,
    #[template_child]
    open: TemplateChild<gtk::Button>,
    #[template_child]
    title: TemplateChild<gtk::Label>,
    #[template_child]
    feature: TemplateChild<gtk::Box>,
    #[template_child]
    feature_name: TemplateChild<gtk::Label>,
    #[template_child]
    urgent: TemplateChild<gtk::Image>,
    #[template_child]
    subs_toggle: TemplateChild<gtk::Button>,
    #[template_child]
    progress: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) subs: TemplateChild<gtk::Box>,

    pub(super) id: RefCell<String>,
}

#[glib::object_subclass]
impl ObjectSubclass for TicketRow {
    const NAME: &'static str = "OverkillTicketRow";
    type Type = super::TicketRow;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("ticket-row");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TicketRow {}
impl WidgetImpl for TicketRow {}
impl BoxImpl for TicketRow {}

impl TicketRow {
    pub(super) fn show(&self, ticket: &TicketData, unfolded: bool) {
        let obj = self.obj();
        self.id.replace(ticket.id.clone());
        let target = ticket.id.to_variant();
        for button in [&*self.check, &*self.open, &*self.subs_toggle] {
            button.set_action_target_value(Some(&target));
        }

        self.title.set_label(&ticket.name);
        self.check
            .update_property(&[gtk::accessible::Property::Label(&format!(
                "Terminer {}",
                ticket.name
            ))]);
        self.urgent.set_visible(ticket.priority == Priority::Urgent);

        if let Some(feature) = &ticket.feature {
            self.feature.prepend(&ui::dot(&feature.color, 7));
            self.feature_name.set_label(&feature.name);
            self.feature.set_visible(true);
            obj.add_css_class("with-feature");
        }

        if !ticket.subs.is_empty() {
            let progress = format!("{}/{}", ticket.subs_done(), ticket.subs.len());
            self.subs_toggle
                .update_property(&[gtk::accessible::Property::Label(&format!(
                    "Sous-tickets de {}, {progress} terminés",
                    ticket.name
                ))]);
            self.progress.set_label(&progress);
            self.subs_toggle.set_visible(true);
            for sub in &ticket.subs {
                self.subs.append(&sub_ticket(sub));
            }
            self.set_unfolded(unfolded);
        }
    }

    pub(super) fn set_unfolded(&self, unfolded: bool) {
        self.subs.set_visible(unfolded);
        if unfolded {
            self.obj().add_css_class("unfolded");
        } else {
            self.obj().remove_css_class("unfolded");
        }
        self.subs_toggle
            .update_state(&[gtk::accessible::State::Expanded(Some(unfolded))]);
    }
}
