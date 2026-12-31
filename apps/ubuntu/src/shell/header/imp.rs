use std::cell::{Cell, RefCell};

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::models::Project;

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::Header)]
#[template(resource = "/dev/overkill/Dashboard/ui/header.ui")]
pub struct Header {
    /// Titre de la page affichée, hors d'un projet.
    #[property(get, set)]
    page_title: RefCell<String>,
    /// Nom du projet ouvert, dernier maillon du fil d'Ariane.
    #[property(get, set)]
    project_name: RefCell<String>,
    /// Ce que crée le bouton primaire : « Ticket », « Diagramme », « Projet ».
    #[property(get, set)]
    new_label: RefCell<String>,
    /// L'action de ce bouton : `win.new-ticket` ou `win.new-project`.
    #[property(get, set)]
    new_action: RefCell<String>,
    /// Faux sur une page qui ne crée rien : le bouton n'y est pas.
    #[property(get, set)]
    new_shown: Cell<bool>,

    #[template_child]
    page_label: TemplateChild<gtk::Label>,
    #[template_child]
    projects_link: TemplateChild<gtk::Button>,
    #[template_child]
    slash: TemplateChild<gtk::Label>,
    #[template_child]
    switch: TemplateChild<gtk::MenuButton>,
    #[template_child]
    switch_list: TemplateChild<gtk::Box>,

    projects: RefCell<Option<gio::ListStore>>,
    project_id: RefCell<Option<String>>,
}

#[glib::object_subclass]
impl ObjectSubclass for Header {
    const NAME: &'static str = "OverkillHeader";
    type Type = super::Header;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("app-header");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for Header {}
impl WidgetImpl for Header {}
impl BinImpl for Header {}

impl Header {
    /// Les projets proposés par le menu « Changer de projet ».
    pub(super) fn bind_projects(&self, projects: &gio::ListStore) {
        projects.connect_items_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_, _, _, _| imp.fill_switch()
        ));
        // Le nom ou la couleur d'un projet a pu changer depuis.
        self.switch.connect_active_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |switch| {
                if switch.is_active() {
                    imp.fill_switch();
                }
            }
        ));
        self.projects.replace(Some(projects.clone()));
        self.fill_switch();
    }

    /// Montre « Projets / nom du projet », ou le titre de la page sans projet.
    pub(super) fn show_project(&self, project: Option<&Project>) {
        let inside = project.is_some();
        self.page_label.set_visible(!inside);
        self.projects_link.set_visible(inside);
        self.slash.set_visible(inside);
        self.switch.set_visible(inside);
        self.project_id.replace(project.map(Project::id));
        self.obj()
            .set_project_name(project.map(Project::name).unwrap_or_default());
        self.fill_switch();
    }

    fn fill_switch(&self) {
        while let Some(row) = self.switch_list.first_child() {
            self.switch_list.remove(&row);
        }
        let Some(projects) = self.projects.borrow().clone() else {
            return;
        };
        let current = self.project_id.borrow().clone();
        for project in projects.iter::<Project>().flatten() {
            let planet = gtk::Box::builder().valign(gtk::Align::Center).build();
            planet.add_css_class("planet");
            crate::ui::tint(&planet, "planet", &project.color());
            let name = gtk::Label::builder()
                .label(project.name())
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            let check = gtk::Image::from_icon_name("ph-check-symbolic");
            check.set_visible(current.as_deref() == Some(project.id().as_str()));

            let content = gtk::Box::default();
            content.append(&planet);
            content.append(&name);
            content.append(&check);

            let row = gtk::Button::builder()
                .child(&content)
                .action_name("win.navigate")
                .action_target(&format!("project/{}", project.id()).to_variant())
                .build();
            row.add_css_class("menu-row");
            row.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.switch.popdown()
            ));
            self.switch_list.append(&row);
        }
    }
}
