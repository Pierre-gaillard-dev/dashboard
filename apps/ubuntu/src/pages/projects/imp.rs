use std::cell::OnceCell;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

use crate::models::Project;
use crate::services::board::LoadState;
use crate::services::projects::Projects;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/projects_page.ui")]
pub struct ProjectsPage {
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    message: TemplateChild<gtk::Label>,
    #[template_child]
    retry: TemplateChild<gtk::Button>,
    #[template_child]
    grid: TemplateChild<gtk::FlowBox>,

    projects: OnceCell<Projects>,
}

#[glib::object_subclass]
impl ObjectSubclass for ProjectsPage {
    const NAME: &'static str = "OverkillProjectsPage";
    type Type = super::ProjectsPage;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("projects-page");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for ProjectsPage {}
impl WidgetImpl for ProjectsPage {}
impl BoxImpl for ProjectsPage {}

impl ProjectsPage {
    pub(super) fn setup(&self, projects: &Projects) {
        self.projects
            .set(projects.clone())
            .expect("la page n'est configurée qu'une fois");

        self.grid.bind_model(Some(projects.list()), |object| {
            let project = object
                .downcast_ref::<Project>()
                .expect("la liste ne contient que des projets");
            card(project).upcast()
        });

        let refresh = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || imp.refresh()
        );
        projects.connect_state_notify({
            let refresh = refresh.clone();
            move |_| refresh()
        });
        projects
            .list()
            .connect_items_changed(move |_, _, _, _| refresh());
        self.retry.connect_clicked(glib::clone!(
            #[weak]
            projects,
            move |_| {
                glib::spawn_future_local(async move { projects.load().await });
            }
        ));
        self.refresh();
    }

    /// Choisit entre l'attente, un message et la liste.
    fn refresh(&self) {
        let Some(projects) = self.projects.get() else {
            return;
        };
        let empty = projects.list().n_items() == 0;
        let (page, message, can_retry) = match projects.state() {
            LoadState::Failed if empty => {
                ("message", "Les projets n'ont pas pu être chargés.", true)
            }
            LoadState::Ready if empty => ("message", "Aucun projet pour l'instant.", false),
            _ if empty => ("loading", "", false),
            _ => ("list", "", false),
        };
        self.message.set_label(message);
        self.retry.set_visible(can_retry);
        self.stack.set_visible_child_name(page);
    }
}

/// La carte d'un projet : sa planète, son nom et le résumé de ses tickets.
fn card(project: &Project) -> gtk::FlowBoxChild {
    let planet = gtk::Box::builder()
        .halign(gtk::Align::End)
        .valign(gtk::Align::Start)
        .build();
    planet.add_css_class("planet");
    let cover = gtk::Overlay::builder()
        .child(&gtk::Box::default())
        .overflow(gtk::Overflow::Hidden)
        .vexpand(true)
        .build();
    cover.add_overlay(&planet);
    cover.add_css_class("project-cover");
    // La couleur suit le rang du projet : elle peut changer après un déplacement.
    let paint = glib::clone!(
        #[weak]
        cover,
        #[weak]
        planet,
        move |project: &Project| {
            for color in ["blue", "copper", "teal"] {
                cover.remove_css_class(&format!("cover-{color}"));
                planet.remove_css_class(&format!("planet-{color}"));
            }
            cover.add_css_class(&format!("cover-{}", project.color()));
            planet.add_css_class(&format!("planet-{}", project.color()));
        }
    );
    paint(project);
    project.connect_color_notify(paint);

    let name = gtk::Label::builder()
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    name.add_css_class("project-name");
    project
        .bind_property("name", &name, "label")
        .sync_create()
        .build();
    let counts = gtk::Label::builder().xalign(0.0).build();
    counts.add_css_class("counts");
    project
        .bind_property("counts", &counts, "label")
        .sync_create()
        .build();

    let titles = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .hexpand(true)
        .build();
    titles.append(&name);
    titles.append(&counts);
    let foot = gtk::Box::default();
    foot.add_css_class("project-foot");
    foot.append(&titles);
    foot.append(&gtk::Image::from_icon_name("ph-caret-right-symbolic"));

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .build();
    content.append(&cover);
    content.append(&foot);

    let button = gtk::Button::builder()
        .child(&content)
        .overflow(gtk::Overflow::Hidden)
        .action_name("win.navigate")
        .action_target(&format!("project/{}", project.id()).to_variant())
        .build();
    button.add_css_class("glass-card");
    button.add_css_class("project-card");

    gtk::FlowBoxChild::builder()
        .child(&button)
        .focusable(false)
        .build()
}
