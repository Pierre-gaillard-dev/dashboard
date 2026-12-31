use std::cell::{OnceCell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};

use crate::dates;
use crate::models::{Category, Ticket, TicketData};
use crate::pages::attempt::attempt;
use crate::services::board::Board;
use crate::ui;

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::HistoryDialog)]
#[template(resource = "/dev/overkill/Dashboard/ui/history_dialog.ui")]
pub struct HistoryDialog {
    /// La liste montrée : `done` ou `archived`.
    #[property(get, set = Self::set_tab)]
    tab: RefCell<String>,

    #[template_child]
    done_count: TemplateChild<gtk::Label>,
    #[template_child]
    archived_count: TemplateChild<gtk::Label>,
    #[template_child]
    search: TemplateChild<gtk::Entry>,
    #[template_child]
    groups: TemplateChild<gtk::Box>,
    #[template_child]
    frame: TemplateChild<gtk::Overlay>,
    toast: ui::Toast,

    board: OnceCell<Board>,
    changed: RefCell<Option<glib::SignalHandlerId>>,
}

#[glib::object_subclass]
impl ObjectSubclass for HistoryDialog {
    const NAME: &'static str = "OverkillHistoryDialog";
    type Type = super::HistoryDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.install_property_action("history.tab", "tab");
        klass.install_action("history.close", None, |dialog, _, _| {
            dialog.close();
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for HistoryDialog {
    fn constructed(&self) {
        self.parent_constructed();
        self.tab.replace("done".to_owned());
    }
}

impl WidgetImpl for HistoryDialog {}

impl AdwDialogImpl for HistoryDialog {
    fn closed(&self) {
        // Le tableau vit plus longtemps que la fenêtre.
        if let (Some(board), Some(handler)) = (self.board.get(), self.changed.take()) {
            board.disconnect(handler);
        }
    }
}

impl HistoryDialog {
    pub(super) fn setup(&self, board: &Board) {
        self.board
            .set(board.clone())
            .expect("la fenêtre n'est configurée qu'une fois");
        let handler = board.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.refresh()
        ));
        self.changed.replace(Some(handler));
        // Une action refusée se dit ici : la fenêtre cache l'onglet.
        self.frame.add_overlay(self.toast.widget());
        let toast = self.toast.clone();
        board.link().connect_called(move || toast.dismiss_refusal());
        self.search.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.refresh()
        ));
        self.refresh();
    }

    pub(super) fn look_for(&self, title: &str) {
        self.search.set_text(title);
    }

    fn set_tab(&self, tab: String) {
        self.tab.replace(tab);
        if self.board.get().is_some() {
            self.refresh();
        }
    }

    fn refresh(&self) {
        let Some(board) = self.board.get() else {
            return;
        };
        self.done_count
            .set_label(&board.done().n_items().to_string());
        self.archived_count
            .set_label(&board.archived().n_items().to_string());

        let archived = *self.tab.borrow() == "archived";
        let list: &gio::ListStore = if archived {
            board.archived()
        } else {
            board.done()
        };
        let query = self.search.text().trim().to_lowercase();
        let tickets: Vec<TicketData> = list
            .iter::<Ticket>()
            .flatten()
            .map(|ticket| ticket.data().clone())
            .filter(|ticket| ticket.name.to_lowercase().contains(&query))
            .collect();

        while let Some(child) = self.groups.first_child() {
            self.groups.remove(&child);
        }
        if tickets.is_empty() {
            let none = gtk::Label::builder()
                .label("Aucun ticket ne correspond.")
                .xalign(0.0)
                .build();
            none.add_css_class("none");
            self.groups.append(&none);
            return;
        }

        // Un groupe par mois : la liste est déjà du plus récent au plus ancien.
        let today = dates::today();
        let mut month = String::new();
        let mut group = gtk::Box::default();
        for ticket in &tickets {
            // Un ticket archivé est daté de son archivage.
            let day = match (archived, ticket.ended) {
                (false, Some(ended)) => ended,
                _ => ticket.changed,
            };
            let name = dates::month(day, today);
            if name != month {
                group = gtk::Box::builder()
                    .orientation(gtk::Orientation::Vertical)
                    .build();
                group.add_css_class("group");
                let title = gtk::Label::builder().label(&name).xalign(0.0).build();
                title.add_css_class("group-name");
                title.add_css_class("t-label");
                group.append(&title);
                self.groups.append(&group);
                month = name;
            }
            group.append(&self.row(ticket, archived, &dates::short(day, today)));
        }
    }

    fn row(&self, ticket: &TicketData, archived: bool, date: &str) -> gtk::Box {
        let mark = gtk::Image::from_icon_name(if archived {
            "ph-archive-symbolic"
        } else {
            "ph-check-circle-symbolic"
        });
        mark.add_css_class("mark");
        if !archived {
            mark.add_css_class("done");
        }
        let name = gtk::Label::builder()
            .label(&ticket.name)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        name.add_css_class("name");
        let date = gtk::Label::new(Some(date));
        date.add_css_class("t-caption");
        date.add_css_class("muted");

        let row = gtk::Box::default();
        row.add_css_class("history-row");
        row.append(&mark);
        row.append(&name);
        row.append(&date);

        let reopen = if archived {
            "Restaurer"
        } else {
            "Remettre en cours"
        };
        row.append(&self.button(
            "ph-arrow-counter-clockwise-symbolic",
            reopen,
            &ticket.name,
            if archived {
                "Le ticket n'a pas été restauré"
            } else {
                "Le ticket n'a pas été remis en cours"
            },
            {
                let id = ticket.id.clone();
                move |board| {
                    let id = id.clone();
                    async move {
                        if archived {
                            board.set_archived(&id, false).await
                        } else {
                            board.set_category(&id, Category::InProgress).await
                        }
                    }
                }
            },
        ));
        if !archived {
            row.append(&self.button(
                "ph-archive-symbolic",
                "Archiver",
                &ticket.name,
                "Le ticket n'a pas été archivé",
                {
                    let id = ticket.id.clone();
                    move |board| {
                        let id = id.clone();
                        async move { board.set_archived(&id, true).await }
                    }
                },
            ));
        }
        row
    }

    /// Un bouton de ligne. Son action refusée se dit dans le toast de la
    /// fenêtre, qui propose de la refaire.
    fn button<Fut>(
        &self,
        icon: &str,
        label: &str,
        ticket: &str,
        refusal: &'static str,
        run: impl Fn(Board) -> Fut + Clone + 'static,
    ) -> gtk::Button
    where
        Fut: Future<Output = bool> + 'static,
    {
        let button = gtk::Button::builder()
            .icon_name(icon)
            .tooltip_text(label)
            .valign(gtk::Align::Center)
            .build();
        button.add_css_class("btn-quiet");
        button.update_property(&[gtk::accessible::Property::Label(&format!(
            "{label} {ticket}"
        ))]);
        let board = self.board.get().cloned();
        let toast = self.toast.clone();
        button.connect_clicked(move |_| {
            if let Some(board) = board.clone() {
                let run = run.clone();
                attempt(
                    &board.link(),
                    &toast,
                    refusal,
                    move || run(board.clone()),
                    |_| {},
                );
            }
        });
        button
    }
}
