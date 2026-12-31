//! Le contenu de la page : ses blocs, qui se réordonnent en les glissant,
//! se suppriment, et s'écrivent dans leur fenêtre. Un bloc ajouté n'existe
//! qu'ici tant que sa fenêtre ne l'a pas enregistré.

use adw::prelude::*;
use gtk::subclass::prelude::ObjectSubclassExt;
use gtk::{gdk, glib};

use super::super::bloc::BlocDialog;
use super::imp::{InfosTab, Job, clear};
use crate::models::{BlocDraft, ProjectBloc, ProjectInfo};
use crate::pages::attempt::refuse;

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
                    let again = glib::clone!(
                        #[weak]
                        imp,
                        move || imp.delete_bloc(&bloc.id)
                    );
                    refuse(
                        &projects.link(),
                        &imp.toast,
                        "Le bloc n'a pas été supprimé",
                        again,
                    );
                    imp.revert();
                    imp.reload();
                    return;
                }
                imp.settled();
                // Un carrousel ne se recrée pas : l'API n'en accepte pas encore.
                let undo = bloc.kind != "carousel";
                imp.finish_undo.replace(None);
                imp.removed.replace(undo.then_some((bloc, rank)));
                imp.toast.show("Bloc supprimé", undo);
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
                    let again = glib::clone!(
                        #[weak]
                        imp,
                        move || {
                            imp.removed.replace(Some((bloc.clone(), rank)));
                            imp.restore_bloc();
                        }
                    );
                    refuse(
                        &projects.link(),
                        &imp.toast,
                        "Le bloc n'a pas été remis",
                        again,
                    );
                }
                imp.reload();
            }
        ));
    }

    /* ───────────── Fenêtre d'un bloc et saisies gardées ───────────── */

    /// La saisie gardée pour ce bloc du projet affiché.
    fn draft(&self, id: &str) -> Option<BlocDraft> {
        let project = self.project.borrow();
        self.drafts
            .borrow()
            .iter()
            .find(|(owner, draft)| Some(owner) == project.as_ref() && draft.id == id)
            .map(|(_, draft)| draft.clone())
    }

    /// Garde une saisie, ou l'oublie si `draft` est absent.
    fn keep_draft(&self, project: &str, id: &str, draft: Option<BlocDraft>) {
        let mut drafts = self.drafts.borrow_mut();
        let place = drafts
            .iter()
            .position(|(owner, kept)| owner == project && kept.id == id);
        match (place, draft) {
            (Some(place), Some(draft)) => drafts[place].1 = draft,
            (Some(place), None) => {
                drafts.remove(place);
            }
            (None, Some(draft)) => drafts.push((project.to_owned(), draft)),
            (None, None) => {}
        }
    }

    /// Les langues de la page, le français d'abord.
    fn languages(&self) -> Vec<String> {
        let info = self.info.borrow();
        info.texts
            .iter()
            .map(|text| text.language.clone())
            .collect()
    }

    /// « Ajouter un bloc » : un bloc vide de ce type s'ouvre. Il n'est créé
    /// qu'à l'enregistrement.
    pub(super) fn add_bloc(&self, kind: &str) {
        self.add_bloc_button.popdown();
        if let Some(id) = self.new_bloc(kind) {
            self.open_bloc(&id);
        }
    }

    /// Ajoute un bloc vide à la liste, sous un identifiant de passage.
    pub(super) fn new_bloc(&self, kind: &str) -> Option<String> {
        let (_, project) = self.target()?;
        let number = self.added.get() + 1;
        self.added.set(number);
        let draft = BlocDraft::new(&format!("nouveau-{number}"), kind, &self.languages());
        let id = draft.id.clone();
        self.keep_draft(&project, &id, Some(draft));
        self.fill_blocs(&self.info.borrow().clone());
        Some(id)
    }

    /// Ouvre la fenêtre d'un bloc, sur sa saisie gardée s'il y en a une.
    pub(super) fn open_bloc(&self, id: &str) {
        if let Some(dialog) = self.bloc_dialog(id) {
            dialog.present(Some(&*self.obj()));
        }
    }

    pub(super) fn bloc_dialog(&self, id: &str) -> Option<BlocDialog> {
        let (projects, project) = self.target()?;
        let saved = self
            .info
            .borrow()
            .blocs
            .iter()
            .find(|bloc| bloc.id == id)
            .cloned();
        let draft = self.draft(id).or_else(|| {
            saved
                .as_ref()
                .map(|bloc| BlocDraft::of(bloc, &self.languages()))
        })?;
        let dialog = BlocDialog::new(&projects, &project, draft, saved);

        let (owner, bloc) = (project.clone(), id.to_owned());
        dialog.connect_draft_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |draft, dirty| imp.keep_draft(&owner, &bloc, dirty.then(|| draft.clone()))
        ));
        let (owner, bloc) = (project.clone(), id.to_owned());
        dialog.connect_done(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |saved| {
                imp.keep_draft(&owner, &bloc, None);
                if saved && imp.shows(&owner) {
                    imp.reload();
                }
            }
        ));
        // Fermée, la fenêtre laisse la liste dire ce qui n'est pas enregistré.
        dialog.connect_closed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                if imp.shows(&project) {
                    imp.fill_blocs(&imp.info.borrow().clone());
                }
            }
        ));
        Some(dialog)
    }

    pub(super) fn fill_blocs(&self, info: &ProjectInfo) {
        clear(&self.blocs);
        for (rank, bloc) in info.blocs.iter().enumerate() {
            let draft = self.draft(&bloc.id);
            let title = draft
                .as_ref()
                .map_or_else(|| bloc.title.clone(), BlocDraft::title);
            let row = self.bloc_row(&bloc.id, &title, &bloc.kind, draft.is_some());
            self.make_movable(&row, &bloc.id, rank);
            self.blocs.append(&row);
        }
        // Les blocs ajoutés et pas encore créés : à la suite, sans rang.
        let project = self.project.borrow().clone();
        let added: Vec<BlocDraft> = self
            .drafts
            .borrow()
            .iter()
            .filter(|(owner, draft)| Some(owner) == project.as_ref() && draft.new)
            .map(|(_, draft)| draft.clone())
            .collect();
        for draft in added {
            let row = self.bloc_row(&draft.id, &draft.title(), &draft.kind, true);
            row.add_css_class("added");
            self.blocs.append(&row);
        }
    }

    /// La ligne d'un bloc : sa poignée, son type, son titre qui ouvre sa
    /// fenêtre, et sa corbeille. Un point dit qu'une saisie attend.
    fn bloc_row(&self, id: &str, title: &str, kind: &str, unsaved: bool) -> gtk::Box {
        let (icon, kind) = self::kind(kind);
        let handle = gtk::Image::from_icon_name("ph-dots-six-vertical-symbolic");
        handle.add_css_class("handle");
        handle.set_tooltip_text(Some("Glisser pour déplacer"));
        let label = gtk::Label::builder()
            .label(title)
            .xalign(0.0)
            .ellipsize(gtk::pango::EllipsizeMode::End)
            .build();
        let name = gtk::Button::builder()
            .child(&label)
            .tooltip_text("Modifier le bloc")
            .halign(gtk::Align::Start)
            .build();
        name.add_css_class("in-place");
        name.add_css_class("name");
        // Le titre prend la place libre, son bouton seulement celle du texte.
        let place = gtk::Box::builder().hexpand(true).build();
        place.append(&name);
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
            "Supprimer {title}"
        ))]);

        let row = gtk::Box::default();
        row.add_css_class("bloc");
        row.set_widget_name(id);
        row.append(&handle);
        row.append(&gtk::Image::from_icon_name(icon));
        row.append(&place);
        if unsaved {
            let dot = gtk::Box::builder()
                .valign(gtk::Align::Center)
                .tooltip_text("Non enregistré")
                .accessible_role(gtk::AccessibleRole::Img)
                .build();
            dot.add_css_class("unsaved");
            dot.update_property(&[gtk::accessible::Property::Label("Non enregistré")]);
            row.append(&dot);
        }
        row.append(&kind);
        row.append(&remove);

        let bloc = id.to_owned();
        name.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.open_bloc(&bloc)
        ));
        let bloc = id.to_owned();
        remove.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.remove_bloc(&bloc)
        ));
        row
    }

    /// La corbeille d'une ligne : un bloc enregistré est supprimé, un bloc
    /// seulement ajouté est abandonné avec sa saisie.
    pub(super) fn remove_bloc(&self, id: &str) {
        let saved = self.rank(id).is_some();
        if let Some(project) = self.project.borrow().clone() {
            self.keep_draft(&project, id, None);
        }
        if saved {
            self.delete_bloc(id);
        } else {
            self.fill_blocs(&self.info.borrow().clone());
        }
    }

    /// Un bloc enregistré se glisse sur une autre ligne pour prendre son rang.
    fn make_movable(&self, row: &gtk::Box, id: &str, rank: usize) {
        let drag = gtk::DragSource::builder()
            .actions(gdk::DragAction::MOVE)
            .build();
        let bloc = id.to_owned();
        drag.connect_prepare(move |_, _, _| {
            Some(gdk::ContentProvider::for_value(&bloc.to_value()))
        });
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
