//! Le panneau d'un ticket ouvert depuis la frise : sa feature, ses dates, sa
//! durée, sa description et ses sous-tickets terminés. Il se lit seulement :
//! le rond coché remet le ticket en cours, et un bouton l'archive.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{CompositeTemplate, TemplateChild, glib};

use super::plan::{self, Sheet};
use crate::dates;
use crate::ui;

mod imp {
    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/dev/overkill/Dashboard/ui/timeline_panel.ui")]
    pub struct TimelinePanel {
        #[template_child]
        pub(super) parent_button: TemplateChild<gtk::Button>,
        #[template_child]
        pub(super) parent_label: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) check: TemplateChild<gtk::Button>,
        #[template_child]
        pub(super) title: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) archive: TemplateChild<gtk::Button>,
        #[template_child]
        pub(super) feature: TemplateChild<gtk::Box>,
        #[template_child]
        pub(super) start: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) end: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) length_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub(super) length: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) rule: TemplateChild<gtk::Separator>,
        #[template_child]
        pub(super) body_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub(super) body: TemplateChild<ui::Markdown>,
        #[template_child]
        pub(super) subs_box: TemplateChild<gtk::Box>,
        #[template_child]
        pub(super) subs_count: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) subs: TemplateChild<gtk::Box>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for TimelinePanel {
        const NAME: &'static str = "OverkillTimelinePanel";
        type Type = super::TimelinePanel;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            ui::Markdown::ensure_type();
            klass.bind_template();
            klass.set_css_name("timeline-panel");
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for TimelinePanel {}
    impl WidgetImpl for TimelinePanel {}
    impl BoxImpl for TimelinePanel {}
}

glib::wrapper! {
    pub struct TimelinePanel(ObjectSubclass<imp::TimelinePanel>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl TimelinePanel {
    pub fn ensure_type() {
        <Self as glib::prelude::StaticType>::static_type();
    }

    /// Montre un ticket. `today` : le jour qui décide si une date dit son année.
    pub fn show(&self, sheet: &Sheet, today: chrono::NaiveDate) {
        let imp = self.imp();
        imp.parent_button.set_visible(sheet.parent.is_some());
        if let Some((id, name)) = &sheet.parent {
            imp.parent_label.set_label(name);
            imp.parent_button
                .set_action_target_value(Some(&id.to_variant()));
        }
        imp.title.set_label(&sheet.name);
        imp.check
            .update_property(&[gtk::accessible::Property::Label(&format!(
                "Remettre en cours {}",
                sheet.name
            ))]);
        // Un sous-ticket ne s'archive pas seul.
        imp.archive.set_visible(sheet.parent.is_none());

        while let Some(child) = imp.feature.first_child() {
            imp.feature.remove(&child);
        }
        match &sheet.feature {
            Some(feature) => {
                imp.feature.append(&ui::dot(&feature.color, 8));
                imp.feature.append(&gtk::Label::new(Some(&feature.name)));
            }
            None => imp.feature.append(&gtk::Label::new(Some("Aucune"))),
        }
        match sheet.start {
            Some(start) => {
                imp.start.set_label(&dates::long(start, today));
                imp.start.remove_css_class("muted");
                imp.length.set_label(&plan::length(start, sheet.end));
            }
            None => {
                imp.start.set_label("Non renseigné");
                imp.start.add_css_class("muted");
            }
        }
        imp.length_box.set_visible(sheet.start.is_some());
        imp.end.set_label(&dates::long(sheet.end, today));

        // Le trait sépare les dates de ce qui les suit, s'il y a une suite.
        imp.rule
            .set_visible(sheet.body.is_some() || !sheet.subs.is_empty());
        imp.body_box.set_visible(sheet.body.is_some());
        imp.body.show(sheet.body.as_deref().unwrap_or_default());

        imp.subs_box.set_visible(!sheet.subs.is_empty());
        imp.subs_count.set_label(&sheet.subs.len().to_string());
        while let Some(child) = imp.subs.first_child() {
            imp.subs.remove(&child);
        }
        for sub in &sheet.subs {
            let content = gtk::Box::default();
            content.append(&gtk::Image::from_icon_name("ph-check-circle-symbolic"));
            let name = gtk::Label::builder()
                .label(&sub.name)
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            content.append(&name);
            let when = gtk::Label::new(Some(&sub.when));
            when.add_css_class("t-caption");
            when.add_css_class("muted");
            content.append(&when);
            let row = gtk::Button::builder()
                .child(&content)
                .action_name("timeline.open")
                .action_target(&sub.id.to_variant())
                .build();
            row.add_css_class("sub");
            row.update_property(&[gtk::accessible::Property::Label(&format!(
                "{}, {}",
                sub.name, sub.when
            ))]);
            imp.subs.append(&row);
        }
    }

    /// Vrai si le ticket montré peut être archivé.
    #[cfg(test)]
    pub fn offers_archive(&self) -> bool {
        self.imp().archive.get_visible()
    }

    /// Le clavier arrive sur le rond du ticket.
    pub fn focus(&self) {
        self.imp().check.grab_focus();
    }
}
