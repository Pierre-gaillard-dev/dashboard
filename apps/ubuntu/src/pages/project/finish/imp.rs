use std::cell::RefCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

use crate::ui;

/// « 8 tickets sont encore ouverts : 6 à faire, 2 en cours. » Un compteur
/// à zéro ne s'écrit pas.
pub fn remaining(todo: usize, doing: usize) -> String {
    let head = match todo + doing {
        1 => "Un ticket est encore ouvert".to_owned(),
        total => format!("{total} tickets sont encore ouverts"),
    };
    let detail = [(todo, "à faire"), (doing, "en cours")]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, state)| format!("{count} {state}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("{head} : {detail}.")
}

type Confirmed = Box<dyn Fn(bool)>;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/finish_project_dialog.ui")]
pub struct FinishProjectDialog {
    #[template_child]
    pub(super) planet: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) title: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) text: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) keep: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub(super) archive: TemplateChild<gtk::CheckButton>,
    #[template_child]
    pub(super) cancel_button: TemplateChild<gtk::Button>,

    pub(super) confirmed: RefCell<Option<Confirmed>>,
}

#[glib::object_subclass]
impl ObjectSubclass for FinishProjectDialog {
    const NAME: &'static str = "OverkillFinishProjectDialog";
    type Type = super::FinishProjectDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        // « Annuler », comme Échap, ferme sans rien enregistrer.
        klass.install_action("finish-project.close", None, |dialog, _, _| {
            dialog.imp().dismiss();
        });
        klass.install_action("finish-project.confirm", None, |dialog, _, _| {
            dialog.imp().confirm();
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for FinishProjectDialog {
    fn constructed(&self) {
        self.parent_constructed();
        // Un clic à côté de la fenêtre la ferme : le projet reste en cours.
        ui::dialog::close_on_click_outside(&*self.obj());
    }
}

impl WidgetImpl for FinishProjectDialog {}
impl AdwDialogImpl for FinishProjectDialog {}

impl FinishProjectDialog {
    pub(super) fn setup(&self, name: &str, color: &str, todo: usize, doing: usize) {
        let obj = self.obj();
        ui::tint(&*self.planet, "planet", color);
        let title = format!("Terminer {name} ?");
        obj.set_title(&title);
        self.title.set_label(&title);
        self.text.set_label(&remaining(todo, doing));
        // « Annuler » a le focus : Entrée ne termine pas le projet.
        obj.set_focus(Some(&*self.cancel_button));
    }

    fn dismiss(&self) {
        if self.obj().root().is_some() {
            self.obj().close();
        }
    }

    /// Ferme la fenêtre et termine le projet, avec le choix fait.
    pub(super) fn confirm(&self) {
        let Some(confirmed) = self.confirmed.take() else {
            return;
        };
        let archive = self.archive.is_active();
        self.dismiss();
        confirmed(archive);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    #[test]
    fn the_text_counts_the_open_tickets() {
        assert_eq!(
            remaining(6, 2),
            "8 tickets sont encore ouverts : 6 à faire, 2 en cours."
        );
        assert_eq!(
            remaining(0, 3),
            "3 tickets sont encore ouverts : 3 en cours."
        );
        assert_eq!(remaining(1, 0), "Un ticket est encore ouvert : 1 à faire.");
        assert_eq!(remaining(0, 1), "Un ticket est encore ouvert : 1 en cours.");
    }

    #[gtk::test]
    fn open_tickets_stay_open_unless_archiving_is_chosen() {
        crate::testing::init_widgets();
        let answers = Rc::new(RefCell::new(Vec::new()));
        let dialog = |archive: Option<bool>| {
            let dialog = super::super::FinishProjectDialog::new("Dashboard Overkill", "blue", 6, 2);
            dialog.connect_confirmed({
                let answers = answers.clone();
                move |archive| answers.borrow_mut().push(archive)
            });
            if let Some(archive) = archive {
                dialog.choose(archive);
            }
            dialog
        };

        let first = dialog(None);
        let imp = first.imp();
        assert_eq!(imp.title.label(), "Terminer Dashboard Overkill ?");
        assert!(imp.planet.has_css_class("planet-blue"));
        assert_eq!(
            first.text(),
            "8 tickets sont encore ouverts : 6 à faire, 2 en cours."
        );
        // Les laisser ouverts est choisi au départ.
        assert!(imp.keep.is_active() && !imp.archive.is_active());
        first.confirm();
        // Une seule réponse part, même si le bouton est rejoué.
        first.confirm();

        dialog(Some(true)).confirm();
        let back = dialog(Some(true));
        back.choose(false);
        back.confirm();
        assert_eq!(*answers.borrow(), [false, true, false]);
    }
}
