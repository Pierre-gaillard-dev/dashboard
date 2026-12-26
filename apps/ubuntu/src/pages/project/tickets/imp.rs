use std::cell::{OnceCell, RefCell};
use std::collections::HashSet;
use std::time::Duration;

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{gdk, gio, glib, graphene};

use crate::dates;
use crate::models::{Category, Priority, Ticket, TicketData};
use crate::pages::project::ticket_row::{TicketRow, sub_ticket};
use crate::services::board::{Board, LoadState};
use crate::ui::{self, Split};

/// Durée d'affichage d'une confirmation, le temps de l'annuler.
const TOAST_SECONDS: u64 = 6;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/tickets_tab.ui")]
pub struct TicketsTab {
    #[template_child]
    stack: TemplateChild<gtk::Stack>,
    #[template_child]
    doing_section: TemplateChild<gtk::Box>,
    #[template_child]
    doing_count: TemplateChild<gtk::Label>,
    #[template_child]
    doing_list: TemplateChild<gtk::ListBox>,
    #[template_child]
    doing_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    todo_section: TemplateChild<gtk::Box>,
    #[template_child]
    todo_count: TemplateChild<gtk::Label>,
    #[template_child]
    todo_list: TemplateChild<gtk::ListBox>,
    #[template_child]
    todo_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    drop_zone: TemplateChild<gtk::Box>,
    #[template_child]
    detail_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    title_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    title_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    detail_title: TemplateChild<gtk::Label>,
    #[template_child]
    status_button: TemplateChild<gtk::Button>,
    #[template_child]
    status_label: TemplateChild<gtk::Label>,
    #[template_child]
    priority_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    priority_list: TemplateChild<gtk::Box>,
    #[template_child]
    priority_label: TemplateChild<gtk::Label>,
    #[template_child]
    feature_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    feature_list: TemplateChild<gtk::Box>,
    #[template_child]
    feature_box: TemplateChild<gtk::Box>,
    #[template_child]
    started_label: TemplateChild<gtk::Label>,
    #[template_child]
    body_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    body_view: TemplateChild<gtk::TextView>,
    #[template_child]
    body_label: TemplateChild<gtk::Label>,
    #[template_child]
    subs_box: TemplateChild<gtk::Box>,
    #[template_child]
    add_sub: TemplateChild<gtk::Button>,
    #[template_child]
    sub_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    toast: TemplateChild<gtk::Box>,
    #[template_child]
    toast_icon: TemplateChild<gtk::Image>,
    #[template_child]
    toast_label: TemplateChild<gtk::Label>,
    #[template_child]
    toast_undo: TemplateChild<gtk::Button>,

    board: OnceCell<Board>,
    /// Le ticket montré dans le détail.
    selected: RefCell<Option<String>>,
    /// Le ticket que le détail affichait au dernier rafraîchissement : une
    /// modification en cours ne survit pas à un changement de ticket.
    shown: RefCell<Option<String>>,
    /// Les tickets dont les sous-tickets sont dépliés.
    unfolded: RefCell<HashSet<String>>,
    toast_timer: RefCell<Option<glib::SourceId>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TicketsTab {
    const NAME: &'static str = "OverkillTicketsTab";
    type Type = super::TicketsTab;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        Split::ensure_type();
        klass.bind_template();
        klass.set_css_name("tickets-tab");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for TicketsTab {}
impl WidgetImpl for TicketsTab {}
impl BinImpl for TicketsTab {}

/// La section désignée par la cible d'une action : `doing` ou `todo`.
fn section_named(name: &str) -> Category {
    match name {
        "doing" => Category::InProgress,
        _ => Category::Todo,
    }
}

impl TicketsTab {
    fn board(&self) -> &Board {
        self.board
            .get()
            .expect("l'onglet est branché sur un tableau")
    }

    fn list(&self, section: Category) -> &gtk::ListBox {
        match section {
            Category::InProgress => &self.doing_list,
            _ => &self.todo_list,
        }
    }

    fn entry(&self, section: Category) -> &gtk::Entry {
        match section {
            Category::InProgress => &self.doing_entry,
            _ => &self.todo_entry,
        }
    }

    pub(super) fn setup(&self, board: &Board) {
        self.board
            .set(board.clone())
            .expect("l'onglet n'est branché qu'une fois");

        for section in [Category::InProgress, Category::Todo] {
            self.list(section).bind_model(
                Some(board.section(section)),
                glib::clone!(
                    #[weak(rename_to = imp)]
                    self,
                    #[upgrade_or_panic]
                    move |object| imp.row(object).upcast()
                ),
            );
            self.accept_drops(section);
            self.setup_entry(self.entry(section), move |imp, name| {
                imp.create(name, section);
            });
        }
        self.setup_entry(&self.sub_entry, Self::create_sub);
        self.setup_title_entry();
        self.setup_body_view();
        self.accept_finish_drop();
        self.install_actions();

        board.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.refresh()
        ));
        board.connect_state_notify(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.show_state()
        ));
        board.connect_failed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.show_toast("L'action n'a pas abouti", false, false)
        ));
        self.show_state();
        self.refresh();
    }

    pub(super) fn reset(&self) {
        self.selected.replace(None);
        self.shown.replace(None);
        self.unfolded.borrow_mut().clear();
        self.hide_toast();
        for entry in [&*self.doing_entry, &*self.todo_entry, &*self.sub_entry] {
            entry.set_visible(false);
            entry.set_text("");
        }
    }

    fn show_state(&self) {
        let page = match self.board().state() {
            LoadState::Idle | LoadState::Loading => "loading",
            LoadState::Failed => "failed",
            LoadState::Ready => "board",
        };
        self.stack.set_visible_child_name(page);
    }

    /* ───────────── Actions ───────────── */

    fn install_actions(&self) {
        let group = gio::SimpleActionGroup::new();
        // Une action dont la cible est l'identifiant d'un ticket.
        let on_ticket = |name: &str, run: fn(&Self, String)| {
            let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
            action.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, target| {
                    if let Some(id) = target.and_then(|target| target.str()) {
                        run(&imp, id.to_owned());
                    }
                }
            ));
            group.add_action(&action);
        };
        on_ticket("select", |imp, id| imp.select(Some(id)));
        on_ticket("finish", |imp, id| imp.finish(id));
        on_ticket("unfold", |imp, id| imp.toggle_unfolded(&id));
        on_ticket("toggle-sub", |imp, id| {
            let board = imp.board().clone();
            glib::spawn_future_local(async move { board.toggle_sub(&id).await });
        });
        on_ticket("add", |imp, section| {
            imp.start_adding(section_named(&section))
        });

        // Une action sur le ticket sélectionné, ou sans cible.
        let plain = |name: &str, run: fn(&Self)| {
            let action = gio::SimpleAction::new(name, None);
            action.connect_activate(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, _| run(&imp)
            ));
            group.add_action(&action);
        };
        plain("finish-selected", |imp| {
            if let Some(id) = imp.selected.borrow().clone() {
                imp.finish(id);
            }
        });
        plain("archive-selected", Self::archive_selected);
        plain("edit-title", Self::edit_title);
        plain("edit-body", Self::edit_body);
        plain("save-body", Self::save_body);
        plain("cancel-body", |imp| {
            imp.body_stack.set_visible_child_name("read")
        });
        on_ticket("set-priority", |imp, index| {
            let priority = index
                .parse()
                .ok()
                .and_then(|index: usize| Priority::ALL.get(index));
            if let Some(priority) = priority.copied() {
                imp.priority_button.popdown();
                imp.change_selected(move |board, id| async move {
                    board.set_priority(&id, priority).await
                });
            }
        });
        on_ticket("set-feature", |imp, feature| {
            imp.feature_button.popdown();
            imp.change_selected(move |board, id| async move {
                let feature = Some(feature.as_str()).filter(|feature| !feature.is_empty());
                board.set_feature(&id, feature).await
            });
        });
        plain("swap-selected", Self::swap_selected);
        plain("add-sub", |imp| {
            imp.add_sub.set_visible(false);
            imp.sub_entry.set_visible(true);
            imp.sub_entry.grab_focus();
        });
        plain("undo", |imp| {
            imp.hide_toast();
            let board = imp.board().clone();
            glib::spawn_future_local(async move { board.undo().await });
        });
        plain("reload", |imp| {
            let board = imp.board().clone();
            glib::spawn_future_local(async move {
                if let Some(project) = board.project() {
                    board.open(&project).await;
                }
            });
        });
        self.obj().insert_action_group("tickets", Some(&group));
    }

    fn finish(&self, id: String) {
        let board = self.board().clone();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                if board.finish(&id).await {
                    imp.show_toast("Ticket terminé", true, true);
                }
            }
        ));
    }

    fn archive_selected(&self) {
        let Some(id) = self.selected.borrow().clone() else {
            return;
        };
        let board = self.board().clone();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                if board.set_archived(&id, true).await {
                    imp.show_toast("Ticket archivé", true, true);
                }
            }
        ));
    }

    /// Passe le ticket sélectionné de « À faire » à « En cours », ou l'inverse.
    fn swap_selected(&self) {
        let Some(ticket) = self.selected_ticket() else {
            return;
        };
        let wanted = match ticket.category {
            Category::Todo => Category::InProgress,
            _ => Category::Todo,
        };
        let board = self.board().clone();
        glib::spawn_future_local(async move { board.move_to(&ticket.id, wanted, None).await });
    }

    /* ───────────── Modification sur place ───────────── */

    /// Lance une modification du ticket sélectionné.
    fn change_selected<F, Fut>(&self, change: F)
    where
        F: FnOnce(Board, String) -> Fut + 'static,
        Fut: Future<Output = bool> + 'static,
    {
        let Some(id) = self.selected.borrow().clone() else {
            return;
        };
        let board = self.board().clone();
        glib::spawn_future_local(async move { change(board, id).await });
    }

    fn edit_title(&self) {
        let Some(ticket) = self.selected_ticket() else {
            return;
        };
        self.title_entry.set_text(&ticket.name);
        self.title_stack.set_visible_child_name("edit");
        self.title_entry.grab_focus();
    }

    /// Entrée valide le titre, Échap l'annule. Quitter le champ le referme
    /// si rien n'a changé, et le garde ouvert sinon : rien n'est perdu ni
    /// enregistré sans le dire.
    fn setup_title_entry(&self) {
        let entry = &*self.title_entry;
        entry.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |entry| {
                let name = entry.text().trim().to_owned();
                imp.title_stack.set_visible_child_name("read");
                let unchanged = imp
                    .selected_ticket()
                    .is_none_or(|ticket| ticket.name == name);
                if !name.is_empty() && !unchanged {
                    imp.change_selected(
                        move |board, id| async move { board.rename(&id, &name).await },
                    );
                }
            }
        ));

        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    imp.title_stack.set_visible_child_name("read");
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        ));
        entry.add_controller(keys);

        let focus = gtk::EventControllerFocus::new();
        focus.connect_leave(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                let name = imp.title_entry.text();
                let unchanged = imp
                    .selected_ticket()
                    .is_none_or(|ticket| ticket.name == name.trim());
                if unchanged {
                    imp.title_stack.set_visible_child_name("read");
                }
            }
        ));
        entry.add_controller(focus);
    }

    fn edit_body(&self) {
        let Some(ticket) = self.selected_ticket() else {
            return;
        };
        self.body_view
            .buffer()
            .set_text(ticket.body.as_deref().unwrap_or_default());
        self.body_stack.set_visible_child_name("edit");
        self.body_view.grab_focus();
    }

    fn save_body(&self) {
        let buffer = self.body_view.buffer();
        let body = buffer
            .text(&buffer.start_iter(), &buffer.end_iter(), false)
            .trim()
            .to_owned();
        self.body_stack.set_visible_child_name("read");
        let unchanged = self
            .selected_ticket()
            .is_none_or(|ticket| ticket.body.unwrap_or_default() == body);
        if !unchanged {
            self.change_selected(move |board, id| async move { board.set_body(&id, &body).await });
        }
    }

    /// Ctrl Entrée enregistre la description, Échap l'annule.
    fn setup_body_view(&self) {
        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, modifiers| {
                let enter = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter);
                if enter && modifiers.contains(gdk::ModifierType::CONTROL_MASK) {
                    imp.save_body();
                    return glib::Propagation::Stop;
                }
                if key == gdk::Key::Escape {
                    imp.body_stack.set_visible_child_name("read");
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        ));
        self.body_view.add_controller(keys);
    }

    /// Une ligne d'un menu du détail : son contenu, puis une coche si c'est
    /// la valeur du ticket.
    fn menu_row(content: &gtk::Box, current: bool, action: &str, target: &str) -> gtk::Button {
        let check = gtk::Image::from_icon_name("ph-check-symbolic");
        check.set_visible(current);
        content.set_hexpand(true);
        let line = gtk::Box::default();
        line.append(content);
        line.append(&check);
        let row = gtk::Button::builder()
            .child(&line)
            .action_name(action)
            .action_target(&target.to_variant())
            .build();
        row.add_css_class("menu-row");
        row
    }

    fn fill_menus(&self, ticket: &TicketData) {
        clear(&self.priority_list);
        for (index, priority) in Priority::ALL.iter().enumerate() {
            let content = gtk::Box::default();
            content.append(&gtk::Label::new(Some(priority.label())));
            self.priority_list.append(&Self::menu_row(
                &content,
                *priority == ticket.priority,
                "tickets.set-priority",
                &index.to_string(),
            ));
        }

        clear(&self.feature_list);
        let current = ticket.feature.as_ref().map(|feature| feature.id.as_str());
        let none = gtk::Box::default();
        none.append(&gtk::Label::new(Some("Aucune")));
        self.feature_list.append(&Self::menu_row(
            &none,
            current.is_none(),
            "tickets.set-feature",
            "",
        ));
        for feature in self.board().features() {
            let content = gtk::Box::default();
            content.add_css_class("feature");
            content.append(&ui::dot(&feature.color, 8));
            content.append(&gtk::Label::new(Some(&feature.name)));
            self.feature_list.append(&Self::menu_row(
                &content,
                current == Some(feature.id.as_str()),
                "tickets.set-feature",
                &feature.id,
            ));
        }
    }

    /* ───────────── Création ───────────── */

    pub(super) fn start_adding(&self, section: Category) {
        let entry = self.entry(section);
        entry.set_visible(true);
        entry.grab_focus();
    }

    /// Valide une saisie à Entrée, l'abandonne à Échap ou en la quittant vide.
    fn setup_entry(&self, entry: &gtk::Entry, submit: impl Fn(&Self, String) + 'static) {
        let close = glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            entry,
            move || {
                entry.set_text("");
                entry.set_visible(false);
                if entry == *imp.sub_entry {
                    imp.add_sub.set_visible(true);
                }
            }
        );
        entry.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[strong]
            close,
            move |entry| {
                let name = entry.text().trim().to_owned();
                close();
                if !name.is_empty() {
                    submit(&imp, name);
                }
            }
        ));

        let keys = gtk::EventControllerKey::new();
        keys.connect_key_pressed({
            let close = close.clone();
            move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    close();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            }
        });
        entry.add_controller(keys);

        let focus = gtk::EventControllerFocus::new();
        focus.connect_leave(glib::clone!(
            #[weak]
            entry,
            move |_| {
                if entry.text().trim().is_empty() {
                    close();
                }
            }
        ));
        entry.add_controller(focus);
    }

    fn create(&self, name: String, section: Category) {
        let board = self.board().clone();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                if let Some(id) = board.create(&name, section).await {
                    imp.select(Some(id));
                }
            }
        ));
    }

    fn create_sub(&self, name: String) {
        let Some(parent) = self.selected.borrow().clone() else {
            return;
        };
        let board = self.board().clone();
        glib::spawn_future_local(async move { board.create_sub(&parent, &name).await });
    }

    /* ───────────── Liste ───────────── */

    /// La ligne d'un ticket, qu'on peut glisser vers une autre section.
    fn row(&self, object: &glib::Object) -> gtk::ListBoxRow {
        let ticket = object
            .downcast_ref::<Ticket>()
            .expect("la liste ne contient que des tickets");
        let unfolded = self.unfolded.borrow().contains(ticket.id());
        let content = TicketRow::new(ticket, unfolded);
        content.set_selected(self.selected.borrow().as_deref() == Some(ticket.id()));

        let drag = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let id = ticket.id().to_owned();
        drag.connect_prepare(move |_, _, _| Some(gdk::ContentProvider::for_value(&id.to_value())));
        drag.connect_drag_begin(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            content,
            move |drag, _| {
                drag.set_icon(Some(&gtk::WidgetPaintable::new(Some(&content))), 24, 24);
                content.add_css_class("dragging");
                imp.drop_zone.set_visible(true);
            }
        ));
        drag.connect_drag_end(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            content,
            move |_, _, _| {
                content.remove_css_class("dragging");
                imp.drop_zone.set_visible(false);
            }
        ));
        content.add_controller(drag);

        gtk::ListBoxRow::builder()
            .child(&content)
            .activatable(false)
            .focusable(false)
            .build()
    }

    fn rows(&self) -> Vec<TicketRow> {
        let mut rows = Vec::new();
        for list in [&*self.doing_list, &*self.todo_list] {
            let mut child = list.first_child();
            while let Some(widget) = child {
                let row = widget
                    .downcast_ref::<gtk::ListBoxRow>()
                    .and_then(|row| row.child())
                    .and_downcast::<TicketRow>();
                rows.extend(row);
                child = widget.next_sibling();
            }
        }
        rows
    }

    fn toggle_unfolded(&self, id: &str) {
        let unfolded = {
            let mut all = self.unfolded.borrow_mut();
            if all.remove(id) {
                false
            } else {
                all.insert(id.to_owned())
            }
        };
        for row in self.rows().iter().filter(|row| row.ticket_id() == id) {
            row.set_unfolded(unfolded);
        }
    }

    /// Une section reçoit un ticket : il y prend la place de la ligne visée,
    /// ou la dernière.
    fn accept_drops(&self, section: Category) {
        let widget = match section {
            Category::InProgress => &*self.doing_section,
            _ => &*self.todo_section,
        };
        let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        target.connect_drop(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            widget,
            #[upgrade_or]
            false,
            move |_, value, x, y| {
                widget.remove_css_class("drop-target");
                let Ok(id) = value.get::<String>() else {
                    return false;
                };
                let list = imp.list(section);
                let index = widget
                    .compute_point(list, &graphene::Point::new(x as f32, y as f32))
                    .and_then(|point| list.row_at_y(point.y() as i32))
                    .and_then(|row| u32::try_from(row.index()).ok());
                let board = imp.board().clone();
                glib::spawn_future_local(async move { board.move_to(&id, section, index).await });
                true
            }
        ));
        mark_hovered(&target, widget);
        widget.add_controller(target);
    }

    fn accept_finish_drop(&self) {
        let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        target.connect_drop(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            false,
            move |_, value, _, _| {
                imp.drop_zone.remove_css_class("drop-target");
                let Ok(id) = value.get::<String>() else {
                    return false;
                };
                imp.finish(id);
                true
            }
        ));
        mark_hovered(&target, &*self.drop_zone);
        self.drop_zone.add_controller(target);
    }

    /* ───────────── Sélection et détail ───────────── */

    fn selected_ticket(&self) -> Option<TicketData> {
        let id = self.selected.borrow().clone()?;
        self.open_tickets().find(|ticket| ticket.id == id)
    }

    /// Les tickets des deux sections, « En cours » d'abord.
    fn open_tickets(&self) -> impl Iterator<Item = TicketData> {
        let board = self.board();
        [board.doing().clone(), board.todo().clone()]
            .into_iter()
            .flat_map(|list| list.iter::<Ticket>().flatten().collect::<Vec<_>>())
            .map(|ticket| ticket.data().clone())
    }

    fn select(&self, id: Option<String>) {
        self.selected.replace(id);
        self.refresh();
    }

    /// Met à jour les compteurs, la sélection et le détail. Si le ticket
    /// sélectionné n'est plus ouvert, le premier de la liste prend sa place.
    fn refresh(&self) {
        let board = self.board();
        self.doing_count
            .set_label(&board.doing().n_items().to_string());
        self.todo_count
            .set_label(&board.todo().n_items().to_string());

        let ticket = self
            .selected_ticket()
            .or_else(|| self.open_tickets().next());
        self.selected
            .replace(ticket.as_ref().map(|ticket| ticket.id.clone()));
        for row in self.rows() {
            let selected = ticket.as_ref().is_some_and(|t| t.id == row.ticket_id());
            row.set_selected(selected);
        }
        match ticket {
            Some(ticket) => {
                self.show_detail(&ticket);
                self.detail_stack.set_visible_child_name("ticket");
            }
            None => self.detail_stack.set_visible_child_name("empty"),
        }
    }

    fn show_detail(&self, ticket: &TicketData) {
        // Un autre ticket : ce qui était en cours de modification est abandonné.
        if self.shown.replace(Some(ticket.id.clone())).as_ref() != Some(&ticket.id) {
            self.title_stack.set_visible_child_name("read");
            self.body_stack.set_visible_child_name("read");
        }
        self.fill_menus(ticket);
        self.detail_title.set_label(&ticket.name);
        self.status_label.set_label(ticket.category.label());
        self.status_button
            .set_tooltip_text(Some(match ticket.category {
                Category::Todo => "Passer en cours",
                _ => "Remettre à faire",
            }));

        self.priority_label.set_label(ticket.priority.label());
        if ticket.priority == Priority::Urgent {
            self.priority_label.add_css_class("urgent");
        } else {
            self.priority_label.remove_css_class("urgent");
        }

        clear(&self.feature_box);
        let feature = match &ticket.feature {
            Some(feature) => {
                self.feature_box.append(&ui::dot(&feature.color, 8));
                feature.name.as_str()
            }
            None => "Aucune",
        };
        self.feature_box.append(&gtk::Label::new(Some(feature)));

        let started = ticket
            .started
            .map(|day| dates::long(day, dates::today()))
            .unwrap_or_else(|| "Pas encore".to_owned());
        self.started_label.set_label(&started);

        match &ticket.body {
            Some(body) => {
                self.body_label.set_label(body);
                self.body_label.remove_css_class("none");
            }
            None => {
                self.body_label.set_label("Pas encore de description.");
                self.body_label.add_css_class("none");
            }
        }

        clear(&self.subs_box);
        for sub in &ticket.subs {
            self.subs_box.append(&sub_ticket(sub));
        }
    }

    /* ───────────── Confirmation ───────────── */

    /// Affiche une confirmation quelques secondes. `undo` y ajoute « Annuler ».
    fn show_toast(&self, text: &str, undo: bool, success: bool) {
        self.toast_label.set_label(text);
        self.toast_undo.set_visible(undo);
        if success {
            self.toast_icon
                .set_icon_name(Some("ph-check-circle-symbolic"));
            self.toast.remove_css_class("failure");
        } else {
            self.toast_icon.set_icon_name(Some("ph-info-symbolic"));
            self.toast.add_css_class("failure");
        }
        self.toast.set_visible(true);
        self.toast
            .announce(text, gtk::AccessibleAnnouncementPriority::Medium);

        let timer = glib::timeout_add_local_once(
            Duration::from_secs(TOAST_SECONDS),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || {
                    imp.toast_timer.replace(None);
                    imp.toast.set_visible(false);
                }
            ),
        );
        if let Some(previous) = self.toast_timer.replace(Some(timer)) {
            previous.remove();
        }
    }

    fn hide_toast(&self) {
        if let Some(timer) = self.toast_timer.take() {
            timer.remove();
        }
        self.toast.set_visible(false);
    }
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

/// Signale la zone survolée pendant un glisser-déposer.
fn mark_hovered(target: &gtk::DropTarget, widget: &impl IsA<gtk::Widget>) {
    let widget = widget.as_ref();
    target.connect_enter(glib::clone!(
        #[weak]
        widget,
        #[upgrade_or]
        gdk::DragAction::empty(),
        move |_, _, _| {
            widget.add_css_class("drop-target");
            gdk::DragAction::MOVE
        }
    ));
    target.connect_leave(glib::clone!(
        #[weak]
        widget,
        move |_| widget.remove_css_class("drop-target")
    ));
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::{PROJECT, id, mount_project, ticket};
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    const TODO: &str = "00000000-0000-4000-8000-000000000001";
    const KANBAN: &str = "00000000-0000-4000-8000-0000000000a1";

    /// L'onglet d'un projet ouvert, sur le faux serveur.
    async fn tab(api: &MockServer) -> super::super::TicketsTab {
        crate::testing::init_widgets();
        let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
        session.restore().await;
        let board = Board::new(&session);
        let tab: super::super::TicketsTab = glib::Object::new();
        tab.setup(&board);
        board.open(PROJECT).await;
        tab
    }

    /// `Entry::is_visible` dit si le texte est lisible, pas si le champ est affiché.
    fn shown(entry: &gtk::Entry) -> bool {
        WidgetExt::is_visible(entry)
    }

    /// Laisse tourner la boucle jusqu'à ce que `done` soit vrai.
    async fn until(done: impl AsyncFn() -> bool) {
        for _ in 0..200 {
            if done().await {
                return;
            }
            glib::timeout_future(Duration::from_millis(10)).await;
        }
        panic!("l'attente a expiré");
    }

    async fn posts(api: &MockServer) -> usize {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.method.as_str() == "POST")
            .filter(|request| request.url.path().starts_with("/v1/projects/"))
            .count()
    }

    #[gtk::test]
    fn the_first_ticket_in_progress_is_shown_in_the_detail() {
        let api = prepare(async {
            let api = server().await;
            mount_project(&api).await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            assert_eq!(imp.stack.visible_child_name().as_deref(), Some("board"));
            assert_eq!(imp.doing_count.label(), "1");
            assert_eq!(imp.todo_count.label(), "2");
            assert_eq!(imp.rows().len(), 3);
            assert_eq!(imp.detail_title.label(), "Palette Ctrl K");
            assert_eq!(imp.status_label.label(), "En cours");
            assert_eq!(imp.body_label.label(), "La palette.");
        });
    }

    #[gtk::test]
    fn selecting_a_ticket_shows_it_with_its_sub_tickets() {
        let api = prepare(async {
            let api = server().await;
            mount_project(&api).await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            WidgetExt::activate_action(&tab, "tickets.select", Some(&id(2).to_variant()))
                .expect("l'action existe");
            assert_eq!(imp.detail_title.label(), "Version 1.0");
            assert_eq!(imp.priority_label.label(), "Aucune");
            assert_eq!(imp.started_label.label(), "Pas encore");
            assert_eq!(imp.body_label.label(), "Pas encore de description.");
            assert_eq!(imp.subs_box.observe_children().n_items(), 2);

            // Un ticket qui n'est plus ouvert laisse sa place au premier.
            WidgetExt::activate_action(&tab, "tickets.select", Some(&id(7).to_variant()))
                .expect("l'action existe");
            assert_eq!(imp.detail_title.label(), "Palette Ctrl K");
        });
    }

    #[gtk::test]
    fn a_typed_title_creates_a_ticket_in_its_section() {
        let api = prepare(async {
            let api = server().await;
            mount_project(&api).await;
            Mock::given(method("POST"))
                .and(path(format!("/v1/projects/{PROJECT}/tickets")))
                .and(body_json(
                    json!({ "name": "Nouveau ticket", "statusId": TODO }),
                ))
                .respond_with(ResponseTemplate::new(201).set_body_json(ticket(
                    9,
                    "Nouveau ticket",
                    TODO,
                    2,
                    json!({}),
                )))
                .expect(1)
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert!(!shown(&imp.todo_entry));

            WidgetExt::activate_action(&tab, "tickets.add", Some(&"todo".to_variant()))
                .expect("l'action existe");
            assert!(shown(&imp.todo_entry));
            assert!(!shown(&imp.doing_entry));

            imp.todo_entry.set_text("  Nouveau ticket ");
            imp.todo_entry.emit_activate();
            assert!(!shown(&imp.todo_entry));
            until(async || posts(&api).await == 1).await;
        });
    }

    /// Les corps des modifications de tickets reçues par le faux serveur.
    async fn updates(api: &MockServer) -> Vec<serde_json::Value> {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.method.as_str() == "PATCH")
            .filter_map(|request| request.body_json().ok())
            .collect()
    }

    /// Un faux serveur qui accepte toute modification du ticket sélectionné
    /// au départ, « Palette Ctrl K ».
    async fn editable_server() -> MockServer {
        let api = server().await;
        mount_project(&api).await;
        Mock::given(method("PATCH"))
            .and(path(format!("/v1/tickets/{}", id(5))))
            .respond_with(ResponseTemplate::new(200).set_body_json(ticket(
                5,
                "Palette Ctrl K",
                TODO,
                0,
                json!({}),
            )))
            .mount(&api)
            .await;
        api
    }

    fn act(tab: &super::super::TicketsTab, action: &str, target: Option<&str>) {
        let target = target.map(|target| target.to_variant());
        WidgetExt::activate_action(tab, action, target.as_ref()).expect("l'action existe");
    }

    #[gtk::test]
    fn the_title_is_edited_in_place() {
        let api = prepare(editable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert_eq!(
                imp.title_stack.visible_child_name().as_deref(),
                Some("read")
            );

            act(&tab, "tickets.edit-title", None);
            assert_eq!(
                imp.title_stack.visible_child_name().as_deref(),
                Some("edit")
            );
            assert_eq!(imp.title_entry.text(), "Palette Ctrl K");

            // Un titre inchangé ou vide n'est pas envoyé.
            imp.title_entry.emit_activate();
            act(&tab, "tickets.edit-title", None);
            imp.title_entry.set_text("   ");
            imp.title_entry.emit_activate();
            assert_eq!(
                imp.title_stack.visible_child_name().as_deref(),
                Some("read")
            );

            act(&tab, "tickets.edit-title", None);
            imp.title_entry.set_text(" Palette de commandes ");
            imp.title_entry.emit_activate();
            assert_eq!(
                imp.title_stack.visible_child_name().as_deref(),
                Some("read")
            );
            until(async || !updates(&api).await.is_empty()).await;
            assert_eq!(
                updates(&api).await,
                [json!({ "name": "Palette de commandes" })]
            );
        });
    }

    #[gtk::test]
    fn the_description_is_saved_or_cancelled() {
        let api = prepare(editable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            act(&tab, "tickets.edit-body", None);
            assert_eq!(imp.body_stack.visible_child_name().as_deref(), Some("edit"));
            let buffer = imp.body_view.buffer();
            assert_eq!(
                buffer.text(&buffer.start_iter(), &buffer.end_iter(), false),
                "La palette."
            );

            buffer.set_text("Abandonné.");
            act(&tab, "tickets.cancel-body", None);
            assert_eq!(imp.body_stack.visible_child_name().as_deref(), Some("read"));
            assert_eq!(imp.body_label.label(), "La palette.");

            act(&tab, "tickets.edit-body", None);
            imp.body_view
                .buffer()
                .set_text("Ouvre un projet ou un ticket.\n");
            act(&tab, "tickets.save-body", None);
            assert_eq!(imp.body_stack.visible_child_name().as_deref(), Some("read"));
            until(async || !updates(&api).await.is_empty()).await;
            assert_eq!(
                updates(&api).await,
                [json!({ "body": "Ouvre un projet ou un ticket." })]
            );
        });
    }

    #[gtk::test]
    fn selecting_another_ticket_drops_the_edit_in_progress() {
        let api = prepare(editable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            act(&tab, "tickets.edit-title", None);
            act(&tab, "tickets.edit-body", None);
            act(&tab, "tickets.select", Some(&id(2)));
            assert_eq!(
                imp.title_stack.visible_child_name().as_deref(),
                Some("read")
            );
            assert_eq!(imp.body_stack.visible_child_name().as_deref(), Some("read"));
            assert_eq!(imp.detail_title.label(), "Version 1.0");
        });
    }

    #[gtk::test]
    fn the_menus_change_the_priority_and_the_feature() {
        let api = prepare(editable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            // Cinq priorités ; « Aucune » puis les deux features du projet.
            assert_eq!(imp.priority_list.observe_children().n_items(), 5);
            assert_eq!(imp.feature_list.observe_children().n_items(), 3);

            act(&tab, "tickets.set-priority", Some("4"));
            until(async || updates(&api).await.len() == 1).await;
            act(&tab, "tickets.set-feature", Some(KANBAN));
            until(async || updates(&api).await.len() == 2).await;
            assert_eq!(
                updates(&api).await,
                [
                    json!({ "priority": "urgent" }),
                    json!({ "labelIds": [KANBAN] })
                ]
            );
        });
    }

    #[gtk::test]
    fn an_empty_title_creates_nothing() {
        let api = prepare(async {
            let api = server().await;
            mount_project(&api).await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            tab.start_adding();
            imp.todo_entry.set_text("   ");
            imp.todo_entry.emit_activate();
            assert!(!shown(&imp.todo_entry));
            glib::timeout_future(Duration::from_millis(50)).await;
            assert_eq!(posts(&api).await, 0);
        });
    }
}
