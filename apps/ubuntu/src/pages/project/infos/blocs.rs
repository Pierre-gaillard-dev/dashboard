//! Le contenu de la page : ses blocs, qui se réordonnent en les glissant et
//! se suppriment. Un bloc ne s'ouvre pas encore.

use gtk::prelude::*;
use gtk::{gdk, glib};

use super::imp::{FAILURE, InfosTab, Job, clear};
use crate::models::{ProjectBloc, ProjectInfo};

/// L'icône et le nom d'un type de bloc.
fn kind(kind: &str) -> (&'static str, &'static str) {
    match kind {
        "video" => ("ph-play-symbolic", "Vidéo"),
        "demo" => ("ph-browser-symbolic", "Démo"),
        "carousel" => ("ph-image-symbolic", "Images"),
        _ => ("ph-text-align-left-symbolic", "Texte"),
    }
}

/// Les blocs une fois celui de rang `from` posé au rang `to`.
pub(super) fn moved(mut blocs: Vec<ProjectBloc>, from: usize, to: usize) -> Vec<ProjectBloc> {
    if from < blocs.len() {
        let bloc = blocs.remove(from);
        blocs.insert(to.min(blocs.len()), bloc);
    }
    blocs
}

impl InfosTab {
    fn rank(&self, id: &str) -> Option<usize> {
        self.info
            .borrow()
            .blocs
            .iter()
            .position(|bloc| bloc.id == id)
    }

    /// Pose un bloc à un autre rang : la page le montre, puis l'API
    /// l'enregistre.
    pub(super) fn move_bloc(&self, id: &str, to: usize) {
        let Some(from) = self.rank(id) else {
            return;
        };
        let mut info = self.info.borrow().clone();
        let to = to.min(info.blocs.len().saturating_sub(1));
        if from == to {
            return;
        }
        info.blocs = moved(info.blocs, from, to);
        self.fill(&info);
        self.enqueue(Job::MoveBloc {
            bloc: id.to_owned(),
            to,
        });
    }

    /// Supprime un bloc. Le toast propose de le recréer.
    pub(super) fn delete_bloc(&self, id: &str) {
        let (Some((projects, project)), Some(rank)) = (self.target(), self.rank(id)) else {
            return;
        };
        let mut info = self.info.borrow().clone();
        let bloc = info.blocs.remove(rank);
        self.fill(&info);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let deleted = projects.delete_bloc(&bloc.id).await;
                if !imp.shows(&project) {
                    return;
                }
                if !deleted {
                    imp.toast.show(FAILURE, false, false);
                    imp.reload();
                    return;
                }
                // Un carrousel ne se recrée pas : l'API n'en accepte pas encore.
                let undo = bloc.kind != "carousel";
                imp.removed.replace(undo.then_some((bloc, rank)));
                imp.toast.show("Bloc supprimé", undo, true);
            }
        ));
    }

    /// « Annuler » après une suppression : le bloc est recréé à son rang,
    /// avec ses textes.
    pub(super) fn restore_bloc(&self) {
        let (Some((projects, project)), Some((bloc, rank))) = (self.target(), self.removed.take())
        else {
            return;
        };
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let restored = projects.restore_bloc(&project, &bloc, rank).await;
                if !imp.shows(&project) {
                    return;
                }
                if !restored {
                    imp.toast.show("L'annulation n'a pas abouti", false, false);
                }
                imp.reload();
            }
        ));
    }

    pub(super) fn fill_blocs(&self, info: &ProjectInfo) {
        clear(&self.blocs);
        for (rank, bloc) in info.blocs.iter().enumerate() {
            self.blocs.append(&self.bloc_row(bloc, rank));
        }
        self.blocs_block.set_visible(!info.blocs.is_empty());
    }

    /// La ligne d'un bloc : sa poignée, son type, son titre et sa corbeille.
    /// Elle se glisse sur une autre ligne pour prendre son rang.
    fn bloc_row(&self, bloc: &ProjectBloc, rank: usize) -> gtk::Box {
        let (icon, kind) = kind(&bloc.kind);
        let handle = gtk::Image::from_icon_name("ph-dots-six-vertical-symbolic");
        handle.add_css_class("handle");
        handle.set_tooltip_text(Some("Glisser pour déplacer"));
        let name = gtk::Label::builder()
            .label(&bloc.title)
            .xalign(0.0)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        name.add_css_class("name");
        let kind = gtk::Label::new(Some(kind));
        kind.add_css_class("t-caption");
        kind.add_css_class("muted");
        let remove = gtk::Button::builder()
            .icon_name("ph-trash-symbolic")
            .tooltip_text("Supprimer")
            .build();
        remove.add_css_class("btn-quiet");
        remove.add_css_class("remove");
        remove.update_property(&[gtk::accessible::Property::Label(&format!(
            "Supprimer {}",
            bloc.title
        ))]);

        let row = gtk::Box::default();
        row.add_css_class("bloc");
        row.set_widget_name(&bloc.id);
        row.append(&handle);
        row.append(&gtk::Image::from_icon_name(icon));
        row.append(&name);
        row.append(&kind);
        row.append(&remove);

        let id = bloc.id.clone();
        remove.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.delete_bloc(&id)
        ));

        let drag = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let id = bloc.id.clone();
        drag.connect_prepare(move |_, _, _| Some(gdk::ContentProvider::for_value(&id.to_value())));
        drag.connect_drag_begin(glib::clone!(
            #[weak]
            row,
            move |drag, _| {
                drag.set_icon(Some(&gtk::WidgetPaintable::new(Some(&row))), 0, 0);
                row.add_css_class("dragged");
            }
        ));
        drag.connect_drag_end(glib::clone!(
            #[weak]
            row,
            move |_, _, _| row.remove_css_class("dragged")
        ));
        row.add_controller(drag);

        // Le bloc glissé prend le rang de la ligne visée : le trait est du
        // côté où il se posera.
        let drop = gtk::DropTarget::new(glib::Type::STRING, gdk::DragAction::MOVE);
        drop.connect_enter(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[weak]
            row,
            #[upgrade_or]
            gdk::DragAction::empty(),
            move |drop, _, _| {
                let from = drop
                    .value()
                    .and_then(|value| value.get::<String>().ok())
                    .and_then(|id| imp.rank(&id));
                match from {
                    Some(from) if from < rank => row.add_css_class("drop-after"),
                    Some(from) if from > rank => row.add_css_class("drop-before"),
                    _ => {}
                }
                gdk::DragAction::MOVE
            }
        ));
        drop.connect_leave(glib::clone!(
            #[weak]
            row,
            move |_| {
                row.remove_css_class("drop-after");
                row.remove_css_class("drop-before");
            }
        ));
        drop.connect_drop(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            #[upgrade_or]
            false,
            move |_, value, _, _| {
                let Ok(id) = value.get::<String>() else {
                    return false;
                };
                imp.move_bloc(&id, rank);
                true
            }
        ));
        row.add_controller(drop);
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bloc(id: &str) -> ProjectBloc {
        ProjectBloc {
            id: id.to_owned(),
            title: id.to_owned(),
            kind: "text".to_owned(),
            integration_url: None,
            texts: Vec::new(),
        }
    }

    fn order(blocs: Vec<ProjectBloc>) -> String {
        blocs.iter().map(|bloc| bloc.id.as_str()).collect()
    }

    #[test]
    fn a_moved_bloc_takes_the_rank_it_is_dropped_on() {
        let blocs = || vec![bloc("a"), bloc("b"), bloc("c"), bloc("d")];
        assert_eq!(order(moved(blocs(), 0, 2)), "bcad");
        assert_eq!(order(moved(blocs(), 3, 0)), "dabc");
        assert_eq!(order(moved(blocs(), 1, 1)), "abcd");
        // Un rang hors de la liste est ramené à la fin ; un bloc inconnu ne bouge rien.
        assert_eq!(order(moved(blocs(), 0, 9)), "bcda");
        assert_eq!(order(moved(blocs(), 9, 0)), "abcd");
    }
}
