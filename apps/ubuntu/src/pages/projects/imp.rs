use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;

use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gio, glib};

use super::finished::FinishedDialog;
use super::plan::{self, Known};
use crate::dates;
use crate::models::{Project, TicketData};
use crate::pages::attempt::attempt;
use crate::services::board::LoadState;
use crate::services::projects::{Projects, slot};
use crate::ui;

/// Le nombre de tickets en cours qu'une carte montre.
const SHOWN: usize = 2;
/// Ce que dit le toast quand l'API refuse une action.
const MOVE_REFUSED: &str = "Le projet n'a pas été déplacé";
const RESTORE_REFUSED: &str = "Le projet n'a pas été restauré";
/// La page s'ouvre sur les cartes des projets en cours.
const DEFAULT_VIEW: &str = "cards";

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::ProjectsPage)]
#[template(resource = "/dev/overkill/Dashboard/ui/projects_page.ui")]
pub struct ProjectsPage {
    /// L'affichage : `cards`, les projets en cours, ou `timeline`, la frise
    /// de tous les projets. Il reste en place quand un projet s'ouvre.
    #[property(get, set = Self::set_view)]
    view: RefCell<String>,

    #[template_child]
    pub(super) finished_button: TemplateChild<gtk::Button>,
    #[template_child]
    pub(super) finished_icon: TemplateChild<gtk::Image>,
    #[template_child]
    pub(super) finished_label: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) finished_count: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) views: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) stack: TemplateChild<gtk::Stack>,
    #[template_child]
    pub(super) shown: TemplateChild<gtk::Stack>,
    #[template_child]
    pub(super) frise: TemplateChild<gtk::Overlay>,
    #[template_child]
    pub(super) marks: TemplateChild<ui::Rail>,
    #[template_child]
    pub(super) lines: TemplateChild<gtk::Box>,
    #[template_child]
    eclipse: TemplateChild<ui::Eclipse>,
    #[template_child]
    contours: TemplateChild<ui::Skeleton>,
    #[template_child]
    list: TemplateChild<gtk::Overlay>,
    #[template_child]
    pub(super) grid: TemplateChild<gtk::FlowBox>,

    pub(super) projects: OnceCell<Projects>,
    /// Les images déjà téléchargées, par adresse : une carte refaite ne
    /// retélécharge pas la sienne.
    covers: RefCell<HashMap<String, gdk::Texture>>,
    /// Le projet en train d'être glissé.
    dragged: RefCell<Option<String>>,
    /// Le projet qui vient d'être supprimé : « Annuler » le restaure.
    deleted: RefCell<Option<String>>,
    toast: ui::Toast,
}

#[glib::object_subclass]
impl ObjectSubclass for ProjectsPage {
    const NAME: &'static str = "OverkillProjectsPage";
    type Type = super::ProjectsPage;
    type ParentType = gtk::Box;

    fn class_init(klass: &mut Self::Class) {
        ui::Rail::ensure_type();
        ui::Eclipse::ensure_type();
        ui::Skeleton::ensure_type();
        klass.bind_template();
        klass.set_css_name("projects-page");
        klass.install_property_action("projects.view", "view");
        klass.install_action("projects.finished", None, |page, _, _| {
            page.imp().show_finished();
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for ProjectsPage {
    fn constructed(&self) {
        self.parent_constructed();
        self.view.replace(DEFAULT_VIEW.to_owned());
        // La hauteur de la frise est celle de ses lignes, pas des repères.
        self.frise.set_measure_overlay(&*self.lines, true);
    }
}

impl WidgetImpl for ProjectsPage {}
impl BoxImpl for ProjectsPage {}

impl ProjectsPage {
    pub(super) fn setup(&self, projects: &Projects) {
        self.projects
            .set(projects.clone())
            .expect("la page n'est configurée qu'une fois");

        self.list.add_overlay(self.toast.widget());
        // Une action refusée s'efface quand la suivante part.
        let toast = self.toast.clone();
        projects
            .link()
            .connect_called(move || toast.dismiss_refusal());
        self.grid.bind_model(
            Some(projects.active()),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                #[upgrade_or_panic]
                move |object| {
                    let project = object
                        .downcast_ref::<Project>()
                        .expect("la liste ne contient que des projets");
                    imp.card(project).upcast()
                }
            ),
        );

        let refresh = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || imp.refresh()
        );
        projects.connect_state_notify({
            let refresh = refresh.clone();
            move |_| refresh()
        });
        projects.connect_changed(move |_| refresh());

        // Un projet supprimé depuis sa page : la liste le dit, et « Annuler »
        // le restaure.
        projects.connect_deleted(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |id, name| {
                imp.deleted.replace(Some(id.to_owned()));
                imp.toast.show(&format!("« {name} » supprimé"), true);
            }
        ));
        self.toast.connect_undo(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || imp.restore_deleted()
        ));
        self.contours.fill(&super::contours::contours());
        projects
            .link()
            .bind_property("retrying", &*self.eclipse, "retrying")
            .sync_create()
            .build();
        self.refresh();
    }

    fn set_view(&self, view: String) {
        self.view.replace(view);
        self.show_view();
    }

    fn show_view(&self) {
        self.shown.set_visible_child_name(&self.view.borrow());
    }

    /// Choisit entre l'attente, l'éclipse, l'invitation à créer un projet
    /// et la liste, puis met à jour ce qui dépend des dates des projets.
    fn refresh(&self) {
        let Some(projects) = self.projects.get() else {
            return;
        };
        let empty = projects.list().n_items() == 0;
        let page = match projects.state() {
            LoadState::Failed if empty => "failed",
            LoadState::Ready if empty => "empty",
            _ if empty => "loading",
            _ => "list",
        };
        ui::skeleton::show(&self.stack, page);

        // « Terminés 5 » ne s'affiche pas sans projet terminé ni supprimé, le
        // choix de l'affichage pas sans projet.
        let today = dates::today();
        let finished = projects
            .list()
            .iter::<Project>()
            .flatten()
            .filter(|project| project.finished(today))
            .count();
        let deleted = projects.deleted().len();
        let button = plan::past_button(finished, deleted);
        if let Some((icon, label, count)) = button {
            self.finished_icon.set_icon_name(Some(icon));
            self.finished_label.set_label(label);
            self.finished_count.set_label(&count.to_string());
            self.finished_button
                .set_tooltip_text(Some(plan::past_title(finished, deleted)));
        }
        self.finished_button.set_visible(button.is_some());
        self.views.set_visible(!empty);
        self.show_view();
        self.fill_timeline(today);
    }

    /// Les projets connus, tels que la frise et la fenêtre les lisent.
    pub(super) fn known(&self) -> Vec<Known> {
        self.projects
            .get()
            .map(|projects| {
                projects
                    .list()
                    .iter::<Project>()
                    .flatten()
                    .map(|project| Known::of(&project))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Restaure le projet que le toast vient d'annoncer supprimé.
    fn restore_deleted(&self) {
        let (Some(projects), Some(id)) = (self.projects.get().cloned(), self.deleted.take()) else {
            return;
        };
        attempt(
            &projects.link(),
            &self.toast,
            RESTORE_REFUSED,
            glib::clone!(
                #[strong]
                projects,
                move || {
                    let (projects, id) = (projects.clone(), id.clone());
                    async move { projects.restore(&id).await }
                }
            ),
            |_| {},
        );
    }

    fn show_finished(&self) {
        let Some(projects) = self.projects.get() else {
            return;
        };
        FinishedDialog::new(projects).present(Some(&*self.obj()));
    }
}

/// Les identifiants des projets d'une liste, dans l'ordre.
fn ids(list: &gio::ListStore) -> Vec<String> {
    list.iter::<Project>()
        .flatten()
        .map(|project| project.id())
        .collect()
}

/// « 2/3 » : les sous-tickets terminés d'un ticket. Vide s'il n'en a pas.
fn progress(ticket: &TicketData) -> String {
    match ticket.subs.len() {
        0 => String::new(),
        all => format!("{}/{all}", ticket.subs_done()),
    }
}

/// Ce qu'une carte dit sous ses tickets en cours.
fn remainder(doing: usize) -> Option<String> {
    match doing {
        0 => Some("Rien en cours".to_owned()),
        doing if doing > SHOWN => Some(format!("et {} de plus en cours", doing - SHOWN)),
        _ => None,
    }
}

/// Un ticket en cours sur la carte : la couleur de sa feature, son titre et
/// l'avancement de ses sous-tickets. Un clic l'ouvre dans son projet.
fn ticket_row(project: &Project, ticket: &TicketData) -> gtk::Button {
    let content = gtk::Box::default();
    match &ticket.feature {
        Some(feature) => content.append(&ui::dot(&feature.color, 8)),
        None => {
            let pip = gtk::Box::builder().valign(gtk::Align::Center).build();
            pip.add_css_class("pip");
            content.append(&pip);
        }
    }
    let name = gtk::Label::builder()
        .label(&ticket.name)
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build();
    content.append(&name);
    let progress = progress(ticket);
    if !progress.is_empty() {
        let subs = gtk::Label::new(Some(&progress));
        subs.add_css_class("subs");
        content.append(&subs);
    }
    let row = gtk::Button::builder()
        .child(&content)
        .tooltip_text("Ouvrir le ticket")
        .action_name("win.open-ticket")
        .action_target(&format!("{}/{}", project.id(), ticket.id).to_variant())
        .build();
    row.add_css_class("doing-ticket");
    row
}

/// Les deux premiers tickets en cours d'un projet, puis ce qui reste à en
/// dire. Tant que ses tickets ne sont pas lus, rien.
fn fill_doing(container: &gtk::Box, project: &Project) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
    if project.counts().is_empty() {
        return;
    }
    let doing = project.doing();
    for ticket in doing.iter().take(SHOWN) {
        container.append(&ticket_row(project, ticket));
    }
    if let Some(text) = remainder(doing.len()) {
        let label = gtk::Label::builder().label(&text).xalign(0.0).build();
        label.add_css_class(if doing.is_empty() { "nothing" } else { "more" });
        container.append(&label);
    }
}

impl ProjectsPage {
    /// La carte d'un projet : sa planète ou son image, son nom, ses
    /// compteurs et ses tickets en cours.
    fn card(&self, project: &Project) -> gtk::FlowBoxChild {
        let planet = gtk::Box::builder()
            .halign(gtk::Align::End)
            .valign(gtk::Align::Start)
            .build();
        planet.add_css_class("planet");
        let picture = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Cover)
            .can_shrink(true)
            .visible(false)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        let cover = gtk::Overlay::builder()
            .child(&gtk::Box::default())
            .overflow(gtk::Overflow::Hidden)
            .build();
        cover.add_overlay(&planet);
        cover.add_overlay(&picture);
        cover.add_css_class("project-cover");
        // La couleur du projet se change depuis sa page.
        let paint = glib::clone!(
            #[weak]
            cover,
            #[weak]
            planet,
            move |project: &Project| {
                ui::tint(&cover, "cover", &project.color());
                ui::tint(&planet, "planet", &project.color());
            }
        );
        paint(project);
        let painted = project.connect_color_notify(paint);

        // L'image principale remplace la planète une fois lue.
        let show_cover = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            picture,
            #[weak]
            planet,
            move |project: &Project| imp.show_cover(&project.cover(), &picture, &planet)
        );
        show_cover(project);
        let covered = project.connect_cover_notify(show_cover);

        let name = gtk::Label::builder()
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        name.add_css_class("project-name");
        project
            .bind_property("name", &name, "label")
            .sync_create()
            .build();
        let counts = gtk::Label::new(None);
        counts.add_css_class("counts");
        project
            .bind_property("counts", &counts, "label")
            .sync_create()
            .build();
        let head = gtk::Box::default();
        head.add_css_class("project-head");
        head.append(&name);
        head.append(&counts);

        let top = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .build();
        top.append(&cover);
        top.append(&head);
        let route = format!("project/{}", project.id()).to_variant();
        let open = gtk::Button::builder()
            .child(&top)
            .action_name("win.navigate")
            .action_target(&route)
            .build();
        open.add_css_class("project-open");

        let doing = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .vexpand(true)
            .build();
        doing.add_css_class("project-doing");
        fill_doing(&doing, project);
        let summarized = project.connect_counts_notify(glib::clone!(
            #[weak]
            doing,
            move |project| fill_doing(&doing, project)
        ));

        let card = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .overflow(gtk::Overflow::Hidden)
            .build();
        card.add_css_class("glass-card");
        card.add_css_class("project-card");
        card.append(&open);
        card.append(&doing);
        // Un clic ailleurs que sur un ticket ouvre le projet.
        let click = gtk::GestureClick::new();
        click.connect_released(glib::clone!(
            #[weak]
            card,
            move |_, _, x, y| {
                let mut under = card.pick(x, y, gtk::PickFlags::DEFAULT);
                while let Some(current) = under.filter(|current| *current != card) {
                    if current.is::<gtk::Button>() {
                        return;
                    }
                    under = current.parent();
                }
                card.activate_action("win.navigate", Some(&route)).ok();
            }
        ));
        card.add_controller(click);

        // Les traits qui montrent où ira la carte glissée, dans la gouttière.
        let place = gtk::Overlay::builder().child(&card).build();
        place.add_css_class("project-place");
        for (side, align) in [("before", gtk::Align::Start), ("after", gtk::Align::End)] {
            let mark = gtk::Box::builder()
                .halign(align)
                .can_target(false)
                .accessible_role(gtk::AccessibleRole::Presentation)
                .build();
            mark.add_css_class("drop-mark");
            mark.add_css_class(side);
            place.add_overlay(&mark);
        }
        self.make_movable(&place, &card, &project.id());

        let child = gtk::FlowBoxChild::builder()
            .child(&place)
            .focusable(false)
            .build();
        // La carte partie, le projet ne la prévient plus.
        let handlers = RefCell::new(Some([painted, covered, summarized]));
        child.connect_destroy(glib::clone!(
            #[weak]
            project,
            move |_| {
                for handler in handlers.take().into_iter().flatten() {
                    project.disconnect(handler);
                }
            }
        ));
        child
    }

    /// Montre l'image à cette adresse, ou la planète tant qu'elle n'est pas
    /// lue, si elle est illisible ou s'il n'y en a pas.
    fn show_cover(&self, address: &str, picture: &gtk::Picture, planet: &gtk::Box) {
        // L'adresse attendue : une autre a pu être choisie pendant la lecture.
        picture.set_widget_name(address);
        let show = |texture: Option<&gdk::Texture>| {
            picture.set_paintable(texture);
            picture.set_visible(texture.is_some());
            planet.set_visible(texture.is_none());
        };
        let known = self.covers.borrow().get(address).cloned();
        show(known.as_ref());
        let Some(projects) = self.projects.get().cloned() else {
            return;
        };
        if address.is_empty() || known.is_some() {
            return;
        }
        let address = address.to_owned();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            picture,
            #[weak]
            planet,
            async move {
                let bytes = projects.picture(&address).await;
                let Some(texture) = bytes.and_then(|bytes| gdk::Texture::from_bytes(&bytes).ok())
                else {
                    return;
                };
                imp.covers
                    .borrow_mut()
                    .insert(address.clone(), texture.clone());
                if picture.widget_name() == address {
                    picture.set_paintable(Some(&texture));
                    picture.set_visible(true);
                    planet.set_visible(false);
                }
            }
        ));
    }

    /* ───────────── Ordre des projets ───────────── */

    /// Une carte se glisse sur une autre : elle se pose avant ou après,
    /// selon la moitié survolée.
    fn make_movable(&self, place: &gtk::Overlay, card: &gtk::Box, id: &str) {
        let drag = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let moved = id.to_owned();
        drag.connect_prepare(move |_, _, _| {
            Some(gdk::ContentProvider::for_value(&moved.to_value()))
        });
        let moved = id.to_owned();
        drag.connect_drag_begin(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            place,
            #[weak]
            card,
            move |drag, _| {
                drag.set_icon(Some(&gtk::WidgetPaintable::new(Some(&card))), 0, 0);
                place.add_css_class("dragged");
                imp.dragged.replace(Some(moved.clone()));
            }
        ));
        drag.connect_drag_end(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            place,
            move |_, _, _| {
                place.remove_css_class("dragged");
                imp.dragged.replace(None);
            }
        ));
        place.add_controller(drag);

        let drop = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        let target = id.to_owned();
        drop.connect_motion(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            place,
            #[upgrade_or]
            gdk::DragAction::empty(),
            move |_, x, _| {
                place.remove_css_class("drop-before");
                place.remove_css_class("drop-after");
                let dragged = imp.dragged.borrow().clone();
                // Sur elle-même, la carte ne va nulle part.
                if dragged.is_none() || dragged.as_deref() == Some(target.as_str()) {
                    return gdk::DragAction::empty();
                }
                place.add_css_class(if x > f64::from(place.width()) / 2.0 {
                    "drop-after"
                } else {
                    "drop-before"
                });
                gdk::DragAction::MOVE
            }
        ));
        drop.connect_leave(glib::clone!(
            #[weak]
            place,
            move |_| {
                place.remove_css_class("drop-before");
                place.remove_css_class("drop-after");
            }
        ));
        let target = id.to_owned();
        drop.connect_drop(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            place,
            #[upgrade_or]
            false,
            move |_, value, x, _| {
                let after = x > f64::from(place.width()) / 2.0;
                place.remove_css_class("drop-before");
                place.remove_css_class("drop-after");
                let Ok(moved) = value.get::<String>() else {
                    return false;
                };
                imp.drop_project(&moved, &target, after)
            }
        ));
        place.add_controller(drop);
    }

    /// Pose le projet `moved` avant ou après `target`. `false` s'il ne
    /// change pas de place.
    pub(super) fn drop_project(&self, moved: &str, target: &str, after: bool) -> bool {
        let Some(projects) = self.projects.get().cloned() else {
            return false;
        };
        // Les cartes ne montrent que les projets en cours : lâchée là où
        // elle est déjà parmi eux, la carte ne bouge pas.
        if slot(&ids(projects.active()), moved, target, after).is_none() {
            return false;
        }
        // L'API range tous les projets dans une seule liste : le rang
        // envoyé compte aussi les projets terminés, que les cartes cachent.
        let Some(to) = slot(&ids(projects.list()), moved, target, after) else {
            return false;
        };
        let moved = moved.to_owned();
        attempt(
            &projects.link(),
            &self.toast,
            MOVE_REFUSED,
            glib::clone!(
                #[strong]
                projects,
                move || {
                    let (projects, moved) = (projects.clone(), moved.clone());
                    async move { projects.move_project(&moved, to).await }
                }
            ),
            |_| {},
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::{Value, json};
    use wiremock::matchers::{method, path, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::{
        DOING, KANBAN, PROJECT, TODO, id, labels, statuses, ticket,
    };
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const PORTFOLIO: &str = "00000000-0000-4000-8000-0000000000d1";
    const EDITOR: &str = "00000000-0000-4000-8000-0000000000d2";

    /// Un projet, dont la couleur est celle de sa place au départ.
    fn project(id: &str, name: &str, position: u32) -> Value {
        let color = ["blue", "copper", "teal"][position as usize % 3];
        json!({
            "id": id,
            "color": color,
            "coverUrl": null,
            "githubUrl": null,
            "prodUrl": null,
            "isPublic": false,
            "isFeatured": false,
            "position": position,
            "startDate": null,
            "endDate": null,
            "stackIds": [],
            "translations": [
                { "languageCode": "fr", "slug": "page", "title": name, "metaTitle": null, "metaDescription": null },
            ],
            "createdAt": "2026-01-01T00:00:00.000Z",
            "updatedAt": "2026-01-01T00:00:00.000Z",
        })
    }

    /// Trois projets : le premier a trois tickets en cours et un à faire, le
    /// deuxième un seul à faire, le dernier aucun. Déplacer un projet
    /// répond `moved`.
    async fn projects_server(moved: u16) -> MockServer {
        let api = server().await;
        let overkill = json!([
            ticket(
                1,
                "Brancher la palette",
                DOING,
                0,
                json!({ "labelIds": [KANBAN] })
            ),
            ticket(
                2,
                "Poser les commandes",
                TODO,
                0,
                json!({ "parentId": id(1) })
            ),
            ticket(
                3,
                "Lire les raccourcis",
                crate::services::board::tests::DONE,
                1,
                json!({ "parentId": id(1) })
            ),
            ticket(4, "Routes des diagrammes", DOING, 1, json!({})),
            ticket(5, "Fenêtre d'un bloc", DOING, 2, json!({})),
            ticket(6, "Pièces jointes", TODO, 0, json!({})),
        ]);
        for (route, body) in [
            ("/v1/statuses".to_owned(), statuses()),
            ("/v1/stacks".to_owned(), json!([])),
            (
                "/v1/projects".to_owned(),
                json!([
                    project(PORTFOLIO, "Portfolio", 1),
                    project(PROJECT, "Overkill", 0),
                    project(EDITOR, "Éditeur", 2),
                ]),
            ),
            (format!("/v1/projects/{PROJECT}/labels"), labels()),
            (format!("/v1/projects/{PROJECT}/tickets"), overkill),
            (format!("/v1/projects/{PORTFOLIO}/labels"), json!([])),
            (
                format!("/v1/projects/{PORTFOLIO}/tickets"),
                json!([ticket(7, "Image des projets", TODO, 0, json!({}))]),
            ),
            (format!("/v1/projects/{EDITOR}/labels"), json!([])),
            (format!("/v1/projects/{EDITOR}/tickets"), json!([])),
        ] {
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(&api)
                .await;
        }
        Mock::given(method("POST"))
            .and(path_regex("^/v1/projects/[^/]+/move$"))
            .respond_with(ResponseTemplate::new(moved).set_body_json(project(EDITOR, "Éditeur", 0)))
            .mount(&api)
            .await;
        api
    }

    const READING: &str = "00000000-0000-4000-8000-0000000000d3";
    const BOT: &str = "00000000-0000-4000-8000-0000000000d4";
    const KOTLIN: &str = "00000000-0000-4000-8000-0000000000e1";
    const SQLITE: &str = "00000000-0000-4000-8000-0000000000e2";

    /// Un projet avec sa période et ses technologies.
    fn dated(project: Value, start: Value, end: Value, stacks: &[&str]) -> Value {
        let mut project = project;
        project["startDate"] = start;
        project["endDate"] = end;
        project["stackIds"] = json!(stacks);
        project
    }

    /// Deux projets en cours et deux terminés, mêlés dans l'ordre de l'API :
    /// Overkill, Lecture (terminé), Portfolio, Bot (terminé).
    async fn history_server() -> MockServer {
        let api = server().await;
        let done = |n: u32, name: &str| {
            ticket(
                n,
                name,
                crate::services::board::tests::DONE,
                0,
                json!({ "endDate": "2025-03-20T11:00:00.000Z" }),
            )
        };
        let projects = json!([
            dated(
                project(PROJECT, "Overkill", 0),
                json!("2026-11-02"),
                json!(null),
                &[]
            ),
            dated(
                project(READING, "Lecture", 1),
                json!("2025-06-02"),
                json!("2025-09-30"),
                &[KOTLIN, SQLITE]
            ),
            dated(
                project(PORTFOLIO, "Portfolio", 2),
                json!("2025-02-10"),
                json!(null),
                &[]
            ),
            dated(
                project(BOT, "Bot", 3),
                json!("2024-11-04"),
                json!("2025-04-01"),
                &[]
            ),
        ]);
        let stack = |id: &str, title: &str| json!({ "id": id, "title": title, "slug": title.to_lowercase(), "color": "#CE7B4A" });
        for (route, body) in [
            ("/v1/statuses".to_owned(), statuses()),
            (
                "/v1/stacks".to_owned(),
                json!([stack(SQLITE, "SQLite"), stack(KOTLIN, "Kotlin")]),
            ),
            ("/v1/projects".to_owned(), projects),
            (
                format!("/v1/projects/{PROJECT}/tickets"),
                json!([ticket(1, "Brancher la palette", DOING, 0, json!({}))]),
            ),
            (
                format!("/v1/projects/{READING}/tickets"),
                json!([done(10, "Importer"), done(11, "Exporter")]),
            ),
            (format!("/v1/projects/{PORTFOLIO}/tickets"), json!([])),
            (
                format!("/v1/projects/{BOT}/tickets"),
                json!([done(20, "Commandes")]),
            ),
        ] {
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(body))
                .mount(&api)
                .await;
        }
        Mock::given(method("GET"))
            .and(path_regex("^/v1/projects/[^/]+/labels$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .mount(&api)
            .await;
        Mock::given(method("POST"))
            .and(path_regex("^/v1/projects/[^/]+/move$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(project(PROJECT, "Overkill", 2)))
            .mount(&api)
            .await;
        Mock::given(method("PATCH"))
            .and(path_regex("^/v1/projects/[^/]+$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(project(
                PORTFOLIO,
                "Portfolio",
                2,
            )))
            .mount(&api)
            .await;
        api
    }

    /// Le nom des projets montrés en cartes.
    fn cards(page: &super::super::ProjectsPage) -> Vec<String> {
        (0..)
            .map_while(|rank| page.imp().grid.child_at_index(rank))
            .map(|card| texts(&card)[0].clone())
            .collect()
    }

    async fn until_async(done: impl AsyncFn() -> bool) {
        for _ in 0..200 {
            if done().await {
                return;
            }
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        panic!("l'attente a expiré");
    }

    async fn until(done: impl Fn() -> bool) {
        for _ in 0..200 {
            if done() {
                return;
            }
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        panic!("l'attente a expiré");
    }

    /// La liste, ses projets et leurs tickets lus.
    async fn page(api: &MockServer) -> (super::super::ProjectsPage, Projects) {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let projects = Projects::new(&session);
        let page = super::super::ProjectsPage::new(&projects);
        projects.load().await;
        (page, projects)
    }

    /// Les textes d'un widget et de ce qu'il contient, dans l'ordre.
    fn texts(widget: &impl IsA<gtk::Widget>) -> Vec<String> {
        let mut found = Vec::new();
        let mut child = widget.as_ref().first_child();
        while let Some(current) = child {
            match current.downcast_ref::<gtk::Label>() {
                Some(label) => found.push(label.label().to_string()),
                None => found.extend(texts(&current)),
            }
            child = current.next_sibling();
        }
        found
    }

    fn card(page: &super::super::ProjectsPage, rank: i32) -> Vec<String> {
        let card = page
            .imp()
            .grid
            .child_at_index(rank)
            .expect("une carte à ce rang");
        texts(&card)
    }

    fn order(projects: &Projects) -> Vec<(String, String)> {
        projects
            .list()
            .iter::<Project>()
            .flatten()
            .map(|project| (project.name(), project.color()))
            .collect()
    }

    #[test]
    fn a_card_says_what_its_two_tickets_leave_out() {
        assert_eq!(remainder(0).as_deref(), Some("Rien en cours"));
        assert_eq!(remainder(1), None);
        assert_eq!(remainder(2), None);
        assert_eq!(remainder(5).as_deref(), Some("et 3 de plus en cours"));
    }

    #[gtk::test]
    fn a_card_sums_up_the_tickets_of_its_project() {
        let api = prepare(projects_server(200));
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            assert_eq!(
                page.imp().stack.visible_child_name().as_deref(),
                Some("list")
            );
            // Dans l'ordre de l'API : les deux premiers tickets en cours,
            // l'avancement des sous-tickets, puis ce qui reste.
            assert_eq!(
                card(&page, 0),
                [
                    "Overkill",
                    "1 à faire · 3 en cours",
                    "Brancher la palette",
                    "1/2",
                    "Routes des diagrammes",
                    "et 1 de plus en cours"
                ]
            );
            assert_eq!(card(&page, 1), ["Portfolio", "1 à faire", "Rien en cours"]);
            assert_eq!(card(&page, 2), ["Éditeur", "Aucun ticket", "Rien en cours"]);
        });
    }

    /// Le premier widget de ce type sous un autre.
    fn inside<T: IsA<gtk::Widget>>(widget: &impl IsA<gtk::Widget>) -> Option<T> {
        let mut child = widget.as_ref().first_child();
        while let Some(current) = child {
            if let Some(found) = current.downcast_ref::<T>() {
                return Some(found.clone());
            }
            if let Some(found) = inside::<T>(&current) {
                return Some(found);
            }
            child = current.next_sibling();
        }
        None
    }

    #[gtk::test]
    fn the_main_image_of_a_project_replaces_its_planet() {
        use base64::Engine;
        // Un PNG d'un pixel.
        const PIXEL: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";
        let api = prepare(async {
            let api = projects_server(200).await;
            let pixel = base64::engine::general_purpose::STANDARD
                .decode(PIXEL)
                .expect("l'image du test est lisible");
            Mock::given(method("GET"))
                .and(path("/cover.png"))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(pixel))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let card = page.imp().grid.child_at_index(0).expect("une carte");
            let picture = inside::<gtk::Picture>(&card).expect("la place de l'image");
            assert!(!picture.is_visible());

            let project = projects.find(PROJECT).expect("le projet lu");
            project.set_cover(format!("{}/cover.png", api.uri()));
            until(|| picture.paintable().is_some()).await;
            assert!(picture.is_visible());

            // L'image retirée ou illisible, la planète revient.
            project.set_cover(format!("{}/absente.png", api.uri()));
            assert!(!picture.is_visible());
            project.set_cover("");
            assert!(!picture.is_visible());
        });
    }

    #[gtk::test]
    fn a_dropped_card_moves_its_project() {
        let api = prepare(projects_server(200));
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            let moves = async || {
                let requests = api.received_requests().await.unwrap_or_default();
                requests
                    .iter()
                    .filter(|request| request.method.as_str() == "POST")
                    .filter(|request| request.url.path().ends_with("/move"))
                    .map(|request| {
                        let body: Value = request.body_json().unwrap_or(Value::Null);
                        (request.url.path().to_owned(), body)
                    })
                    .collect::<Vec<_>>()
            };

            // Sur elle-même, ou du côté où elle est déjà : rien ne part.
            assert!(!imp.drop_project(EDITOR, EDITOR, false));
            assert!(!imp.drop_project(EDITOR, PORTFOLIO, true));

            // Lâchée sur la moitié gauche de la première, elle passe devant.
            assert!(imp.drop_project(EDITOR, PROJECT, false));
            until(|| order(&projects)[0].0 == "Éditeur").await;
            assert_eq!(
                order(&projects),
                [
                    ("Éditeur".to_owned(), "teal".to_owned()),
                    ("Overkill".to_owned(), "blue".to_owned()),
                    ("Portfolio".to_owned(), "copper".to_owned()),
                ]
            );
            assert_eq!(card(&page, 0)[0], "Éditeur");
            for _ in 0..200 {
                if !moves().await.is_empty() {
                    break;
                }
                glib::timeout_future(Duration::from_millis(10)).await;
            }
            assert_eq!(
                moves().await,
                [(
                    format!("/v1/projects/{EDITOR}/move"),
                    json!({ "position": 0 })
                )]
            );
        });
    }

    #[gtk::test]
    fn projects_never_read_show_the_eclipse() {
        let api = prepare(server());
        on_gtk_loop(async {
            // Le faux serveur ne connaît pas la liste des projets.
            let (page, _) = page(&api).await;
            assert_eq!(
                page.imp().stack.visible_child_name().as_deref(),
                Some("failed")
            );
        });
    }

    #[gtk::test]
    fn projects_already_read_stay_when_a_later_reading_fails() {
        let api = prepare(projects_server(200));
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let read = projects.list().n_items();
            assert!(read > 0);

            // Le faux serveur oublie tout : la relecture échoue.
            api.reset().await;
            projects.load().await;
            assert_eq!(projects.list().n_items(), read);
            assert_eq!(
                page.imp().stack.visible_child_name().as_deref(),
                Some("list")
            );
        });
    }

    #[gtk::test]
    fn a_refused_move_puts_the_cards_back() {
        let api = prepare(projects_server(500));
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            assert!(imp.drop_project(PROJECT, EDITOR, true));

            // L'API a refusé : un toast le dit, et la liste relue retrouve
            // son ordre.
            until(|| texts(imp.toast.widget()).contains(&MOVE_REFUSED.to_owned())).await;
            assert_eq!(
                order(&projects),
                [
                    ("Overkill".to_owned(), "blue".to_owned()),
                    ("Portfolio".to_owned(), "copper".to_owned()),
                    ("Éditeur".to_owned(), "teal".to_owned()),
                ]
            );
        });
    }

    /// Le bouton qui porte ce texte, sous `root`.
    fn button(root: &impl IsA<gtk::Widget>, label: &str) -> Option<gtk::Button> {
        let mut child = root.as_ref().first_child();
        while let Some(current) = child {
            if let Some(button) = current.downcast_ref::<gtk::Button>()
                && texts(button).iter().any(|text| text == label)
            {
                return Some(button.clone());
            }
            if let Some(found) = button(&current, label) {
                return Some(found);
            }
            child = current.next_sibling();
        }
        None
    }

    async fn restores(api: &MockServer) -> Vec<String> {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.method.as_str() == "POST")
            .map(|request| request.url.path().to_owned())
            .filter(|path| path.ends_with("/restore"))
            .collect()
    }

    #[gtk::test]
    fn deleted_projects_wait_in_the_window_to_be_restored() {
        let api = prepare(async {
            let api = history_server().await;
            let mut gone = project(EDITOR, "Ancien essai", 4);
            gone["color"] = json!("pink");
            gone["deletedAt"] = json!("2026-12-28T10:00:00.000Z");
            gone["purgeAt"] = json!("2027-01-27T10:00:00.000Z");
            Mock::given(method("GET"))
                .and(path("/v1/projects/deleted"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([gone])))
                .mount(&api)
                .await;
            Mock::given(method("POST"))
                .and(path(format!("/v1/projects/{EDITOR}/restore")))
                .respond_with(ResponseTemplate::new(200).set_body_json(project(
                    EDITOR,
                    "Ancien essai",
                    4,
                )))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            // Avec des projets terminés, le bouton compte toujours ceux-là.
            assert_eq!(imp.finished_label.label(), "Terminés");
            assert_eq!(imp.finished_count.label(), "2");
            assert_eq!(
                imp.finished_button.tooltip_text().as_deref(),
                Some("Projets terminés et supprimés")
            );

            // Les supprimés ferment la fenêtre, avec leur date d'effacement.
            let dialog = FinishedDialog::new(&projects);
            assert_eq!(dialog.imp().title.label(), "Projets terminés et supprimés");
            let lines = texts(&*dialog.imp().years);
            assert_eq!(
                lines[lines.len() - 4..],
                [
                    "Supprimés",
                    "Ancien essai",
                    "effacé le 27 janvier",
                    "Restaurer"
                ]
            );
            let restore = button(&*dialog.imp().years, "Restaurer").expect("de quoi restaurer");
            restore.emit_clicked();
            until_async(async || restores(&api).await.len() == 1).await;
            assert_eq!(
                restores(&api).await,
                [format!("/v1/projects/{EDITOR}/restore")]
            );

            // Un projet tout juste supprimé : la liste le dit, et « Annuler »
            // le restaure.
            projects.emit_by_name::<()>("deleted", &[&EDITOR, &"Ancien essai"]);
            assert!(texts(imp.toast.widget()).contains(&"« Ancien essai » supprimé".to_owned()));
            let undo = button(imp.toast.widget(), "Annuler").expect("de quoi annuler");
            assert!(undo.is_visible());
            undo.emit_clicked();
            until_async(async || restores(&api).await.len() == 2).await;
        });
    }

    #[gtk::test]
    fn finished_projects_leave_the_cards_for_their_window() {
        let api = prepare(history_server());
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            assert_eq!(cards(&page), ["Overkill", "Portfolio"]);
            assert!(imp.finished_button.is_visible() && imp.views.is_visible());
            assert_eq!(imp.finished_count.label(), "2");

            // La fenêtre : le dernier terminé en premier, par année de fin.
            let dialog = FinishedDialog::new(&projects);
            assert_eq!(
                texts(&*dialog.imp().years),
                [
                    "2025",
                    "Lecture",
                    "Kotlin · SQLite",
                    "2 tickets",
                    "juin à septembre 2025",
                    "Bot",
                    "",
                    "1 ticket",
                    "novembre 2024 à avril 2025",
                ]
            );

            // Une date de fin passée fait quitter les cartes, la retirer y
            // ramène.
            let yesterday = dates::today().pred_opt().expect("un jour avant");
            let period = |end| crate::models::Change::Period { start: None, end };
            assert!(projects.change(PORTFOLIO, period(Some(yesterday))).await);
            assert_eq!(cards(&page), ["Overkill"]);
            assert_eq!(imp.finished_count.label(), "3");
            assert_eq!(texts(&*dialog.imp().years)[1], "Portfolio");
            assert!(projects.change(PORTFOLIO, period(None)).await);
            assert_eq!(cards(&page), ["Overkill", "Portfolio"]);
            assert_eq!(imp.finished_count.label(), "2");
        });
    }

    #[gtk::test]
    fn the_timeline_shows_every_project_on_one_scale() {
        let api = prepare(history_server());
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            let shown = || imp.shown.visible_child_name().unwrap_or_default();
            assert_eq!(shown(), "cards");
            page.set_view("timeline");
            assert_eq!(shown(), "timeline");

            // Les projets en cours, du plus récent au plus ancien, puis les
            // terminés, le dernier fini en premier.
            assert_eq!(
                texts(&*imp.lines),
                [
                    "Overkill",
                    "depuis novembre 2026",
                    "Portfolio",
                    "depuis février 2025",
                    "Lecture",
                    "juin à septembre 2025",
                    "Bot",
                    "novembre 2024 à avril 2025",
                ]
            );
            // Plus de dix-huit mois : un repère par année.
            assert_eq!(texts(&*imp.marks)[..3], ["2024", "2025", "2026"]);

            // L'affichage choisi reste en place quand la liste est relue.
            imp.projects.get().expect("le service").load().await;
            assert_eq!(shown(), "timeline");
        });
    }

    #[gtk::test]
    fn a_dropped_card_counts_the_hidden_projects() {
        let api = prepare(history_server());
        on_gtk_loop(async {
            let (page, projects) = page(&api).await;
            let imp = page.imp();
            // Overkill est déjà avant Portfolio parmi les cartes.
            assert!(!imp.drop_project(PROJECT, PORTFOLIO, false));

            // Après Portfolio : le rang envoyé compte Lecture, terminé et
            // caché entre les deux.
            assert!(imp.drop_project(PROJECT, PORTFOLIO, true));
            until(|| cards(&page) == ["Portfolio", "Overkill"]).await;
            assert_eq!(
                order(&projects)
                    .into_iter()
                    .map(|(name, _)| name)
                    .collect::<Vec<_>>(),
                ["Lecture", "Portfolio", "Overkill", "Bot"]
            );
            let mut sent = Vec::new();
            for _ in 0..200 {
                let requests = api.received_requests().await.unwrap_or_default();
                sent = requests
                    .iter()
                    .filter(|request| request.url.path().ends_with("/move"))
                    .map(|request| request.body_json::<Value>().unwrap_or(Value::Null))
                    .collect();
                if !sent.is_empty() {
                    break;
                }
                glib::timeout_future(Duration::from_millis(10)).await;
            }
            assert_eq!(sent, [json!({ "position": 2 })]);
        });
    }

    #[gtk::test]
    fn without_a_project_the_page_invites_to_create_one() {
        let api = prepare(async {
            let api = server().await;
            for route in ["/v1/projects", "/v1/statuses", "/v1/stacks"] {
                Mock::given(method("GET"))
                    .and(path(route))
                    .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
                    .mount(&api)
                    .await;
            }
            api
        });
        on_gtk_loop(async {
            let (page, _) = page(&api).await;
            let imp = page.imp();
            assert_eq!(imp.stack.visible_child_name().as_deref(), Some("empty"));
            assert!(!imp.views.is_visible() && !imp.finished_button.is_visible());
        });
    }
}
