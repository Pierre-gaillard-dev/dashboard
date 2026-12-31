use std::cell::{Cell, OnceCell, RefCell};

use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk, pango};

use super::Command;
use super::recent::Recents;
use super::search::{
    self, Action, Context, Dot, Item, Kind, Line, Mark, Preview, Results, Sign, Source, Text,
    Unread,
};
use crate::dates;
use crate::models::Project;
use crate::services::board::LoadState;
use crate::services::projects::Projects;
use crate::ui;

/// La fenêtre : 900 × 590 px, à 96 px du haut.
const WIDTH: i32 = 900;
const HEIGHT: i32 = 590;
const TOP: i32 = 96;
/// Ce qui reste autour d'elle dans une fenêtre trop petite.
const MARGIN: i32 = 24;
const LIST_WIDTH: i32 = 372;

/// Ce que fait le choix d'un résultat.
type Run = Box<dyn Fn(Command)>;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/palette.ui")]
pub struct Palette {
    #[template_child]
    sheet: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) field: TemplateChild<gtk::Text>,
    #[template_child]
    found_ink: TemplateChild<gtk::Box>,
    #[template_child]
    list_width: TemplateChild<adw::Clamp>,
    #[template_child]
    list_scroll: TemplateChild<gtk::ScrolledWindow>,
    #[template_child]
    list: TemplateChild<gtk::Box>,
    #[template_child]
    pane: TemplateChild<gtk::ScrolledWindow>,
    #[template_child]
    preview: TemplateChild<gtk::Box>,

    projects: OnceCell<Projects>,
    recents: OnceCell<Recents>,
    run: RefCell<Option<Run>>,
    /// Le projet en cours affiché derrière la palette.
    project: RefCell<Option<String>>,
    context: RefCell<Context>,
    results: RefCell<Results>,
    /// Une ligne par résultat, dans l'ordre où ils se parcourent.
    rows: RefCell<Vec<gtk::Box>>,
    chosen: Cell<usize>,
    /// « Voir les N tickets » a été choisi pour cette saisie.
    unfolded: Cell<bool>,
    /// Ce qui avait le focus avant l'ouverture.
    before: glib::WeakRef<gtk::Widget>,
}

#[glib::object_subclass]
impl ObjectSubclass for Palette {
    const NAME: &'static str = "OverkillPalette";
    type Type = super::Palette;
    type ParentType = gtk::Widget;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("palette");
        klass.install_action("palette.close", None, |palette, _, _| {
            palette.imp().close();
        });
        // Choisit un résultat sans clavier, pour une capture d'écran.
        #[cfg(debug_assertions)]
        klass.install_action(
            "palette.move",
            Some(glib::VariantTy::STRING),
            |palette, _, steps| {
                let steps = steps
                    .and_then(|steps| steps.get::<String>())
                    .and_then(|steps| steps.parse::<i32>().ok());
                if let Some(steps) = steps {
                    palette.imp().step(steps);
                }
            },
        );
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for Palette {
    fn constructed(&self) {
        self.parent_constructed();
        self.field.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                // Une autre saisie : ses tickets se replient, le premier
                // résultat est choisi.
                imp.unfolded.set(false);
                imp.chosen.set(0);
                imp.refresh();
                imp.list_scroll.vadjustment().set_value(0.0);
            }
        ));

        // Le focus reste dans le champ : les flèches parcourent la liste.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, modifiers| imp.key_pressed(key, modifiers)
        ));
        self.field.add_controller(keys);

        // Un clic à côté de la fenêtre la ferme.
        let click = gtk::GestureClick::new();
        click.connect_released(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_, _, x, y| {
                if imp.outside(x, y) {
                    imp.close();
                }
            }
        ));
        self.obj().add_controller(click);
    }

    fn dispose(&self) {
        self.dispose_template();
    }
}

impl WidgetImpl for Palette {
    fn request_mode(&self) -> gtk::SizeRequestMode {
        gtk::SizeRequestMode::ConstantSize
    }

    fn measure(&self, _orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
        // Le voile prend la place de la fenêtre de l'app, sans rien demander.
        (0, 0, -1, -1)
    }

    fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
        let (narrowest, _, _, _) = self.sheet.measure(gtk::Orientation::Horizontal, -1);
        let sheet_width = WIDTH.min(width - 2 * MARGIN).max(narrowest);
        let (shortest, natural, _, _) = self.sheet.measure(gtk::Orientation::Vertical, sheet_width);
        // Avec un aperçu, la hauteur ne dépend pas des résultats.
        let wanted = if self.pane.get_visible() {
            HEIGHT
        } else {
            natural
        };
        let sheet_height = wanted.min(height - TOP - MARGIN).max(shortest);
        let left = (width - sheet_width) / 2;
        let offset = graphene::Point::new(left as f32, TOP as f32);
        self.sheet.allocate(
            sheet_width,
            sheet_height,
            -1,
            Some(gsk::Transform::new().translate(&offset)),
        );
    }
}

impl Palette {
    pub(super) fn setup(&self, projects: &Projects, recents: &Recents) {
        self.projects
            .set(projects.clone())
            .expect("la palette n'est configurée qu'une fois");
        if self.recents.set(recents.clone()).is_err() {
            panic!("la palette n'est configurée qu'une fois");
        }
        // Ce qui est lu pendant qu'elle est ouverte s'y ajoute.
        let follow = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_: &Projects| {
                if imp.obj().get_visible() {
                    imp.refresh();
                }
            }
        );
        projects.connect_changed(follow.clone());
        projects.connect_state_notify(follow.clone());
        projects.connect_summary_notify(follow);
    }

    pub(super) fn connect_run(&self, run: Run) {
        self.run.replace(Some(run));
    }

    /// Ouvre la palette sur `text`. Un ticket se crée dans `project`, le
    /// projet en cours affiché.
    pub(super) fn open(&self, project: Option<&str>, text: &str) {
        let obj = self.obj();
        if !obj.get_visible() {
            let focused = obj.root().and_then(|root| root.focus());
            self.before.set(focused.as_ref());
        }
        self.project.replace(project.map(str::to_owned));
        self.unfolded.set(false);
        self.chosen.set(0);
        self.field.set_text(text);
        self.field.set_position(-1);
        self.refresh();
        self.list_scroll.vadjustment().set_value(0.0);
        obj.set_visible(true);
        // Le texte de départ reste tel quel : la saisie le prolonge.
        if obj.root().is_some() {
            self.field.grab_focus_without_selecting();
        }
    }

    pub(super) fn close(&self) {
        let obj = self.obj();
        if !obj.get_visible() {
            return;
        }
        obj.set_visible(false);
        // Le focus retourne où il était.
        if let Some(before) = self.before.upgrade().filter(|before| before.is_mapped()) {
            before.grab_focus();
        }
        self.before.set(None);
    }

    fn key_pressed(&self, key: gdk::Key, modifiers: gdk::ModifierType) -> glib::Propagation {
        let control = modifiers.contains(gdk::ModifierType::CONTROL_MASK);
        match key {
            gdk::Key::Up | gdk::Key::KP_Up => self.step(-1),
            gdk::Key::Down | gdk::Key::KP_Down => self.step(1),
            gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::ISO_Enter => self.run_chosen(),
            gdk::Key::Escape => self.close(),
            // Ctrl K referme ce qu'il a ouvert.
            gdk::Key::k | gdk::Key::K if control => self.close(),
            // Le focus ne quitte pas le champ.
            gdk::Key::Tab | gdk::Key::ISO_Left_Tab => {}
            _ => return glib::Propagation::Proceed,
        }
        glib::Propagation::Stop
    }

    /// Le point visé est à côté de la fenêtre : sur le voile.
    fn outside(&self, x: f64, y: f64) -> bool {
        let mut under = self.obj().pick(x, y, gtk::PickFlags::DEFAULT);
        while let Some(current) = under {
            if current == *self.sheet.upcast_ref::<gtk::Widget>() {
                return false;
            }
            under = current.parent();
        }
        true
    }

    /* ───────────── Recherche ───────────── */

    fn read_context(&self) -> Context {
        let (Some(projects), Some(recents)) = (self.projects.get(), self.recents.get()) else {
            return Context::default();
        };
        let today = dates::today();
        let sources = projects
            .list()
            .iter::<Project>()
            .flatten()
            .map(|project| {
                let span = project.span();
                Source {
                    id: project.id(),
                    name: project.name(),
                    color: project.color(),
                    finished: project.finished(today),
                    presentation: span.presentation,
                    stacks: span.stacks,
                    tickets: projects.tickets_of(&project.id()),
                }
            })
            .collect();
        let unread = match (projects.state(), projects.summary()) {
            (_, LoadState::Ready) => Unread::No,
            (LoadState::Failed, _) | (_, LoadState::Failed) => Unread::Failed,
            _ => Unread::Loading,
        };
        Context {
            projects: sources,
            project: self.project.borrow().clone(),
            dark: adw::StyleManager::default().is_dark(),
            recent: recents.list(),
            unread,
            today,
        }
    }

    /// Cherche la saisie et redessine la liste. Le résultat choisi garde sa
    /// place.
    fn refresh(&self) {
        let context = self.read_context();
        let results = search::search(&context, &self.field.text(), self.unfolded.get());
        self.context.replace(context);
        self.results.replace(results);
        self.fill();
    }

    fn fill(&self) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
        let results = self.results.borrow();
        let mut rows = Vec::new();
        if let Some(none) = &results.none {
            self.list.append(&told(none, "none"));
        }
        for group in &results.groups {
            if !group.title.is_empty() {
                self.list.append(&told(group.title, "group-title"));
            }
            for line in &group.lines {
                let row = self.row(rows.len(), line);
                self.list.append(&row);
                rows.push(row);
            }
        }
        if results.unread != Unread::No {
            // Les tickets lus ont déjà leur titre.
            if !results.groups.iter().any(|group| group.title == "Tickets") {
                self.list.append(&told("Tickets", "group-title"));
            }
            match results.unread {
                Unread::Failed => self.list.append(&self.unreachable()),
                _ => self.list.append(&waiting()),
            }
        }
        self.chosen
            .set(self.chosen.get().min(rows.len().saturating_sub(1)));
        self.rows.replace(rows);
        drop(results);
        self.mark_chosen();
        self.show_preview();
    }

    /// La ligne d'un résultat. La survoler le choisit, un clic l'ouvre.
    fn row(&self, index: usize, line: &Line) -> gtk::Box {
        let row = gtk::Box::builder()
            .accessible_role(gtk::AccessibleRole::ListItem)
            .build();
        row.add_css_class("result");
        row.append(&sign(&line.sign, 18));

        let title = gtk::Label::builder()
            .label(&line.title)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        title.add_css_class("title");
        if let Some((start, end)) = line.found {
            title.set_attributes(Some(&self.found_marks(&line.title, start, end)));
        }
        row.append(&title);

        let mut told = line.title.clone();
        match &line.mark {
            Mark::None => {}
            Mark::Doing => {
                let badge = gtk::Label::builder()
                    .label("En cours")
                    .valign(gtk::Align::Center)
                    .build();
                badge.add_css_class("doing");
                row.append(&badge);
                told.push_str(", en cours");
            }
            Mark::Text(text) => {
                let detail = gtk::Label::new(Some(text));
                detail.add_css_class("detail");
                row.append(&detail);
                told.push_str(&format!(", {text}"));
            }
            Mark::Keys(keys) => row.append(&ui::keys(keys)),
        }
        row.update_property(&[gtk::accessible::Property::Label(&told)]);

        let motion = gtk::EventControllerMotion::new();
        motion.connect_motion(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_, _, _| imp.choose(index)
        ));
        row.add_controller(motion);
        let click = gtk::GestureClick::new();
        click.connect_released(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |click, _, _, _| {
                click.set_state(gtk::EventSequenceState::Claimed);
                imp.choose(index);
                imp.run_chosen();
            }
        ));
        row.add_controller(click);
        row
    }

    /// La part trouvée d'un titre : en gras, de la couleur d'accent.
    fn found_marks(&self, title: &str, start: usize, end: usize) -> pango::AttrList {
        let byte = |at: usize| {
            title
                .char_indices()
                .nth(at)
                .map_or(title.len(), |(byte, _)| byte) as u32
        };
        let (start, end) = (byte(start), byte(end));
        let marks = pango::AttrList::new();
        let mut weight = pango::AttrInt::new_weight(pango::Weight::Bold);
        weight.set_start_index(start);
        weight.set_end_index(end);
        marks.insert(weight);
        let ink = self.found_ink.color();
        let part = |value: f32| (value.clamp(0.0, 1.0) * 65535.0) as u16;
        let mut color =
            pango::AttrColor::new_foreground(part(ink.red()), part(ink.green()), part(ink.blue()));
        color.set_start_index(start);
        color.set_end_index(end);
        marks.insert(color);
        marks
    }

    /// « Tickets non lus, serveur injoignable », et de quoi réessayer.
    fn unreachable(&self) -> gtk::Box {
        let row = gtk::Box::builder()
            .accessible_role(gtk::AccessibleRole::Status)
            .build();
        row.add_css_class("unread");
        let text = gtk::Label::builder()
            .label("Tickets non lus, serveur injoignable")
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        row.append(&text);
        let retry = gtk::Button::builder()
            .icon_name("ph-arrow-clockwise-symbolic")
            .tooltip_text("Réessayer")
            .valign(gtk::Align::Center)
            .can_focus(false)
            .build();
        retry.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.reread()
        ));
        row.append(&retry);
        row
    }

    pub(super) fn reread(&self) {
        if let Some(projects) = self.projects.get().cloned() {
            glib::spawn_future_local(async move { projects.load().await });
        }
    }

    /* ───────────── Choix ───────────── */

    fn choose(&self, index: usize) {
        if index == self.chosen.get() || index >= self.rows.borrow().len() {
            return;
        }
        self.chosen.set(index);
        self.mark_chosen();
        self.show_preview();
    }

    /// Passe au résultat suivant ou précédent. Au bout de la liste, le tour
    /// recommence.
    pub(super) fn step(&self, steps: i32) {
        let count = self.rows.borrow().len() as i32;
        if count == 0 {
            return;
        }
        let next = (self.chosen.get() as i32 + steps).rem_euclid(count) as usize;
        self.choose(next);
        self.reveal(next);
    }

    fn mark_chosen(&self) {
        let chosen = self.chosen.get();
        for (index, row) in self.rows.borrow().iter().enumerate() {
            if index == chosen {
                row.add_css_class("chosen");
            } else {
                row.remove_css_class("chosen");
            }
            row.update_state(&[gtk::accessible::State::Selected(Some(index == chosen))]);
        }
    }

    /// Fait défiler la liste jusqu'à la ligne, avec le titre de son groupe.
    fn reveal(&self, index: usize) {
        let rows = self.rows.borrow();
        let Some(bounds) = rows
            .get(index)
            .and_then(|row| row.compute_bounds(&*self.list))
        else {
            return;
        };
        let (top, height) = (f64::from(bounds.y()), f64::from(bounds.height()));
        let scroll = self.list_scroll.vadjustment();
        let (value, page) = (scroll.value(), scroll.page_size());
        if top < value + 30.0 {
            scroll.set_value((top - 34.0).max(0.0));
        } else if top + height > value + page {
            scroll.set_value(top + height - page + 8.0);
        }
    }

    /// Ouvre le résultat choisi.
    pub(super) fn run_chosen(&self) {
        let line = self
            .results
            .borrow()
            .lines()
            .nth(self.chosen.get())
            .cloned();
        let Some(line) = line else {
            return;
        };
        let command = match line.kind {
            // Les tickets se déplient sur place : le premier de ceux qui
            // étaient cachés prend la ligne.
            Kind::More => {
                self.unfolded.set(true);
                self.refresh();
                return;
            }
            Kind::Ticket {
                project, ticket, ..
            } => Command::OpenTicket {
                project,
                ticket: ticket.id,
            },
            Kind::Project(id) => Command::OpenProject(id),
            Kind::Create { project, title } => Command::CreateTicket { project, title },
            Kind::Action(Action::NewTicket) => Command::NewTicket,
            Kind::Action(Action::NewProject) => Command::NewProject,
            Kind::Action(Action::GoHome) => Command::GoHome,
            Kind::Action(Action::GoProjects) => Command::GoProjects,
            Kind::Action(Action::SwitchTheme) => Command::SwitchTheme {
                dark: !self.context.borrow().dark,
            },
        };
        // Fermée d'abord : ce qui s'ouvre prend le focus après elle.
        self.close();
        if let Some(run) = &*self.run.borrow() {
            run(command);
        }
    }

    /* ───────────── Aperçu ───────────── */

    fn show_preview(&self) {
        while let Some(child) = self.preview.first_child() {
            self.preview.remove(&child);
        }
        let preview = {
            let results = self.results.borrow();
            results
                .lines()
                .nth(self.chosen.get())
                .and_then(|line| search::preview(&self.context.borrow(), &results, line))
        };
        // Sans aperçu, la fenêtre se réduit à ses lignes.
        let shown = preview.is_some();
        let (narrowest, widest) = if shown {
            (LIST_WIDTH, LIST_WIDTH)
        } else {
            (-1, i32::MAX)
        };
        self.pane.set_visible(shown);
        self.list_width.set_width_request(narrowest);
        self.list_width.set_maximum_size(widest);
        self.list_width.set_tightening_threshold(widest);
        self.list_width.set_hexpand(!shown);
        self.list_scroll.set_propagate_natural_height(!shown);
        self.obj().queue_allocate();
        let Some(preview) = preview else {
            return;
        };
        for part in parts(&preview) {
            self.preview.append(&part);
        }
        self.pane.vadjustment().set_value(0.0);
    }
}

/// Un texte de la liste : le titre d'un groupe, « Aucun résultat ».
fn told(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .build();
    label.add_css_class(class);
    label
}

/// Une planète de la couleur d'un projet. Sa taille vient de la feuille de
/// style, selon l'endroit.
fn planet(color: &str) -> gtk::Box {
    let planet = gtk::Box::builder()
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    planet.add_css_class("planet");
    ui::tint(&planet, "planet", color);
    planet
}

/// Le dessin à gauche d'une ligne : une icône de `size` px, ou une planète.
fn sign(sign: &Sign, size: i32) -> gtk::Widget {
    let icon = |name: &str| {
        let image = gtk::Image::builder()
            .icon_name(name)
            .pixel_size(size)
            .valign(gtk::Align::Center)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        image.add_css_class("sign");
        image
    };
    match sign {
        Sign::Planet(color) => planet(color).upcast(),
        Sign::Open => icon("ph-circle-symbolic").upcast(),
        Sign::Done => {
            let done = icon("ph-check-circle-symbolic");
            done.add_css_class("done");
            done.upcast()
        }
        Sign::Icon(name) => icon(name).upcast(),
    }
}

/// Trois lignes grises : des tickets ne sont pas encore lus.
fn waiting() -> ui::Skeleton {
    let lines = [0.58, 0.44, 0.66].map(|share| {
        let line = ui::skeleton::row(12, [ui::skeleton::disc(18), ui::skeleton::part(share, 10)]);
        line.add_css_class("waiting-line");
        line
    });
    let skeleton = ui::Skeleton::default();
    skeleton.fill(&ui::skeleton::column(0, lines));
    skeleton
}

/// Les parties d'un aperçu, de haut en bas.
fn parts(preview: &Preview) -> Vec<gtk::Widget> {
    let mut parts: Vec<gtk::Widget> = Vec::new();

    let head = gtk::Box::default();
    head.add_css_class("preview-head");
    if let Some(color) = &preview.planet {
        head.append(&planet(color));
    }
    let title = gtk::Label::builder()
        .label(&preview.title)
        .xalign(0.0)
        .wrap(true)
        .wrap_mode(pango::WrapMode::WordChar)
        .hexpand(true)
        .build();
    title.add_css_class("preview-title");
    title.set_accessible_role(gtk::AccessibleRole::Heading);
    head.append(&title);
    parts.push(head.upcast());

    if !preview.metas.is_empty() {
        let metas = adw::WrapBox::builder()
            .child_spacing(16)
            .line_spacing(6)
            .build();
        metas.add_css_class("metas");
        for meta in &preview.metas {
            let item = gtk::Box::default();
            item.add_css_class("meta");
            match &meta.dot {
                Dot::None => {}
                Dot::Planet(color) => item.append(&planet(color)),
                Dot::Feature(color) => item.append(&ui::dot(color, 8)),
            }
            item.append(&gtk::Label::new(Some(&meta.text)));
            metas.append(&item);
        }
        parts.push(metas.upcast());
    }

    match &preview.text {
        Some(Text::Markdown(text)) => {
            let body: ui::Markdown = glib::Object::new();
            body.show(text);
            parts.push(body.upcast());
        }
        Some(Text::Plain(text)) => {
            let body = gtk::Label::builder()
                .label(text)
                .xalign(0.0)
                .wrap(true)
                .wrap_mode(pango::WrapMode::WordChar)
                .build();
            body.add_css_class("preview-text");
            parts.push(body.upcast());
        }
        None => {}
    }

    if !preview.keys.is_empty() {
        let shortcut = gtk::Box::default();
        shortcut.add_css_class("shortcut");
        shortcut.append(&gtk::Label::new(Some("Raccourci")));
        shortcut.append(&ui::keys(preview.keys));
        parts.push(shortcut.upcast());
    }

    if let Some(night) = preview.theme {
        parts.push(theme(night).upcast());
    }

    if !preview.stacks.is_empty() {
        let stacks = gtk::Label::builder()
            .label(&preview.stacks)
            .xalign(0.0)
            .wrap(true)
            .build();
        stacks.add_css_class("stacks");
        parts.push(stacks.upcast());
    }

    if !preview.list.is_empty() {
        let items = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .build();
        items.add_css_class("items");
        if !preview.list_title.is_empty() {
            let title = told(&preview.list_title, "list-title");
            title.set_accessible_role(gtk::AccessibleRole::Heading);
            items.append(&title);
        }
        for item in &preview.list {
            items.append(&self::item(item));
        }
        parts.push(items.upcast());
    }
    parts
}

/// Une ligne de la liste d'un aperçu.
fn item(item: &Item) -> gtk::Box {
    let row = gtk::Box::default();
    row.add_css_class("item");
    if item.strong {
        row.add_css_class("strong");
    }
    if item.muted {
        row.add_css_class("muted");
    }
    row.append(&sign(&item.sign, 16));
    let text = gtk::Label::builder()
        .label(&item.text)
        .xalign(0.0)
        .hexpand(true)
        .ellipsize(pango::EllipsizeMode::End)
        .build();
    text.add_css_class("text");
    row.append(&text);
    if !item.detail.is_empty() {
        let detail = gtk::Label::new(Some(&item.detail));
        detail.add_css_class("detail");
        row.append(&detail);
    }
    row
}

/// La vignette de l'app dans un thème : sa barre latérale et une page.
fn theme(night: bool) -> gtk::Box {
    let bar = |width: i32, height: i32, class: &str| {
        let bar = gtk::Box::builder()
            .width_request(width)
            .height_request(height)
            .halign(gtk::Align::Start)
            .valign(gtk::Align::Center)
            .build();
        bar.add_css_class("bar");
        if !class.is_empty() {
            bar.add_css_class(class);
        }
        bar
    };
    let glass = |class: &str| {
        let glass = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .build();
        glass.add_css_class("glass");
        glass.add_css_class(class);
        glass
    };

    let side = glass("side");
    side.append(&bar(44, 7, "title"));
    side.append(&bar(74, 14, ""));
    side.append(&bar(43, 6, ""));
    side.append(&bar(34, 6, ""));

    let main = glass("main");
    main.set_hexpand(true);
    let head = gtk::Box::default();
    head.append(&planet("blue"));
    head.append(&bar(120, 9, "title"));
    head.append(&gtk::Box::builder().hexpand(true).build());
    head.append(&bar(52, 16, "pill"));
    main.append(&head);
    for width in [279, 235, 254, 165] {
        main.append(&bar(width, 6, ""));
    }

    let thumbnail = gtk::Box::builder()
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    thumbnail.add_css_class("theme");
    thumbnail.add_css_class(if night { "night" } else { "light" });
    thumbnail.append(&side);
    thumbnail.append(&main);
    thumbnail
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;
    use std::time::Duration;

    use serde_json::{Value, json};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::super::search::Recent;
    use super::*;
    use crate::services::board::tests::{
        DOING, DONE, KANBAN, PROJECT, TODO, id, labels, statuses, ticket,
    };
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const PORTFOLIO: &str = "00000000-0000-4000-8000-0000000000d1";
    const OLD: &str = "00000000-0000-4000-8000-0000000000d3";

    fn project(id: &str, name: &str, position: u32, ended: Option<&str>) -> Value {
        let color = ["purple", "blue", "grey"][position as usize % 3];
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
            "endDate": ended,
            "stackIds": [],
            "translations": [
                { "languageCode": "fr", "slug": "page", "title": name, "metaTitle": null,
                  "metaDescription": "Sa présentation." },
            ],
            "createdAt": "2026-01-01T00:00:00.000Z",
            "updatedAt": "2026-01-01T00:00:00.000Z",
        })
    }

    async fn mount(api: &MockServer, route: String, body: Value) {
        Mock::given(method("GET"))
            .and(path(route))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(api)
            .await;
    }

    /// Les tickets du dashboard : deux en cours, dont un avec deux
    /// sous-tickets, deux à faire, un terminé et un archivé.
    fn dashboard() -> Value {
        json!([
            ticket(
                1,
                "Éditeur de diagrammes",
                DOING,
                0,
                json!({ "labelIds": [KANBAN], "body": "Les **tables** d'abord." })
            ),
            ticket(2, "Lire le DBML", DONE, 0, json!({ "parentId": id(1) })),
            ticket(
                3,
                "Dessiner les tables",
                TODO,
                1,
                json!({ "parentId": id(1) })
            ),
            ticket(4, "Brancher la palette", DOING, 1, json!({})),
            ticket(5, "Diagramme de séquence", TODO, 0, json!({})),
            ticket(6, "Export du portfolio", TODO, 1, json!({})),
            ticket(
                7,
                "Diagramme d'architecture",
                DONE,
                0,
                json!({ "endDate": "2026-11-12T10:00:00.000Z" })
            ),
            ticket(
                8,
                "Diagrammes en ASCII",
                TODO,
                2,
                json!({ "isArchived": true })
            ),
        ])
    }

    /// Le serveur, sans les tickets du dashboard.
    async fn bare_server() -> MockServer {
        let api = server().await;
        mount(&api, "/v1/statuses".to_owned(), statuses()).await;
        mount(&api, "/v1/stacks".to_owned(), json!([])).await;
        mount(
            &api,
            "/v1/projects".to_owned(),
            json!([
                project(PROJECT, "Dashboard Overkill", 0, None),
                project(PORTFOLIO, "Portfolio", 1, None),
                project(OLD, "Ancien site", 2, Some("2026-01-15")),
            ]),
        )
        .await;
        mount(
            &api,
            format!("/v1/projects/{PORTFOLIO}/tickets"),
            json!([ticket(9, "Image des projets", DOING, 0, json!({}))]),
        )
        .await;
        mount(&api, format!("/v1/projects/{OLD}/tickets"), json!([])).await;
        mount(&api, format!("/v1/projects/{PROJECT}/labels"), labels()).await;
        for project in [PORTFOLIO, OLD] {
            mount(&api, format!("/v1/projects/{project}/labels"), json!([])).await;
        }
        api
    }

    async fn palette_server() -> MockServer {
        let api = bare_server().await;
        mount(&api, format!("/v1/projects/{PROJECT}/tickets"), dashboard()).await;
        api
    }

    type Commands = Rc<RefCell<Vec<Command>>>;

    /// La palette, ses projets lus, et ce qu'elle demande à la fenêtre.
    async fn palette(api: &MockServer) -> (super::super::Palette, Projects, Recents, Commands) {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let projects = Projects::new(&session);
        let recents = Recents::in_memory();
        let palette: super::super::Palette = glib::Object::new();
        palette.setup(&projects, &recents);
        let commands = Commands::default();
        palette.connect_run({
            let commands = commands.clone();
            move |command| commands.borrow_mut().push(command)
        });
        projects.load().await;
        (palette, projects, recents, commands)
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

    /// Le titre des résultats, dans l'ordre.
    fn titles(palette: &super::super::Palette) -> Vec<String> {
        let rows = palette.imp().rows.borrow();
        rows.iter().map(|row| texts(row)[0].clone()).collect()
    }

    /// Le titre du résultat choisi.
    fn chosen(palette: &super::super::Palette) -> String {
        let rows = palette.imp().rows.borrow();
        let chosen: Vec<&gtk::Box> = rows
            .iter()
            .filter(|row| row.has_css_class("chosen"))
            .collect();
        assert_eq!(chosen.len(), 1, "un seul résultat est choisi");
        texts(chosen[0])[0].clone()
    }

    fn press(palette: &super::super::Palette, key: gdk::Key) {
        let _ = palette.imp().key_pressed(key, gdk::ModifierType::empty());
    }

    fn type_text(palette: &super::super::Palette, text: &str) {
        palette.imp().field.set_text(text);
    }

    #[gtk::test]
    fn before_typing_recent_openings_then_actions() {
        let api = prepare(palette_server());
        on_gtk_loop(async {
            let (palette, _projects, recents, _) = palette(&api).await;
            recents.record(Recent::Project(PORTFOLIO.to_owned()));
            recents.record(Recent::Ticket {
                project: PROJECT.to_owned(),
                ticket: id(4),
            });
            assert!(!palette.is_open());
            palette.open(Some(PROJECT), "");
            assert!(palette.is_open());

            let imp = palette.imp();
            assert_eq!(
                texts(&*imp.list),
                [
                    "Ouverts récemment",
                    "Brancher la palette",
                    "En cours",
                    "Portfolio",
                    "1 en cours",
                    "Actions",
                    "Nouveau ticket",
                    "N",
                    "Nouveau projet",
                    "Aller à l'accueil",
                    "Aller aux projets",
                    "Passer en nuit spatiale",
                ]
            );
            // Le premier résultat est choisi, et son aperçu montré.
            assert_eq!(chosen(&palette), "Brancher la palette");
            assert!(imp.pane.get_visible());
            assert_eq!(
                texts(&*imp.preview),
                ["Brancher la palette", "Dashboard Overkill", "En cours"]
            );
        });
    }

    #[gtk::test]
    fn typing_finds_tickets_and_projects_and_previews_the_chosen_one() {
        let api = prepare(palette_server());
        on_gtk_loop(async {
            let (palette, ..) = palette(&api).await;
            palette.open(None, "");
            type_text(&palette, "DIAG");
            let imp = palette.imp();
            assert_eq!(
                texts(&*imp.list),
                [
                    "Tickets",
                    "Diagramme de séquence",
                    "Éditeur de diagrammes",
                    "En cours",
                    "Diagramme d'architecture",
                    "Terminé",
                    "Diagrammes en ASCII",
                    "Archivé",
                ]
            );
            // La part trouvée du titre est mise en avant.
            let first = imp.rows.borrow()[0].clone();
            let title = first
                .first_child()
                .and_then(|sign| sign.next_sibling())
                .and_downcast::<gtk::Label>()
                .expect("le titre d'un résultat");
            assert!(title.attributes().is_some());

            press(&palette, gdk::Key::Down);
            assert_eq!(chosen(&palette), "Éditeur de diagrammes");
            assert_eq!(
                texts(&*imp.preview),
                [
                    "Éditeur de diagrammes",
                    "Dashboard Overkill",
                    "En cours",
                    "Kanban",
                    // La description est lue comme du Markdown.
                    "Les <span weight=\"600\">tables</span> d&apos;abord.",
                    "Sous-tickets",
                    "Dessiner les tables",
                    "Lire le DBML",
                ]
            );

            // Un projet : ses compteurs, sa présentation, ses tickets en cours.
            type_text(&palette, "portfolio");
            assert_eq!(titles(&palette), ["Portfolio", "Export du portfolio"]);
            assert_eq!(
                texts(&*imp.preview),
                [
                    "Portfolio",
                    "1 en cours",
                    "0 à faire",
                    "0 terminé",
                    "Sa présentation.",
                    "En cours",
                    "Image des projets",
                ]
            );
        });
    }

    #[gtk::test]
    fn the_arrows_walk_the_list_and_wrap_around() {
        let api = prepare(palette_server());
        on_gtk_loop(async {
            let (palette, ..) = palette(&api).await;
            palette.open(None, "");
            // Hors d'un projet : pas de « Nouveau ticket ».
            assert_eq!(
                titles(&palette),
                [
                    "Nouveau projet",
                    "Aller à l'accueil",
                    "Aller aux projets",
                    "Passer en nuit spatiale"
                ]
            );
            assert_eq!(chosen(&palette), "Nouveau projet");
            press(&palette, gdk::Key::Up);
            assert_eq!(chosen(&palette), "Passer en nuit spatiale");
            press(&palette, gdk::Key::Down);
            assert_eq!(chosen(&palette), "Nouveau projet");
            press(&palette, gdk::Key::Down);
            assert_eq!(chosen(&palette), "Aller à l'accueil");
            // Une autre saisie revient au premier résultat.
            type_text(&palette, "aller");
            assert_eq!(chosen(&palette), "Aller à l'accueil");
            // Tab ne sort pas du champ.
            let stopped = palette
                .imp()
                .key_pressed(gdk::Key::Tab, gdk::ModifierType::empty());
            assert_eq!(stopped, glib::Propagation::Stop);
            let typed = palette
                .imp()
                .key_pressed(gdk::Key::a, gdk::ModifierType::empty());
            assert_eq!(typed, glib::Propagation::Proceed);
        });
    }

    #[gtk::test]
    fn enter_closes_the_palette_and_asks_for_the_chosen_result() {
        let api = prepare(palette_server());
        on_gtk_loop(async {
            let (palette, _, _, commands) = palette(&api).await;
            let run = |text: &str| {
                palette.open(Some(PROJECT), text);
                press(&palette, gdk::Key::Return);
                assert!(!palette.is_open());
                commands.borrow_mut().pop().expect("une demande")
            };
            assert_eq!(
                run("palette"),
                Command::OpenTicket {
                    project: PROJECT.to_owned(),
                    ticket: id(4)
                }
            );
            // Un sous-ticket s'ouvre par son propre identifiant.
            assert_eq!(
                run("dbml"),
                Command::OpenTicket {
                    project: PROJECT.to_owned(),
                    ticket: id(2)
                }
            );
            assert_eq!(run("ancien"), Command::OpenProject(OLD.to_owned()));
            assert_eq!(run("nouveau ticket"), Command::NewTicket);
            assert_eq!(run("nouveau projet"), Command::NewProject);
            assert_eq!(run("accueil"), Command::GoHome);
            assert_eq!(run("aller aux"), Command::GoProjects);
            assert_eq!(run("nuit"), Command::SwitchTheme { dark: true });
            assert!(commands.borrow().is_empty());

            // Échap ferme sans rien demander, et la saisie repart de zéro.
            palette.open(Some(PROJECT), "palette");
            press(&palette, gdk::Key::Escape);
            assert!(!palette.is_open());
            assert!(commands.borrow().is_empty());
            palette.open(Some(PROJECT), "");
            assert_eq!(palette.imp().field.text(), "");
        });
    }

    #[gtk::test]
    fn no_result_offers_to_create_the_ticket_in_the_shown_project() {
        let api = prepare(palette_server());
        on_gtk_loop(async {
            let (palette, _, _, commands) = palette(&api).await;
            palette.open(Some(PROJECT), "sauvegarde nas");
            let imp = palette.imp();
            assert_eq!(
                texts(&*imp.list),
                [
                    "Aucun résultat pour « sauvegarde nas »",
                    "Créer le ticket « sauvegarde nas » dans Dashboard Overkill",
                ]
            );
            // Pas d'aperçu : la fenêtre se réduit à ses lignes.
            assert!(!imp.pane.get_visible());
            press(&palette, gdk::Key::Return);
            assert_eq!(
                *commands.borrow(),
                [Command::CreateTicket {
                    project: PROJECT.to_owned(),
                    title: "sauvegarde nas".to_owned()
                }]
            );

            // Hors d'un projet en cours, le message seul.
            palette.open(None, "sauvegarde nas");
            assert_eq!(
                texts(&*imp.list),
                ["Aucun résultat pour « sauvegarde nas »"]
            );
            press(&palette, gdk::Key::Return);
            assert!(palette.is_open());
            assert_eq!(commands.borrow().len(), 1);
            // L'aperçu revient avec les résultats.
            type_text(&palette, "");
            assert!(imp.pane.get_visible());
        });
    }

    #[gtk::test]
    fn many_tickets_unfold_in_place() {
        let api = prepare(async {
            let api = bare_server().await;
            let tickets: Vec<Value> = (1..=9)
                .map(|n| ticket(n, &format!("Ticket {n}"), TODO, n, json!({})))
                .collect();
            mount(
                &api,
                format!("/v1/projects/{PROJECT}/tickets"),
                json!(tickets),
            )
            .await;
            api
        });
        on_gtk_loop(async {
            let (palette, _, _, commands) = palette(&api).await;
            palette.open(None, "ticket");
            assert_eq!(
                titles(&palette),
                [
                    "Ticket 1",
                    "Ticket 2",
                    "Ticket 3",
                    "Ticket 4",
                    "Voir les 9 tickets"
                ]
            );
            press(&palette, gdk::Key::Up);
            assert_eq!(chosen(&palette), "Voir les 9 tickets");
            assert_eq!(
                texts(&*palette.imp().preview),
                [
                    "9 tickets",
                    "Pas encore affichés",
                    "Ticket 5",
                    "Ticket 6",
                    "Ticket 7",
                    "Ticket 8",
                    "Ticket 9",
                ]
            );
            // Entrée les déplie : le premier qui était caché prend la ligne.
            press(&palette, gdk::Key::Return);
            assert!(palette.is_open());
            assert!(commands.borrow().is_empty());
            assert_eq!(titles(&palette).len(), 9);
            assert_eq!(chosen(&palette), "Ticket 5");
            // Une autre saisie les replie.
            type_text(&palette, "tick");
            assert_eq!(titles(&palette).len(), 5);
        });
    }

    #[gtk::test]
    fn unread_tickets_are_told_and_read_again() {
        let api = prepare(async {
            let api = bare_server().await;
            let route = format!("/v1/projects/{PROJECT}/tickets");
            // Le serveur ne donne pas les tickets du dashboard, puis les donne.
            Mock::given(method("GET"))
                .and(path(route.clone()))
                .respond_with(ResponseTemplate::new(503))
                .up_to_n_times(1)
                .mount(&api)
                .await;
            mount(&api, route, dashboard()).await;
            api
        });
        on_gtk_loop(async {
            let (palette, projects, ..) = palette(&api).await;
            assert_eq!(projects.summary(), LoadState::Failed);
            palette.open(None, "diag");
            let imp = palette.imp();
            assert_eq!(
                texts(&*imp.list),
                ["Tickets", "Tickets non lus, serveur injoignable"]
            );
            assert!(titles(&palette).is_empty());
            // Sans saisie, rien ne manque à dire.
            type_text(&palette, "");
            assert!(!texts(&*imp.list).contains(&"Tickets".to_owned()));

            // « Réessayer » relit : les tickets arrivent dans la liste.
            type_text(&palette, "diag");
            imp.reread();
            until(|| titles(&palette).len() == 4).await;
            assert_eq!(texts(&*imp.list)[0], "Tickets");
            assert_eq!(chosen(&palette), "Diagramme de séquence");
        });
    }

    #[gtk::test]
    fn tickets_being_read_show_grey_lines() {
        let api = prepare(palette_server());
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let projects = Projects::new(&session);
            let palette: super::super::Palette = glib::Object::new();
            palette.setup(&projects, &Recents::in_memory());
            // Rien n'est lu : les actions se cherchent déjà.
            palette.open(None, "diag");
            let imp = palette.imp();
            assert_eq!(texts(&*imp.list), ["Tickets"]);
            let waiting = imp.list.last_child().and_downcast::<ui::Skeleton>();
            assert!(waiting.is_some());
            type_text(&palette, "aller");
            assert_eq!(titles(&palette), ["Aller à l'accueil", "Aller aux projets"]);

            type_text(&palette, "diag");
            projects.load().await;
            assert_eq!(titles(&palette).len(), 4);
            assert!(
                imp.list
                    .last_child()
                    .and_downcast::<ui::Skeleton>()
                    .is_none()
            );
        });
    }
}
