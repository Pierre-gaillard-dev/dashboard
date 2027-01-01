use std::cell::{OnceCell, RefCell};
use std::collections::HashSet;
use std::time::Duration;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gdk, gio, glib, graphene};

use crate::dates;
use crate::models::{Category, Priority, Ticket, TicketData};
use crate::pages::attempt::attempt;
use crate::pages::project::attachments::AttachmentsSection;
use crate::pages::project::ticket_row::{TicketRow, sub_ticket};
use crate::services::board::{Board, LoadState};
use crate::ui::{self, Split};

/// Ce que dit le toast quand l'API refuse une action.
const MOVE_REFUSED: &str = "Le ticket n'a pas été déplacé";
const PRIORITY_REFUSED: &str = "La priorité n'a pas été enregistrée";
const FEATURE_REFUSED: &str = "La feature n'a pas été enregistrée";

/// Le temps à tenir une carte immobile sur une autre pour qu'elle devienne
/// son sous-ticket, et le jeu laissé au pointeur pendant ce temps.
const DWELL_MS: u64 = 600;
const DWELL_SLACK: f64 = 8.0;

/// Ce qui suit l'ouverture d'un ticket, par son identifiant.
type Opened = Box<dyn Fn(&str)>;

/// Où la carte glissée serait déposée.
#[derive(Clone, Debug, PartialEq)]
enum Landing {
    /// Dans une section, au premier niveau, devant ce ticket (à la fin sans lui).
    Before {
        section: Category,
        before: Option<String>,
    },
    /// Dans ce ticket, comme dernier sous-ticket.
    Inside(String),
    /// Parmi les sous-tickets de `parent`, devant celui-ci (à la fin sans lui).
    Under {
        parent: String,
        before: Option<String>,
    },
}

/// Le trait qui montre où la carte glissée sera insérée : sa hauteur dans la
/// liste d'une section, et son retrait quand il est entre des sous-tickets.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    section: Category,
    y: f64,
    indent: f64,
}

/// La carte sur laquelle le pointeur s'attarde pendant un glisser.
struct Dwell {
    id: String,
    x: f64,
    y: f64,
    /// Le délai en cours. Écoulé, la carte est prête à recevoir un sous-ticket.
    timer: Option<glib::SourceId>,
}

/// Où tombe le pointeur parmi des lignes, données par leur haut et leur bas :
/// l'indice de la ligne devant laquelle insérer (leur nombre pour la fin), et
/// la ligne survolée. La moitié haute d'une ligne insère devant elle, sa
/// moitié basse derrière.
fn landing_at(spans: &[(f64, f64)], y: f64) -> (usize, Option<usize>) {
    for (index, (top, bottom)) in spans.iter().enumerate() {
        if y < *top {
            return (index, None);
        }
        if y <= *bottom {
            let upper = y < (top + bottom) / 2.0;
            return (if upper { index } else { index + 1 }, Some(index));
        }
    }
    (spans.len(), None)
}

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
    doing_line: TemplateChild<gtk::Box>,
    #[template_child]
    doing_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    todo_section: TemplateChild<gtk::Box>,
    #[template_child]
    todo_count: TemplateChild<gtk::Label>,
    #[template_child]
    todo_list: TemplateChild<gtk::ListBox>,
    #[template_child]
    todo_line: TemplateChild<gtk::Box>,
    #[template_child]
    todo_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    drop_zone: TemplateChild<gtk::Box>,
    #[template_child]
    detail_stack: TemplateChild<gtk::Stack>,
    #[template_child]
    parent_button: TemplateChild<gtk::Button>,
    #[template_child]
    parent_label: TemplateChild<gtk::Label>,
    #[template_child]
    more_button: TemplateChild<gtk::MenuButton>,
    #[template_child]
    detail_check: TemplateChild<gtk::Button>,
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
    body_edit: TemplateChild<gtk::Box>,
    #[template_child]
    body_view: TemplateChild<gtk::TextView>,
    #[template_child]
    body_text: TemplateChild<ui::Markdown>,
    #[template_child]
    body_none: TemplateChild<gtk::Label>,
    #[template_child]
    subs_box: TemplateChild<gtk::Box>,
    #[template_child]
    add_sub: TemplateChild<gtk::Button>,
    #[template_child]
    sub_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    files: TemplateChild<AttachmentsSection>,
    /// Le détail, et le cadre qui le couvre pendant le glisser d'un fichier.
    #[template_child]
    detail_frame: TemplateChild<gtk::Overlay>,
    #[template_child]
    file_drop: TemplateChild<gtk::Box>,
    #[template_child]
    frame: TemplateChild<gtk::Overlay>,
    #[template_child]
    eclipse: TemplateChild<ui::Eclipse>,
    #[template_child]
    contours: TemplateChild<ui::Skeleton>,
    toast: ui::Toast,

    board: OnceCell<Board>,
    /// Le ticket montré dans le détail.
    selected: RefCell<Option<String>>,
    /// Le ticket à montrer dès que ceux du projet sont lus : il a été
    /// choisi ailleurs, sur la carte de son projet.
    wanted: RefCell<Option<String>>,
    /// Le ticket à ouvrir à la place de celui qui est en train d'être
    /// supprimé.
    successor: RefCell<Option<String>>,
    /// Ce qui suit l'ouverture d'un ticket : la liste des dernières ouvertures.
    opened: RefCell<Option<Opened>>,
    /// Le ticket que le détail affichait au dernier rafraîchissement : une
    /// modification en cours ne survit pas à un changement de ticket.
    shown: RefCell<Option<String>>,
    /// Le parent du ticket montré : il reprend la sélection si le ticket
    /// disparaît (archivé, supprimé).
    shown_parent: RefCell<Option<String>>,
    /// Le ticket en cours de glisser, où il serait déposé, et la carte sur
    /// laquelle il s'attarde.
    dragged: RefCell<Option<String>>,
    landing: RefCell<Option<Landing>>,
    dwell: RefCell<Option<Dwell>>,
    /// Les tickets dont les sous-tickets sont dépliés.
    unfolded: RefCell<HashSet<String>>,
}

#[glib::object_subclass]
impl ObjectSubclass for TicketsTab {
    const NAME: &'static str = "OverkillTicketsTab";
    type Type = super::TicketsTab;
    type ParentType = adw::Bin;

    fn class_init(klass: &mut Self::Class) {
        Split::ensure_type();
        AttachmentsSection::ensure_type();
        ui::Eclipse::ensure_type();
        ui::Markdown::ensure_type();
        ui::Skeleton::ensure_type();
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
/// Ce que la fenêtre de suppression dit d'un ticket qui a `subs`
/// sous-tickets, à tous les niveaux.
fn delete_warning(subs: usize) -> String {
    match subs {
        0 => "C'est définitif.".to_owned(),
        1 => "Son sous-ticket part avec lui. C'est définitif.".to_owned(),
        subs => format!("Ses {subs} sous-tickets partent avec lui. C'est définitif."),
    }
}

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
        self.files.setup(board, &self.toast);
        self.accept_files();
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
        // Le toast : « Annuler » défait la dernière action, et une action
        // refusée s'efface quand la suivante part.
        self.frame.add_overlay(self.toast.widget());
        self.toast.connect_undo(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move || imp.undo()
        ));
        let toast = self.toast.clone();
        board.link().connect_called(move || toast.dismiss_refusal());
        self.contours.fill(&super::contours::contours());
        board
            .link()
            .bind_property("retrying", &*self.eclipse, "retrying")
            .sync_create()
            .build();
        self.show_state();
        self.refresh();
    }

    /// Montrera ce ticket une fois les tickets du projet lus.
    pub(super) fn want(&self, id: &str) {
        self.wanted.replace(Some(id.to_owned()));
        // Les tickets d'un projet déjà lu restent affichés : sans ça, un
        // ticket attendu qui n'est plus ouvert laisserait l'ancien choix.
        self.selected.replace(None);
    }

    pub(super) fn reset(&self) {
        self.selected.replace(None);
        self.wanted.replace(None);
        self.successor.replace(None);
        self.shown.replace(None);
        self.shown_parent.replace(None);
        self.dragged.replace(None);
        self.clear_landing();
        self.unfolded.borrow_mut().clear();
        self.files.show(None);
        self.file_drop.set_visible(false);
        self.toast.hide();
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
        ui::skeleton::show(&self.stack, page);
        // La lecture est finie : le ticket attendu est montré, ou n'est plus
        // ouvert.
        if matches!(self.board().state(), LoadState::Ready | LoadState::Failed) {
            self.wanted.replace(None);
        }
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
        on_ticket("toggle-sub", |imp, id| imp.toggle_sub(id));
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
        // Le rond du détail : termine un ticket, coche ou décoche un sous-ticket.
        plain("check-selected", |imp| {
            let Some(ticket) = imp.selected_ticket() else {
                return;
            };
            if ticket.parent.is_none() && !ticket.is_done() {
                imp.finish(ticket.id);
            } else {
                imp.toggle_sub(ticket.id);
            }
        });
        plain("archive-selected", Self::archive_selected);
        plain("delete-selected", Self::confirm_delete);
        on_ticket("delete", |imp, id| imp.delete(id));
        // Montre où une carte serait déposée, pour une capture d'écran :
        // `before:<id>`, `end:doing`, `inside:<id>` ou `under:<id>`.
        #[cfg(debug_assertions)]
        on_ticket("show-landing", |imp, target| imp.preview_landing(&target));
        // Pour une capture d'écran : joint le fichier de ce chemin au ticket
        // montré, ouvre sa pièce jointe de ce rang, montre le cadre du dépôt.
        #[cfg(debug_assertions)]
        on_ticket("attach-path", |imp, path| {
            imp.files.attach(vec![gio::File::for_path(path)]);
        });
        #[cfg(debug_assertions)]
        on_ticket("open-file", |imp, index| {
            imp.files.open_at(index.parse().unwrap_or_default());
        });
        #[cfg(debug_assertions)]
        plain("show-file-drop", |imp| imp.file_drop.set_visible(true));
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
                imp.change_selected(PRIORITY_REFUSED, move |board, id| async move {
                    board.set_priority(&id, priority).await
                });
            }
        });
        on_ticket("set-feature", |imp, feature| {
            imp.feature_button.popdown();
            imp.change_selected(FEATURE_REFUSED, move |board, id| {
                let feature = feature.clone();
                async move {
                    let feature = Some(feature.as_str()).filter(|feature| !feature.is_empty());
                    board.set_feature(&id, feature).await
                }
            });
        });
        // La fiche du projet gère les features : le menu ne fait que choisir.
        plain("manage-features", |imp| {
            imp.feature_button.popdown();
            imp.obj()
                .activate_action("project.manage-features", None)
                .ok();
        });
        plain("swap-selected", Self::swap_selected);
        plain("add-sub", |imp| {
            imp.add_sub.set_visible(false);
            imp.sub_entry.set_visible(true);
            imp.sub_entry.grab_focus();
        });
        plain("undo", Self::undo);
        self.obj().insert_action_group("tickets", Some(&group));
    }

    /// Lance une action sur le tableau. Refusée, le toast la nomme et
    /// propose de la refaire si elle peut aboutir. `then` reçoit ce qu'elle
    /// a rendu.
    fn attempt<Fut>(
        &self,
        refusal: &'static str,
        action: impl Fn(Board) -> Fut + 'static,
        then: impl Fn(&Self, bool) + 'static,
    ) where
        Fut: Future<Output = bool> + 'static,
    {
        let board = self.board().clone();
        let tab = self.obj().downgrade();
        attempt(
            &board.link(),
            &self.toast,
            refusal,
            move || action(board.clone()),
            move |done| {
                if let Some(tab) = tab.upgrade() {
                    then(tab.imp(), done);
                }
            },
        );
    }

    fn finish(&self, id: String) {
        self.attempt(
            "Le ticket n'a pas été terminé",
            move |board| {
                let id = id.clone();
                async move { board.finish(&id).await }
            },
            |imp, done| {
                if done {
                    imp.toast.show("Ticket terminé", true);
                }
            },
        );
    }

    fn archive_selected(&self) {
        let Some(id) = self.selected.borrow().clone() else {
            return;
        };
        self.attempt(
            "Le ticket n'a pas été archivé",
            move |board| {
                let id = id.clone();
                async move { board.set_archived(&id, true).await }
            },
            |imp, done| {
                if done {
                    imp.toast.show("Ticket archivé", true);
                }
            },
        );
    }

    /// Coche ou décoche un sous-ticket.
    fn toggle_sub(&self, id: String) {
        self.attempt(
            "Le sous-ticket n'a pas été modifié",
            move |board| {
                let id = id.clone();
                async move { board.toggle_sub(&id).await }
            },
            |_, _| {},
        );
    }

    /// Défait la dernière action : « Annuler », dans le toast.
    fn undo(&self) {
        self.toast.hide();
        self.attempt(
            "L'action n'a pas été annulée",
            |board| async move { board.undo().await },
            |_, _| {},
        );
    }

    /// Passe le ticket sélectionné de « À faire » à « En cours », ou l'inverse.
    /// Un ticket terminé est remis à faire.
    fn swap_selected(&self) {
        let Some(ticket) = self.selected_ticket() else {
            return;
        };
        let wanted = match ticket.category {
            Category::Todo => Category::InProgress,
            _ => Category::Todo,
        };
        self.attempt(
            MOVE_REFUSED,
            move |board| {
                let id = ticket.id.clone();
                async move { board.set_category(&id, wanted).await }
            },
            |_, _| {},
        );
    }

    /// Demande confirmation avant de supprimer le ticket sélectionné : rien
    /// ne défait une suppression.
    fn confirm_delete(&self) {
        self.more_button.popdown();
        let Some(ticket) = self.selected_ticket() else {
            return;
        };
        let dialog = ui::dialog::confirm(
            &format!("Supprimer « {} » ?", ticket.name),
            &delete_warning(ticket.descendants()),
            "Supprimer",
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.delete(ticket.id.clone())
            ),
        );
        dialog.present(Some(&*self.obj()));
    }

    /// Supprime un ticket. S'il était ouvert dans le détail, le suivant de
    /// la liste prend sa place, ou le précédent s'il était le dernier.
    fn delete(&self, id: String) {
        let next = self.next_after(&id);
        let tab = self.obj().downgrade();
        self.attempt(
            "Le ticket n'a pas été supprimé",
            move |board| {
                if let Some(tab) = tab.upgrade() {
                    tab.imp().successor.replace(next.clone());
                }
                let id = id.clone();
                async move { board.delete(&id).await }
            },
            |imp, done| {
                imp.successor.replace(None);
                if done {
                    imp.toast.show("Ticket supprimé", false);
                }
            },
        );
    }

    /// Le ticket de premier niveau qui suit `id` dans la liste, ou celui qui
    /// le précède. `None` pour un sous-ticket : son parent prend sa place.
    fn next_after(&self, id: &str) -> Option<String> {
        let cards: Vec<String> = self.open_tickets().map(|ticket| ticket.id).collect();
        let rank = cards.iter().position(|card| card == id)?;
        cards
            .get(rank + 1)
            .or_else(|| rank.checked_sub(1).and_then(|before| cards.get(before)))
            .cloned()
    }

    /* ───────────── Modification sur place ───────────── */

    /// Lance une modification du ticket sélectionné.
    fn change_selected<F, Fut>(&self, refusal: &'static str, change: F)
    where
        F: Fn(Board, String) -> Fut + 'static,
        Fut: Future<Output = bool> + 'static,
    {
        let Some(id) = self.selected.borrow().clone() else {
            return;
        };
        self.attempt(refusal, move |board| change(board, id.clone()), |_, _| {});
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
    /// enregistré sans le dire. Un titre refusé reste dans le champ.
    fn setup_title_entry(&self) {
        let entry = &*self.title_entry;
        entry.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |entry| {
                let name = entry.text().trim().to_owned();
                let unchanged = imp
                    .selected_ticket()
                    .is_none_or(|ticket| ticket.name == name);
                let id = imp.selected.borrow().clone();
                let (false, false, Some(id)) = (name.is_empty(), unchanged, id) else {
                    imp.title_stack.set_visible_child_name("read");
                    return;
                };
                // Le champ ne se referme qu'une fois le titre accepté : un
                // échec le laisse ouvert avec ce qui a été saisi.
                entry.set_sensitive(false);
                imp.attempt(
                    "Le titre n'a pas été enregistré",
                    move |board| {
                        let (id, name) = (id.clone(), name.clone());
                        async move { board.rename(&id, &name).await }
                    },
                    |imp, renamed| {
                        imp.title_entry.set_sensitive(true);
                        if renamed {
                            imp.title_stack.set_visible_child_name("read");
                        } else if imp.title_stack.visible_child_name().as_deref() == Some("edit") {
                            imp.title_entry.grab_focus();
                        }
                    },
                );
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

    /// Enregistre la description. Un échec laisse la zone de texte ouverte
    /// avec ce qui a été saisi.
    fn save_body(&self) {
        let body = ui::text_edit::content(&self.body_view);
        let unchanged = self
            .selected_ticket()
            .is_none_or(|ticket| ticket.body.unwrap_or_default() == body);
        let id = self.selected.borrow().clone();
        let (false, Some(id)) = (unchanged, id) else {
            self.body_stack.set_visible_child_name("read");
            return;
        };
        self.body_edit.set_sensitive(false);
        self.attempt(
            "La description n'a pas été enregistrée",
            move |board| {
                let (id, body) = (id.clone(), body.clone());
                async move { board.set_body(&id, &body).await }
            },
            |imp, saved| {
                imp.body_edit.set_sensitive(true);
                if saved {
                    imp.body_stack.set_visible_child_name("read");
                } else if imp.body_stack.visible_child_name().as_deref() == Some("edit") {
                    imp.body_view.grab_focus();
                }
            },
        );
    }

    /// Ctrl Entrée enregistre la description, Échap l'annule. Son Markdown
    /// prend sa forme pendant la frappe.
    fn setup_body_view(&self) {
        ui::markdown_edit::attach(&self.body_view);
        ui::text_edit::connect_keys(
            &self.body_view,
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.save_body()
            ),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.body_stack.set_visible_child_name("read")
            ),
        );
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
        let tab = self.obj().downgrade();
        self.attempt(
            "Le ticket n'a pas été créé",
            move |board| {
                let (name, tab) = (name.clone(), tab.clone());
                async move {
                    let created = board.create(&name, section).await;
                    if let (Some(id), Some(tab)) = (&created, tab.upgrade()) {
                        tab.imp().select(Some(id.clone()));
                    }
                    created.is_some()
                }
            },
            |_, _| {},
        );
    }

    /// Crée un ticket « À faire » sans passer par la saisie : son titre
    /// vient de la palette. Un toast permet de l'annuler.
    pub(super) fn create_told(&self, name: String) {
        let tab = self.obj().downgrade();
        self.attempt(
            "Le ticket n'a pas été créé",
            move |board| {
                let (name, tab) = (name.clone(), tab.clone());
                async move {
                    let created = board.create_undoable(&name, Category::Todo).await;
                    if let (Some(id), Some(tab)) = (&created, tab.upgrade()) {
                        tab.imp().select(Some(id.clone()));
                    }
                    created.is_some()
                }
            },
            |imp, created| {
                if created {
                    imp.toast.show("Ticket créé", true);
                }
            },
        );
    }

    pub(super) fn connect_opened(&self, run: Opened) {
        self.opened.replace(Some(run));
    }

    fn create_sub(&self, name: String) {
        let Some(parent) = self.selected.borrow().clone() else {
            return;
        };
        self.attempt(
            "Le sous-ticket n'a pas été créé",
            move |board| {
                let (parent, name) = (parent.clone(), name.clone());
                async move { board.create_sub(&parent, &name).await.is_some() }
            },
            |_, _| {},
        );
    }

    /* ───────────── Liste ───────────── */

    /// La ligne d'un ticket. Elle se glisse, et ses sous-tickets aussi.
    fn row(&self, object: &glib::Object) -> gtk::ListBoxRow {
        let ticket = object
            .downcast_ref::<Ticket>()
            .expect("la liste ne contient que des tickets");
        let unfolded = self.unfolded.borrow().contains(ticket.id());
        let content = TicketRow::new(ticket, unfolded);
        self.make_draggable(&content, ticket.id());
        for (id, line) in content.sub_lines() {
            self.make_draggable(&line, &id);
        }
        self.mark_row(&content);

        gtk::ListBoxRow::builder()
            .child(&content)
            .activatable(false)
            .focusable(false)
            .build()
    }

    /// Rend un ticket ou un sous-ticket glissable. Le geste porte son
    /// identifiant.
    fn make_draggable(&self, widget: &impl IsA<gtk::Widget>, id: &str) {
        let widget = widget.as_ref();
        let drag = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let id = id.to_owned();
        drag.connect_prepare(glib::clone!(
            #[weak]
            widget,
            #[strong]
            id,
            #[upgrade_or]
            None,
            move |_, x, y| {
                // GTK laisse partir ensemble deux glisser emboîtés. Un geste
                // commencé sur un sous-ticket n'emmène que lui, pas sa carte.
                let mut under = widget.pick(x, y, gtk::PickFlags::DEFAULT);
                while let Some(current) = under.filter(|current| *current != widget) {
                    if current.has_css_class("sub-ticket") {
                        return None;
                    }
                    under = current.parent();
                }
                Some(gdk::ContentProvider::for_value(&id.to_value()))
            }
        ));
        drag.connect_drag_begin(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            widget,
            move |drag, _| {
                drag.set_icon(Some(&gtk::WidgetPaintable::new(Some(&widget))), 24, 24);
                widget.add_css_class("dragging");
                imp.dragged.replace(Some(id.clone()));
                imp.drop_zone.set_visible(true);
            }
        ));
        drag.connect_drag_end(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            widget,
            move |_, _, _| {
                widget.remove_css_class("dragging");
                imp.end_drag();
            }
        ));
        widget.add_controller(drag);
    }

    /// Le glisser est fini, déposé ou non : plus rien ne le montre.
    fn end_drag(&self) {
        self.dragged.replace(None);
        self.clear_landing();
        self.drop_zone.set_visible(false);
        self.drop_zone.remove_css_class("drop-target");
        self.doing_section.remove_css_class("drop-target");
        self.todo_section.remove_css_class("drop-target");
        let mut lines = Vec::new();
        let mut child = self.subs_box.first_child();
        while let Some(line) = child {
            child = line.next_sibling();
            lines.push(line);
        }
        for row in self.rows() {
            lines.extend(row.sub_lines().into_iter().map(|(_, line)| line));
            row.remove_css_class("dragging");
        }
        for line in lines {
            line.remove_css_class("dragging");
        }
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

    /// Les lignes d'une section, avec l'identifiant de leur ticket.
    fn section_rows(&self, section: Category) -> Vec<(String, gtk::ListBoxRow)> {
        let mut rows = Vec::new();
        let mut child = self.list(section).first_child();
        while let Some(widget) = child {
            child = widget.next_sibling();
            let Ok(row) = widget.downcast::<gtk::ListBoxRow>() else {
                continue;
            };
            if let Some(ticket) = row.child().and_downcast::<TicketRow>() {
                rows.push((ticket.ticket_id(), row));
            }
        }
        rows
    }

    /// Le haut et le bas de chaque ligne d'une section, dans sa liste.
    fn spans(&self, section: Category, rows: &[(String, gtk::ListBoxRow)]) -> Vec<(f64, f64)> {
        let list = self.list(section);
        rows.iter()
            .map(|(_, row)| {
                row.compute_bounds(list).map_or((0.0, 0.0), |bounds| {
                    let top = f64::from(bounds.y());
                    (top, top + f64::from(bounds.height()))
                })
            })
            .collect()
    }

    /// Une section reçoit un ticket. Pendant le geste, un trait montre où il
    /// sera inséré ; tenu immobile sur une carte, il en devient le sous-ticket.
    fn accept_drops(&self, section: Category) {
        let widget = match section {
            Category::InProgress => &*self.doing_section,
            _ => &*self.todo_section,
        };
        let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        target.connect_enter(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            widget,
            #[upgrade_or]
            gdk::DragAction::empty(),
            move |_, x, y| {
                widget.add_css_class("drop-target");
                imp.hover(section, x, y);
                gdk::DragAction::MOVE
            }
        ));
        target.connect_motion(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            gdk::DragAction::empty(),
            move |_, x, y| {
                imp.hover(section, x, y);
                gdk::DragAction::MOVE
            }
        ));
        target.connect_leave(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            widget,
            move |_| {
                widget.remove_css_class("drop-target");
                imp.clear_landing();
            }
        ));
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
                imp.dragged.replace(Some(id.clone()));
                imp.hover(section, x, y);
                let landing = imp.landing.borrow().clone().unwrap_or(Landing::Before {
                    section,
                    before: None,
                });
                imp.end_drag();
                imp.land(id, landing);
                true
            }
        ));
        widget.add_controller(target);
    }

    /// Le pointeur survole une section pendant un glisser, en `x`, `y` dans
    /// cette section : met à jour ce que le dépôt ferait, et le montre.
    fn hover(&self, section: Category, x: f64, y: f64) {
        let Some(dragged) = self.dragged.borrow().clone() else {
            return;
        };
        let widget = match section {
            Category::InProgress => &*self.doing_section,
            _ => &*self.todo_section,
        };
        let list = self.list(section);
        let y = widget
            .compute_point(list, &graphene::Point::new(x as f32, y as f32))
            .map_or(y, |point| f64::from(point.y()));
        let rows = self.section_rows(section);
        let spans = self.spans(section, &rows);
        let (index, over) = landing_at(&spans, y);

        // Dans une carte dépliée, le trait passe entre ses sous-tickets.
        if let Some((landing, line)) =
            over.and_then(|over| self.landing_under(section, &dragged, &rows[over], y))
        {
            self.dwell_on(None, x, y);
            self.show_landing(Some(landing), Some(line));
            return;
        }
        let over = over
            .map(|over| rows[over].0.clone())
            .filter(|id| self.board().can_nest(&dragged, id));
        if let Some(parent) = self.dwell_on(over, x, y) {
            self.show_landing(Some(Landing::Inside(parent)), None);
            return;
        }
        // Le ticket glissé ne compte pas : il n'est pas déposé devant lui-même.
        let before = rows[index..]
            .iter()
            .map(|(id, _)| id)
            .find(|id| **id != dragged)
            .cloned();
        let line = spans
            .get(index)
            .map(|(top, _)| *top)
            .or(spans.last().map(|(_, bottom)| *bottom))
            .unwrap_or(0.0);
        self.show_landing(
            Some(Landing::Before { section, before }),
            Some(Line {
                section,
                y: line,
                indent: 0.0,
            }),
        );
    }

    /// Le dépôt parmi les sous-tickets d'une carte dépliée, quand le pointeur
    /// a passé la moitié de son en-tête : le trait se place entre deux de ses
    /// lignes, là où le ticket arriverait vraiment. Rien si la carte est
    /// repliée, ou si le ticket glissé ne peut pas y entrer.
    fn landing_under(
        &self,
        section: Category,
        dragged: &str,
        (parent, row): &(String, gtk::ListBoxRow),
        y: f64,
    ) -> Option<(Landing, Line)> {
        let list = self.list(section);
        let card = row.child().and_downcast::<TicketRow>()?;
        let lines: Vec<(String, graphene::Rect)> = card
            .sub_lines()
            .into_iter()
            .filter(|(_, line)| line.is_mapped())
            .filter_map(|(id, line)| Some((id, line.compute_bounds(list)?)))
            .collect();
        let spans: Vec<(f64, f64)> = lines
            .iter()
            .map(|(_, bounds)| {
                let top = f64::from(bounds.y());
                (top, top + f64::from(bounds.height()))
            })
            .collect();
        let (first, last) = (*spans.first()?, *spans.last()?);
        let top = f64::from(row.compute_bounds(list)?.y());
        if y < (top + first.0) / 2.0 {
            return None;
        }

        let (index, _) = landing_at(&spans, y);
        // Le ticket glissé ne compte pas : il n'est pas déposé devant lui-même.
        let wanted = lines[index..]
            .iter()
            .map(|(id, _)| id.as_str())
            .find(|id| *id != dragged);
        let before = self.board().slot_under(dragged, parent, wanted)?;
        let at = before
            .as_ref()
            .and_then(|before| lines.iter().position(|(id, _)| id == before));
        let line = Line {
            section,
            y: at.map_or(last.1, |at| spans[at].0),
            indent: f64::from(lines[0].1.x()),
        };
        let landing = Landing::Under {
            parent: parent.clone(),
            before,
        };
        Some((landing, line))
    }

    /// Suit la carte survolée. Rend celle qui va recevoir le ticket glissé :
    /// le pointeur y est resté immobile assez longtemps.
    fn dwell_on(&self, over: Option<String>, x: f64, y: f64) -> Option<String> {
        let mut dwell = self.dwell.borrow_mut();
        if let (Some(current), Some(id)) = (dwell.as_ref(), over.as_ref())
            && current.id == *id
            && (x - current.x).hypot(y - current.y) <= DWELL_SLACK
        {
            return current.timer.is_none().then(|| id.clone());
        }
        if let Some(timer) = dwell.take().and_then(|dwell| dwell.timer) {
            timer.remove();
        }
        let id = over?;
        let timer = glib::timeout_add_local_once(
            Duration::from_millis(DWELL_MS),
            glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move || imp.dwelt()
            ),
        );
        *dwell = Some(Dwell {
            id,
            x,
            y,
            timer: Some(timer),
        });
        None
    }

    /// Le pointeur est resté immobile sur une carte : elle se prépare à
    /// recevoir le ticket glissé.
    fn dwelt(&self) {
        let parent = {
            let mut dwell = self.dwell.borrow_mut();
            let Some(dwell) = dwell.as_mut() else {
                return;
            };
            dwell.timer = None;
            dwell.id.clone()
        };
        self.show_landing(Some(Landing::Inside(parent)), None);
    }

    /// Montre où la carte glissée serait déposée : un trait entre deux
    /// lignes d'une section, ou la carte qui la recevrait.
    fn show_landing(&self, landing: Option<Landing>, line: Option<Line>) {
        for (section, widget) in [
            (Category::InProgress, &*self.doing_line),
            (Category::Todo, &*self.todo_line),
        ] {
            match line {
                Some(line) if line.section == section => {
                    widget.set_margin_top((line.y.round() as i32 - 1).max(0));
                    widget.set_margin_start(line.indent.round() as i32);
                    widget.set_visible(true);
                }
                _ => widget.set_visible(false),
            }
        }
        let inside = match &landing {
            Some(Landing::Inside(id)) => Some(id.as_str()),
            _ => None,
        };
        for row in self.rows() {
            if Some(row.ticket_id().as_str()) == inside {
                row.add_css_class("drop-inside");
            } else {
                row.remove_css_class("drop-inside");
            }
        }
        self.landing.replace(landing);
    }

    fn clear_landing(&self) {
        if let Some(timer) = self.dwell.take().and_then(|dwell| dwell.timer) {
            timer.remove();
        }
        self.show_landing(None, None);
    }

    /// Dépose un ticket : à sa place dans une section, ou dans une carte.
    /// Sortir d'un parent ou y entrer peut être annulé.
    fn land(&self, id: String, landing: Landing) {
        let board = self.board().clone();
        let name = |id: &str| board.find(id).map(|ticket| ticket.name);
        let from = board.find(&id).and_then(|ticket| ticket.parent);
        let into = match &landing {
            Landing::Inside(parent) | Landing::Under { parent, .. } => Some(parent.clone()),
            Landing::Before { .. } => None,
        };
        // Le toast dit ce qui peut être annulé : entrer dans un ticket, ou en
        // sortir. Changer de place dans la même liste ne dit rien.
        let told = match (&from, &into) {
            (from, Some(into)) if from.as_ref() != Some(into) => {
                // La carte se déplie pour montrer ce qu'elle vient de recevoir.
                self.unfolded.borrow_mut().insert(into.clone());
                name(into).map(|parent| format!("Ticket rangé dans « {parent} »"))
            }
            (Some(from), None) => name(from).map(|parent| format!("Ticket sorti de « {parent} »")),
            _ => None,
        };
        self.attempt(
            MOVE_REFUSED,
            move |board| {
                let (id, landing) = (id.clone(), landing.clone());
                async move {
                    match landing {
                        Landing::Before { section, before } => {
                            board.place(&id, section, before.as_deref()).await
                        }
                        Landing::Inside(parent) => board.nest(&id, &parent).await,
                        Landing::Under { parent, before } => {
                            board.place_under(&id, &parent, before.as_deref()).await
                        }
                    }
                }
            },
            move |imp, landed| {
                if let (true, Some(told)) = (landed, &told) {
                    imp.toast.show(told, true);
                }
            },
        );
    }

    /// Montre un dépôt sans geste, pour une capture d'écran.
    #[cfg(debug_assertions)]
    fn preview_landing(&self, target: &str) {
        let Some((kind, id)) = target.split_once(':') else {
            return;
        };
        match kind {
            "inside" => self.show_landing(Some(Landing::Inside(id.to_owned())), None),
            "end" => {
                let section = section_named(id);
                let rows = self.section_rows(section);
                let y = self.spans(section, &rows).last().map_or(0.0, |span| span.1);
                let line = Line {
                    section,
                    y,
                    indent: 0.0,
                };
                self.show_landing(None, Some(line));
            }
            // Devant ce sous-ticket, dans sa carte dépliée.
            "under" => {
                for section in [Category::InProgress, Category::Todo] {
                    let list = self.list(section);
                    for row in self.rows() {
                        let lines = row.sub_lines();
                        let bounds = lines
                            .iter()
                            .find(|(sub, line)| sub == id && line.is_ancestor(list))
                            .and_then(|(_, line)| line.compute_bounds(list));
                        if let Some(bounds) = bounds {
                            let line = Line {
                                section,
                                y: f64::from(bounds.y()),
                                indent: f64::from(bounds.x()),
                            };
                            self.show_landing(None, Some(line));
                        }
                    }
                }
            }
            _ => {
                for section in [Category::InProgress, Category::Todo] {
                    let rows = self.section_rows(section);
                    let spans = self.spans(section, &rows);
                    if let Some(index) = rows.iter().position(|(row, _)| row == id) {
                        let line = Line {
                            section,
                            y: spans[index].0,
                            indent: 0.0,
                        };
                        self.show_landing(None, Some(line));
                    }
                }
            }
        }
    }

    /// Un fichier déposé sur le détail, ou collé, se joint au ticket montré.
    fn accept_files(&self) {
        let target = gtk::DropTarget::new(gdk::FileList::static_type(), gdk::DragAction::COPY);
        target.connect_enter(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            gdk::DragAction::empty(),
            move |_, _, _| {
                if imp.files.ticket().is_none() {
                    return gdk::DragAction::empty();
                }
                imp.file_drop.set_visible(true);
                gdk::DragAction::COPY
            }
        ));
        target.connect_leave(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.file_drop.set_visible(false)
        ));
        target.connect_drop(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            false,
            move |_, value, _, _| {
                imp.file_drop.set_visible(false);
                let Ok(dropped) = value.get::<gdk::FileList>() else {
                    return false;
                };
                imp.files.attach(dropped.files());
                true
            }
        ));
        self.detail_frame.add_controller(target);

        // Ctrl V, avant le champ qui a le focus : il garde un texte collé.
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, state| {
                let pastes = state.contains(gdk::ModifierType::CONTROL_MASK)
                    && matches!(key, gdk::Key::v | gdk::Key::V);
                if pastes && imp.paste_files() {
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            }
        ));
        self.obj().add_controller(keys);
    }

    /// Joint au ticket montré les fichiers ou l'image du presse-papiers.
    /// Renvoie faux s'il n'y en a pas, ou si un champ de saisie attend le
    /// texte qui les accompagne.
    fn paste_files(&self) -> bool {
        if self.files.ticket().is_none() {
            return false;
        }
        let clipboard = self.obj().clipboard();
        let formats = clipboard.formats();
        let has_files = formats.contains_type(gdk::FileList::static_type());
        let has_image = formats.contains_type(gdk::Texture::static_type());
        if !has_files && !has_image {
            return false;
        }
        let typing = self
            .obj()
            .root()
            .and_then(|root| root.focus())
            .is_some_and(|focus| focus.is::<gtk::Text>() || focus.is::<gtk::TextView>());
        if typing && formats.contains_type(glib::Type::STRING) {
            return false;
        }
        let files = self.files.clone();
        glib::spawn_future_local(async move {
            if has_files {
                let read = clipboard
                    .read_value_future(gdk::FileList::static_type(), glib::Priority::DEFAULT)
                    .await;
                if let Ok(list) = read.and_then(|value| {
                    value.get::<gdk::FileList>().map_err(|error| {
                        glib::Error::new(gio::IOErrorEnum::Failed, &error.to_string())
                    })
                }) {
                    files.attach(list.files());
                }
            } else if let Ok(Some(texture)) = clipboard.read_texture_future().await {
                files.attach_texture(texture);
            }
        });
        true
    }

    fn accept_finish_drop(&self) {
        let target = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        target.connect_drop(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            false,
            move |_, value, _, _| {
                let Ok(id) = value.get::<String>() else {
                    return false;
                };
                imp.end_drag();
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
        self.find_open(&id)
    }

    /// Un ticket ouvert ou l'un de ses sous-tickets, à tous les niveaux.
    fn find_open(&self, id: &str) -> Option<TicketData> {
        self.open_tickets()
            .find_map(|ticket| ticket.find(id).cloned())
    }

    /// La carte du premier niveau qui est ce ticket, ou qui le contient.
    fn card_of(&self, id: &str) -> Option<TicketData> {
        self.open_tickets().find(|ticket| ticket.find(id).is_some())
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
        // Ouvrir un sous-ticket déplie la carte qui le contient.
        if let Some(card) = id.as_deref().and_then(|id| self.card_of(id))
            && Some(&card.id) != id.as_ref()
            && self.unfolded.borrow_mut().insert(card.id.clone())
        {
            for row in self.rows().iter().filter(|row| row.ticket_id() == card.id) {
                row.set_unfolded(true);
            }
        }
        if let (Some(id), Some(opened)) = (&id, &*self.opened.borrow()) {
            opened(id);
        }
        self.selected.replace(id);
        self.refresh();
    }

    /// Marque la ligne du ticket ouvert dans le détail : sa carte, ou la
    /// ligne du sous-ticket qui est ce ticket ou qui le contient.
    fn mark_row(&self, row: &TicketRow) {
        let id = row.ticket_id();
        let selected = self.selected.borrow().clone();
        row.set_selected(selected.as_deref() == Some(id.as_str()));
        let sub = selected
            .as_deref()
            .filter(|selected| *selected != id)
            .and_then(|selected| {
                let card = self.find_open(&id)?;
                let sub = card.subs.iter().find(|sub| sub.find(selected).is_some())?;
                Some(sub.id.clone())
            });
        row.set_selected_sub(sub.as_deref());
    }

    /// Met à jour les compteurs, la sélection et le détail. Si le ticket
    /// sélectionné n'est plus ouvert, son parent prend sa place, sinon celui
    /// qui le suivait s'il vient d'être supprimé, sinon le premier de la
    /// liste.
    fn refresh(&self) {
        let board = self.board();
        self.doing_count
            .set_label(&board.doing().n_items().to_string());
        self.todo_count
            .set_label(&board.todo().n_items().to_string());

        let wanted = self.wanted.borrow().clone();
        if let Some(wanted) = wanted.filter(|wanted| self.find_open(wanted).is_some()) {
            self.selected.replace(Some(wanted));
        }
        let parent = self.shown_parent.borrow().clone();
        let successor = self.successor.borrow().clone();
        let ticket = self
            .selected_ticket()
            .or_else(|| parent.and_then(|parent| self.find_open(&parent)))
            .or_else(|| successor.and_then(|next| self.find_open(&next)))
            .or_else(|| self.open_tickets().next());
        self.selected
            .replace(ticket.as_ref().map(|ticket| ticket.id.clone()));
        for row in self.rows() {
            self.mark_row(&row);
        }
        match ticket {
            Some(ticket) => {
                self.show_detail(&ticket);
                self.files.show(Some(&ticket.id));
                self.detail_stack.set_visible_child_name("ticket");
            }
            None => {
                self.files.show(None);
                self.detail_stack.set_visible_child_name("empty");
            }
        }
    }

    fn show_detail(&self, ticket: &TicketData) {
        // Un autre ticket : ce qui était en cours de modification est abandonné.
        if self.shown.replace(Some(ticket.id.clone())).as_ref() != Some(&ticket.id) {
            self.title_stack.set_visible_child_name("read");
            self.body_stack.set_visible_child_name("read");
        }
        self.fill_menus(ticket);
        self.shown_parent.replace(ticket.parent.clone());
        let parent = ticket
            .parent
            .as_deref()
            .and_then(|parent| self.find_open(parent));
        if let Some(parent) = &parent {
            self.parent_label.set_label(&parent.name);
            self.parent_button
                .set_action_target_value(Some(&parent.id.to_variant()));
        }
        self.parent_button.set_visible(parent.is_some());
        self.detail_title.set_label(&ticket.name);
        self.status_label.set_label(ticket.category.label());
        self.status_button
            .set_tooltip_text(Some(match ticket.category {
                Category::Todo => "Passer en cours",
                _ => "Remettre à faire",
            }));
        // Le rond termine un ticket, et coche ou décoche un sous-ticket.
        let done = ticket.is_done();
        let check = match (done, parent.is_some()) {
            (true, _) => "Décocher",
            (false, true) => "Cocher",
            (false, false) => "Terminer",
        };
        self.detail_check.set_icon_name(if done {
            "ph-check-circle-symbolic"
        } else {
            "ph-circle-symbolic"
        });
        self.detail_check.set_tooltip_text(Some(check));
        self.detail_check
            .update_property(&[gtk::accessible::Property::Label(&format!(
                "{check} « {} »",
                ticket.name
            ))]);
        if done {
            self.detail_check.add_css_class("done");
        } else {
            self.detail_check.remove_css_class("done");
        }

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

        let body = ticket.body.as_deref().unwrap_or_default();
        self.body_text.show(body);
        // Un texte sans rien à afficher (des blancs, un commentaire) compte
        // comme une description absente : il reste de quoi cliquer.
        let written = self.body_text.first_child().is_some();
        self.body_text.set_visible(written);
        self.body_none.set_visible(!written);

        clear(&self.subs_box);
        for sub in &ticket.subs {
            let line = sub_ticket(sub);
            self.make_draggable(&line, &sub.id);
            self.subs_box.append(&line);
        }
    }

    /* ───────────── Confirmation ───────────── */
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

    use serde_json::{Value, json};
    use wiremock::matchers::{body_json, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::services::board::tests::{PROJECT, id, mount_project, ticket, tickets};
    use crate::services::session::tests::{
        MemoryStore, lone_server, on_gtk_loop, prepare, server, session, stop,
    };

    const TODO: &str = "00000000-0000-4000-8000-000000000001";
    const DOING: &str = "00000000-0000-4000-8000-000000000002";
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
            assert_eq!(description(imp), ["La palette."]);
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
            assert_eq!(description(imp), ["Ajouter une description"]);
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

    #[gtk::test]
    fn a_ticket_created_by_its_title_is_told_and_can_be_undone() {
        let api = prepare(async {
            let api = server().await;
            mount_project(&api).await;
            Mock::given(method("POST"))
                .and(path(format!("/v1/projects/{PROJECT}/tickets")))
                .and(body_json(json!({ "name": "Sauvegarde", "statusId": TODO })))
                .respond_with(ResponseTemplate::new(201).set_body_json(ticket(
                    9,
                    "Sauvegarde",
                    TODO,
                    2,
                    json!({}),
                )))
                .expect(1)
                .mount(&api)
                .await;
            Mock::given(method("DELETE"))
                .and(path(format!("/v1/tickets/{}", id(9))))
                .respond_with(ResponseTemplate::new(204))
                .expect(1)
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            // Chaque ticket ouvert dans le détail est signalé.
            let opened = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
            tab.connect_opened({
                let opened = opened.clone();
                move |ticket| opened.borrow_mut().push(ticket.to_owned())
            });

            // Le titre vient de la palette : aucune saisie ne s'ouvre.
            tab.create("Sauvegarde");
            until(async || imp.toast.is_shown()).await;
            assert!(!shown(&imp.todo_entry));
            assert_eq!(imp.toast.text(), "Ticket créé");
            assert!(imp.toast.offers_undo());
            assert_eq!(*opened.borrow(), [id(9)]);

            imp.toast.undo();
            let deleted = async || {
                let requests = api.received_requests().await.unwrap_or_default();
                requests
                    .iter()
                    .any(|request| request.method.as_str() == "DELETE")
            };
            until(deleted).await;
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

    /// La description affichée : le texte de chacun de ses blocs, ou
    /// l'invitation à en écrire une.
    fn description(imp: &TicketsTab) -> Vec<String> {
        fn texts(widget: &gtk::Widget, found: &mut Vec<String>) {
            match widget.downcast_ref::<gtk::Label>() {
                Some(label) => found.push(label.text().to_string()),
                None => {
                    let mut child = widget.first_child();
                    while let Some(current) = child {
                        texts(&current, found);
                        child = current.next_sibling();
                    }
                }
            }
        }
        if imp.body_none.is_visible() {
            return vec![imp.body_none.label().to_string()];
        }
        let mut found = Vec::new();
        texts(imp.body_text.upcast_ref(), &mut found);
        found
    }

    #[gtk::test]
    fn the_description_is_read_formatted_and_written_in_markdown() {
        const WRITTEN: &str =
            "La palette.\n\n## À couvrir\n\n- Les **projets**\n- Le raccourci `Ctrl K`";
        let api = prepare(async {
            let api = server().await;
            // Avant les tickets du projet : la première réponse l'emporte.
            Mock::given(method("GET"))
                .and(path(format!("/v1/projects/{PROJECT}/tickets")))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([ticket(
                    5,
                    "Palette Ctrl K",
                    DOING,
                    0,
                    json!({ "body": WRITTEN }),
                )])))
                .mount(&api)
                .await;
            mount_project(&api).await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            // Lue : chaque bloc a sa forme, et les signes n'y sont plus.
            assert_eq!(
                description(imp),
                [
                    "La palette.",
                    "À couvrir",
                    "Les projets",
                    "Le raccourci Ctrl K"
                ]
            );

            // Saisie : le texte du champ est le Markdown, avec ses signes.
            act(&tab, "tickets.edit-body", None);
            let buffer = imp.body_view.buffer();
            let (start, end) = buffer.bounds();
            assert_eq!(buffer.text(&start, &end, false), WRITTEN);
            let tagged = |text: &str, name: &str| {
                let at = WRITTEN.chars().count()
                    - WRITTEN[WRITTEN.find(text).expect("ce texte")..]
                        .chars()
                        .count();
                let tag = buffer.tag_table().lookup(name).expect("l'étiquette existe");
                buffer
                    .iter_at_offset(i32::try_from(at).expect("un rang court"))
                    .has_tag(&tag)
            };
            assert!(tagged("## À", "md-sign") && tagged("À couvrir", "md-h2"));
            assert!(tagged("- Les", "md-bullet"));
            assert!(tagged("projets", "md-strong") && tagged("Ctrl K", "md-code"));
            assert!(!tagged("La palette", "md-strong"));
        });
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
            // Le champ se referme une fois le titre accepté.
            until(async || imp.title_stack.visible_child_name().as_deref() == Some("read")).await;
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
            assert_eq!(description(imp), ["La palette."]);

            act(&tab, "tickets.edit-body", None);
            imp.body_view
                .buffer()
                .set_text("Ouvre un projet ou un ticket.\n");
            act(&tab, "tickets.save-body", None);
            until(async || imp.body_stack.visible_child_name().as_deref() == Some("read")).await;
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
    fn a_wanted_ticket_is_shown_once_the_tickets_are_read() {
        let api = prepare(async {
            let api = server().await;
            mount_project(&api).await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            // Sans rien demander, le premier ticket en cours est montré.
            assert_eq!(imp.selected.borrow().clone(), Some(id(5)));

            // Choisi sur la carte du projet, le ticket attend la lecture.
            tab.want(&id(2));
            imp.board().open(PROJECT).await;
            assert_eq!(imp.selected.borrow().clone(), Some(id(2)));
            assert_eq!(imp.detail_title.label(), "Version 1.0");
            assert!(imp.wanted.borrow().is_none());

            // Un ticket qui n'est plus ouvert laisse la place au premier.
            tab.want(&id(8));
            imp.board().open(PROJECT).await;
            assert_eq!(imp.selected.borrow().clone(), Some(id(5)));
            assert!(imp.wanted.borrow().is_none());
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
    fn a_refused_change_keeps_what_was_typed() {
        // Aucune route n'accepte la modification.
        let api = prepare(async {
            let api = server().await;
            mount_project(&api).await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            act(&tab, "tickets.edit-title", None);
            imp.title_entry.set_text("Refusé");
            imp.title_entry.emit_activate();
            assert!(!imp.title_entry.is_sensitive());
            until(async || imp.title_entry.is_sensitive()).await;
            assert_eq!(
                imp.title_stack.visible_child_name().as_deref(),
                Some("edit")
            );
            assert_eq!(imp.title_entry.text(), "Refusé");

            act(&tab, "tickets.edit-body", None);
            imp.body_view.buffer().set_text("Refusée aussi.");
            act(&tab, "tickets.save-body", None);
            until(async || imp.body_edit.is_sensitive()).await;
            assert_eq!(imp.body_stack.visible_child_name().as_deref(), Some("edit"));
            assert_eq!(ui::text_edit::content(&imp.body_view), "Refusée aussi.");
        });
    }

    #[test]
    fn the_pointer_lands_before_or_after_the_row_it_is_over() {
        let spans = [(0.0, 40.0), (40.0, 100.0), (100.0, 140.0)];
        // La moitié haute d'une ligne insère devant elle, la basse derrière.
        assert_eq!(landing_at(&spans, 10.0), (0, Some(0)));
        assert_eq!(landing_at(&spans, 30.0), (1, Some(0)));
        assert_eq!(landing_at(&spans, 60.0), (1, Some(1)));
        assert_eq!(landing_at(&spans, 90.0), (2, Some(1)));
        // Sous la dernière ligne : à la fin. Sans ligne : au début.
        assert_eq!(landing_at(&spans, 200.0), (3, None));
        assert_eq!(landing_at(&[], 12.0), (0, None));
    }

    /// Les corps des déplacements reçus par le faux serveur.
    async fn moves(api: &MockServer) -> Vec<serde_json::Value> {
        let requests = api.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.url.path().ends_with("/move"))
            .filter_map(|request| request.body_json().ok())
            .collect()
    }

    /// Un faux serveur qui accepte tout déplacement et toute suppression.
    async fn movable_server() -> MockServer {
        let api = server().await;
        mount_project(&api).await;
        Mock::given(method("POST"))
            .and(wiremock::matchers::path_regex("^/v1/tickets/[^/]+/move$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(ticket(
                1,
                "Déplacé",
                TODO,
                0,
                json!({}),
            )))
            .mount(&api)
            .await;
        Mock::given(method("DELETE"))
            .and(wiremock::matchers::path_regex("^/v1/tickets/[^/]+$"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&api)
            .await;
        api
    }

    #[gtk::test]
    fn a_sub_ticket_opens_like_a_ticket() {
        let api = prepare(movable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            assert!(!imp.parent_button.is_visible());

            // « Installation », sous-ticket de « Version 1.0 ».
            act(&tab, "tickets.select", Some(&id(4)));
            assert_eq!(imp.detail_title.label(), "Installation");
            assert!(imp.parent_button.is_visible());
            assert_eq!(imp.parent_label.label(), "Version 1.0");
            assert_eq!(imp.status_label.label(), "À faire");

            // Sa carte se déplie et marque sa ligne, pas elle-même.
            assert!(imp.unfolded.borrow().contains(&id(2)));
            let card = imp
                .rows()
                .into_iter()
                .find(|row| row.ticket_id() == id(2))
                .expect("la carte du parent est affichée");
            assert!(!card.has_css_class("selected"));
            let marked: Vec<_> = card
                .sub_lines()
                .into_iter()
                .filter(|(_, line)| line.has_css_class("selected"))
                .map(|(sub, _)| sub)
                .collect();
            assert_eq!(marked, [id(4)]);

            // Un sous-ticket coché s'ouvre aussi, sans bouton « Terminer ».
            act(&tab, "tickets.select", Some(&id(3)));
            assert_eq!(imp.status_label.label(), "Terminé");
            assert!(imp.detail_check.has_css_class("done"));
            assert_eq!(imp.detail_check.tooltip_text().as_deref(), Some("Décocher"));

            // Le rappel du parent y ramène.
            act(&tab, "tickets.select", Some(&id(2)));
            assert_eq!(imp.detail_title.label(), "Version 1.0");
            assert!(!imp.parent_button.is_visible());
        });
    }

    #[gtk::test]
    fn a_card_lands_in_a_section_or_inside_another_card() {
        let api = prepare(movable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // « Pièces jointes » devant « Palette Ctrl K », dans En cours.
            imp.land(
                id(1),
                Landing::Before {
                    section: Category::InProgress,
                    before: Some(id(5)),
                },
            );
            until(async || moves(&api).await.len() == 1).await;
            assert!(!imp.toast.is_shown());

            // Tenue sur « Version 1.0 », elle en devient un sous-ticket.
            imp.land(id(1), Landing::Inside(id(2)));
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Ticket rangé dans « Version 1.0 »");
            assert!(imp.toast.offers_undo());
            assert!(imp.unfolded.borrow().contains(&id(2)));

            // Un sous-ticket déposé dans une section quitte son parent.
            imp.land(
                id(4),
                Landing::Before {
                    section: Category::Todo,
                    before: None,
                },
            );
            until(async || imp.toast.text() == "Ticket sorti de « Version 1.0 »").await;

            assert_eq!(
                moves(&api).await,
                [
                    json!({ "statusId": DOING, "position": 0 }),
                    json!({ "parentId": id(2) }),
                    json!({ "statusId": TODO, "parentId": null, "position": 3 }),
                ]
            );
        });
    }

    #[gtk::test]
    fn a_card_lands_between_the_sub_tickets_of_a_card() {
        let api = prepare(movable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // « Installation » change de place dans « Version 1.0 » : rien à dire.
            imp.land(
                id(4),
                Landing::Under {
                    parent: id(2),
                    before: None,
                },
            );
            until(async || moves(&api).await.len() == 1).await;
            assert!(!imp.toast.is_shown());

            // « Pièces jointes » y entre, devant « Installation ».
            imp.land(
                id(1),
                Landing::Under {
                    parent: id(2),
                    before: Some(id(4)),
                },
            );
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Ticket rangé dans « Version 1.0 »");
            assert!(imp.toast.offers_undo());
            assert!(imp.unfolded.borrow().contains(&id(2)));
            assert_eq!(
                moves(&api).await,
                [
                    json!({ "position": 0 }),
                    json!({ "parentId": id(2), "position": 0 }),
                ]
            );
        });
    }

    #[gtk::test]
    fn the_end_of_a_drag_leaves_no_mark() {
        let api = prepare(movable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            act(&tab, "tickets.unfold", Some(&id(2)));
            let card = imp
                .rows()
                .into_iter()
                .find(|row| row.ticket_id() == id(2))
                .expect("la carte est affichée");
            let lines = card.sub_lines();

            // Un glisser resté en plan : la carte, sa ligne, la zone et le trait.
            imp.dragged.replace(Some(id(4)));
            card.add_css_class("dragging");
            lines[0].1.add_css_class("dragging");
            imp.drop_zone.set_visible(true);
            imp.show_landing(
                Some(Landing::Inside(id(2))),
                Some(Line {
                    section: Category::Todo,
                    y: 40.0,
                    indent: 0.0,
                }),
            );
            assert!(imp.todo_line.is_visible() && card.has_css_class("drop-inside"));

            imp.end_drag();
            assert!(imp.dragged.borrow().is_none() && imp.landing.borrow().is_none());
            assert!(!card.has_css_class("dragging") && !card.has_css_class("drop-inside"));
            assert!(!lines[0].1.has_css_class("dragging"));
            assert!(!imp.todo_line.is_visible() && !imp.drop_zone.is_visible());
        });
    }

    #[gtk::test]
    fn deleting_a_ticket_is_sent_once_confirmed() {
        let api = prepare(movable_server());
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            act(&tab, "tickets.delete", Some(&id(5)));
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Ticket supprimé");
            assert!(!imp.toast.offers_undo());

            let requests = api.received_requests().await.unwrap_or_default();
            let deleted: Vec<_> = requests
                .iter()
                .filter(|request| request.method.as_str() == "DELETE")
                .map(|request| request.url.path().to_owned())
                .collect();
            assert_eq!(deleted, [format!("/v1/tickets/{}", id(5))]);
        });
    }

    #[gtk::test]
    fn the_first_reading_shows_contours_then_the_tickets_arrive() {
        let api = prepare(async {
            let api = server().await;
            mount_project(&api).await;
            api
        });
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            let board = Board::new(&session);
            let tab: super::super::TicketsTab = glib::Object::new();
            tab.setup(&board);
            let imp = tab.imp();
            assert_eq!(imp.stack.visible_child_name().as_deref(), Some("loading"));
            assert!(imp.contours.first_child().is_some());

            board.open(PROJECT).await;
            assert_eq!(imp.stack.visible_child_name().as_deref(), Some("board"));
            let arrived = imp.stack.visible_child().expect("le tableau est montré");
            assert!(arrived.has_css_class("arrive-a") || arrived.has_css_class("arrive-b"));

            // Relus, les tickets restent en place : rien n'arrive de nouveau.
            let classes = arrived.css_classes();
            board.reread().await;
            assert_eq!(imp.stack.visible_child_name().as_deref(), Some("board"));
            assert_eq!(arrived.css_classes(), classes);
        });
    }

    #[gtk::test]
    fn tickets_never_read_show_the_eclipse_when_the_server_is_silent() {
        let api = prepare(lone_server());
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            session.restore().await;
            stop(api);
            let board = Board::new(&session);
            let tab: super::super::TicketsTab = glib::Object::new();
            tab.setup(&board);
            board.open(PROJECT).await;

            let imp = tab.imp();
            assert_eq!(imp.stack.visible_child_name().as_deref(), Some("failed"));
            assert!(board.link().offline());
            // Le bouton de l'éclipse suit l'essai en cours.
            assert!(!imp.eclipse.retrying());
            let trial = glib::spawn_future_local(async move { session.retry().await });
            until(async || imp.eclipse.retrying()).await;
            assert!(!trial.await.expect("l'essai va au bout"));
            assert!(!imp.eclipse.retrying());
            assert_eq!(imp.stack.visible_child_name().as_deref(), Some("failed"));
        });
    }

    #[gtk::test]
    fn a_refused_action_is_named_and_can_be_tried_again_when_the_server_is_silent() {
        let api = prepare(async {
            let api = lone_server().await;
            mount_project(&api).await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();

            // Le faux serveur ne connaît pas la route : un refus définitif.
            act(&tab, "tickets.finish", Some(&id(1)));
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Le ticket n'a pas été terminé");
            assert!(imp.toast.refuses() && !imp.toast.offers_retry());
            // Le ticket est resté à faire.
            assert_eq!(imp.board().todo().n_items(), 2);
            imp.toast.close();
            assert!(!imp.toast.is_shown());

            // Le serveur s'arrête : la même action peut être refaite.
            stop(api);
            act(&tab, "tickets.finish", Some(&id(1)));
            until(async || imp.toast.is_shown()).await;
            assert_eq!(imp.toast.text(), "Le ticket n'a pas été terminé");
            assert!(imp.toast.offers_retry());
            assert!(imp.board().link().offline());

            // « Réessayer » efface le message, puis le serveur se tait encore.
            imp.toast.retry();
            assert!(!imp.toast.is_shown());
            until(async || imp.toast.is_shown()).await;
            assert!(imp.toast.offers_retry());
        });
    }

    #[test]
    fn the_warning_counts_the_sub_tickets_that_leave() {
        assert_eq!(delete_warning(0), "C'est définitif.");
        assert_eq!(
            delete_warning(1),
            "Son sous-ticket part avec lui. C'est définitif."
        );
        assert_eq!(
            delete_warning(3),
            "Ses 3 sous-tickets partent avec lui. C'est définitif."
        );
    }

    #[gtk::test]
    fn the_next_ticket_opens_after_a_deletion() {
        // Les tickets sont lus une fois entiers, puis sans « Pièces jointes ».
        let api = prepare(async {
            let api = server().await;
            let left: Vec<Value> = tickets()
                .as_array()
                .expect("une liste de tickets")
                .iter()
                .filter(|ticket| ticket["id"] != json!(id(1)))
                .cloned()
                .collect();
            let route = format!("/v1/projects/{PROJECT}/tickets");
            Mock::given(method("GET"))
                .and(path(route.clone()))
                .respond_with(ResponseTemplate::new(200).set_body_json(tickets()))
                .up_to_n_times(1)
                .mount(&api)
                .await;
            Mock::given(method("GET"))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(left))
                .mount(&api)
                .await;
            mount_project(&api).await;
            Mock::given(method("DELETE"))
                .and(wiremock::matchers::path_regex("^/v1/tickets/[^/]+$"))
                .respond_with(ResponseTemplate::new(204))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            let tab = tab(&api).await;
            let imp = tab.imp();
            // En cours d'abord, puis à faire : le suivant, sinon le précédent.
            assert_eq!(imp.next_after(&id(5)), Some(id(1)));
            assert_eq!(imp.next_after(&id(1)), Some(id(2)));
            assert_eq!(imp.next_after(&id(2)), Some(id(1)));
            // Un sous-ticket laisse la place à son parent.
            assert_eq!(imp.next_after(&id(4)), None);

            imp.select(Some(id(1)));
            assert_eq!(imp.detail_title.label(), "Pièces jointes");
            act(&tab, "tickets.delete", Some(&id(1)));
            until(async || imp.toast.is_shown()).await;
            // Pas le premier de la liste, « Palette Ctrl K » : le suivant.
            assert_eq!(imp.detail_title.label(), "Version 1.0");
            assert!(imp.successor.borrow().is_none());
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
