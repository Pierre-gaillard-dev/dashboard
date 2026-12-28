//! La fenêtre d'un bloc de la page de portfolio : son titre et son texte en
//! Markdown dans chaque langue, avec l'aperçu mis à jour pendant la saisie.

mod imp;

use gtk::glib;
use gtk::subclass::prelude::*;

use crate::models::{BlocDraft, ProjectBloc};
use crate::services::projects::Projects;

glib::wrapper! {
    pub struct BlocDialog(ObjectSubclass<imp::BlocDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl BlocDialog {
    /// La fenêtre du bloc `draft` du projet `project`. `saved` est le bloc
    /// tel que l'API le garde, ou rien s'il n'est pas encore créé.
    pub fn new(
        projects: &Projects,
        project: &str,
        draft: BlocDraft,
        saved: Option<ProjectBloc>,
    ) -> Self {
        let dialog: Self = glib::Object::new();
        dialog.imp().setup(projects, project, draft, saved);
        dialog
    }

    /// Appelle `changed` à chaque saisie, avec ce qui est écrit et s'il
    /// diffère de ce qui est enregistré.
    pub fn connect_draft_changed(&self, changed: impl Fn(&BlocDraft, bool) + 'static) {
        self.imp().changed.replace(Some(Box::new(changed)));
    }

    /// Appelle `done` quand la saisie est finie : `true` une fois
    /// enregistrée, `false` quand « Annuler » l'abandonne.
    pub fn connect_done(&self, done: impl Fn(bool) + 'static) {
        self.imp().done.replace(Some(Box::new(done)));
    }
}

#[cfg(test)]
impl BlocDialog {
    /// Saisit un titre et un contenu dans la langue montrée.
    pub fn write(&self, title: &str, content: &str) {
        use gtk::prelude::*;
        self.imp().title_entry.set_text(title);
        self.imp().content_view.buffer().set_text(content);
    }

    /// Le titre et le contenu montrés.
    pub fn written(&self) -> (String, String) {
        use gtk::prelude::*;
        let imp = self.imp();
        (
            imp.title_entry.text().to_string(),
            crate::ui::text_edit::content(&imp.content_view),
        )
    }

    pub fn status(&self) -> String {
        self.imp().status.label().to_string()
    }
}
