use std::cell::{OnceCell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

use super::super::plan::{self, Finished, Known};
use crate::dates;
use crate::models::{DeletedProject, Project};
use crate::services::projects::Projects;
use crate::ui;

const NOT_RESTORED: &str = "n'a pas pu être restauré";

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/finished_dialog.ui")]
pub struct FinishedDialog {
    #[template_child]
    pub(in crate::pages::projects) title: TemplateChild<gtk::Label>,
    #[template_child]
    pub(in crate::pages::projects) years: TemplateChild<gtk::Box>,

    projects: OnceCell<Projects>,
    changed: RefCell<Option<glib::SignalHandlerId>>,
}

#[glib::object_subclass]
impl ObjectSubclass for FinishedDialog {
    const NAME: &'static str = "OverkillFinishedDialog";
    type Type = super::FinishedDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.install_action("finished.close", None, |dialog, _, _| {
            dialog.close();
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for FinishedDialog {
    fn constructed(&self) {
        self.parent_constructed();
        // Un clic à côté de la fenêtre la ferme, comme Échap et la croix.
        let click = gtk::GestureClick::new();
        click.connect_released(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_, _, x, y| {
                let dialog = imp.obj();
                if outside(&*dialog, x, y) {
                    dialog.close();
                }
            }
        ));
        self.obj().add_controller(click);
    }
}

impl WidgetImpl for FinishedDialog {}

impl AdwDialogImpl for FinishedDialog {
    fn closed(&self) {
        // Le service vit plus longtemps que la fenêtre.
        if let (Some(projects), Some(handler)) = (self.projects.get(), self.changed.take()) {
            projects.disconnect(handler);
        }
    }
}

/// Le point visé est hors de la feuille de la fenêtre : sur le voile.
fn outside(dialog: &impl IsA<gtk::Widget>, x: f64, y: f64) -> bool {
    let mut under = dialog.as_ref().pick(x, y, gtk::PickFlags::DEFAULT);
    while let Some(current) = under {
        if current.css_name() == "sheet" {
            return false;
        }
        under = current.parent();
    }
    true
}

impl FinishedDialog {
    pub(super) fn setup(&self, projects: &Projects) {
        self.projects
            .set(projects.clone())
            .expect("la fenêtre n'est configurée qu'une fois");
        let handler = projects.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.refresh()
        ));
        self.changed.replace(Some(handler));
        self.refresh();
    }

    fn refresh(&self) {
        let Some(projects) = self.projects.get() else {
            return;
        };
        while let Some(child) = self.years.first_child() {
            self.years.remove(&child);
        }
        let known: Vec<Known> = projects
            .list()
            .iter::<Project>()
            .flatten()
            .map(|project| Known::of(&project))
            .collect();
        let finished = plan::finished(&known, dates::today());
        let deleted = projects.deleted();
        let title = plan::past_title(finished.len(), deleted.len());
        self.obj().set_title(title);
        self.title.set_label(title);
        for (year, lines) in finished {
            let group = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .build();
            group.add_css_class("year");
            let name = gtk::Label::builder()
                .label(year.to_string())
                .xalign(0.0)
                .build();
            name.add_css_class("year-name");
            group.append(&name);
            for line in &lines {
                group.append(&self.row(line));
            }
            self.years.append(&group);
        }

        // Les projets supprimés, encore récupérables, ferment la liste.
        if !deleted.is_empty() {
            let group = gtk::Box::builder()
                .orientation(gtk::Orientation::Vertical)
                .build();
            group.add_css_class("year");
            let name = gtk::Label::builder().label("Supprimés").xalign(0.0).build();
            name.add_css_class("year-name");
            group.append(&name);
            for project in &deleted {
                group.append(&self.deleted_row(project));
            }
            self.years.append(&group);
        }
    }

    /// La ligne d'un projet supprimé : quand il sera effacé, et de quoi le
    /// restaurer. Elle n'ouvre rien.
    fn deleted_row(&self, project: &DeletedProject) -> gtk::Box {
        let planet = gtk::Box::builder().valign(gtk::Align::Center).build();
        planet.add_css_class("planet");
        ui::tint(&planet, "planet", &project.color);
        let name = gtk::Label::builder()
            .label(&project.name)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        name.add_css_class("name");
        // Dans les 30 jours, l'année ne dit rien de plus.
        let erased = gtk::Label::new(Some(&format!(
            "effacé le {}",
            dates::long(project.erased, project.erased)
        )));
        erased.add_css_class("erased");
        let restore = gtk::Button::builder()
            .label("Restaurer")
            .valign(gtk::Align::Center)
            .build();
        restore.add_css_class("btn");
        restore.add_css_class("btn-ghost");
        restore.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            erased,
            #[strong(rename_to = id)]
            project.id,
            move |restore| {
                restore.set_sensitive(false);
                imp.restore(&id, restore, &erased);
            }
        ));

        let row = gtk::Box::default();
        row.add_css_class("deleted-row");
        row.append(&planet);
        row.append(&name);
        row.append(&erased);
        row.append(&restore);
        row
    }

    /// Restaure un projet, puis ferme la fenêtre : il est de retour parmi
    /// les projets. Si l'API refuse, la ligne le dit.
    fn restore(&self, id: &str, button: &gtk::Button, status: &gtk::Label) {
        let Some(projects) = self.projects.get().cloned() else {
            return;
        };
        let id = id.to_owned();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            button,
            #[weak]
            status,
            async move {
                if projects.restore(&id).await {
                    imp.obj().close();
                } else {
                    status.set_label(NOT_RESTORED);
                    status.add_css_class("failed");
                    button.set_sensitive(true);
                }
            }
        ));
    }

    /// La ligne d'un projet terminé. Un clic ouvre le projet et ferme la
    /// fenêtre.
    fn row(&self, line: &Finished) -> gtk::Button {
        let planet = gtk::Box::builder().valign(gtk::Align::Center).build();
        planet.add_css_class("planet");
        planet.add_css_class(&format!("planet-{}", line.color));
        // Un texte est coupé à la largeur de sa colonne, pas à la sienne.
        let cell = |text: &str, class: &str, xalign: f32| {
            let label = gtk::Label::builder()
                .label(text)
                .xalign(xalign)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .max_width_chars(1)
                .build();
            label.add_css_class(class);
            label
        };
        let stacks = cell(&line.stacks, "stacks", 0.0);
        stacks.set_hexpand(true);

        let content = gtk::Box::default();
        content.append(&planet);
        content.append(&cell(&line.name, "name", 0.0));
        content.append(&stacks);
        content.append(&cell(&line.tickets, "tickets", 0.0));
        content.append(&cell(&line.period, "period", 1.0));

        let row = gtk::Button::builder()
            .child(&content)
            .tooltip_text("Ouvrir le projet")
            .action_name("win.navigate")
            .action_target(&format!("project/{}", line.id).to_variant())
            .build();
        row.add_css_class("finished-row");
        row.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                imp.obj().close();
            }
        ));
        row
    }
}
