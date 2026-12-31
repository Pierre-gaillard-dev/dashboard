use std::cell::RefCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

use crate::models::ProjectContents;
use crate::ui;

const NOTHING: &str = "Ce projet est vide.";
const SOMETHING: &str = "Tout ceci part avec lui :";
const RECOVERABLE: &str = "Récupérable pendant 30 jours, avec les projets terminés.";
const GITHUB_KEPT: &str = "Le dépôt GitHub n'est pas touché.";

/// Le nom tapé est celui du projet : la suppression peut partir.
pub fn confirms(typed: &str, name: &str) -> bool {
    typed.trim() == name.trim()
}

type Confirmed = Box<dyn Fn()>;

#[derive(Default, gtk::CompositeTemplate)]
#[template(resource = "/dev/overkill/Dashboard/ui/delete_project_dialog.ui")]
pub struct DeleteProjectDialog {
    #[template_child]
    pub(super) planet: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) title: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) text: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) lines: TemplateChild<gtk::Box>,
    #[template_child]
    pub(super) note: TemplateChild<gtk::Label>,
    #[template_child]
    pub(super) name_entry: TemplateChild<gtk::Entry>,
    #[template_child]
    pub(super) delete_button: TemplateChild<gtk::Button>,

    name: RefCell<String>,
    pub(super) confirmed: RefCell<Option<Confirmed>>,
}

#[glib::object_subclass]
impl ObjectSubclass for DeleteProjectDialog {
    const NAME: &'static str = "OverkillDeleteProjectDialog";
    type Type = super::DeleteProjectDialog;
    type ParentType = adw::Dialog;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        // « Annuler », comme Échap, ferme sans rien supprimer.
        klass.install_action("delete-project.close", None, |dialog, _, _| {
            dialog.imp().dismiss();
        });
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

impl ObjectImpl for DeleteProjectDialog {
    fn constructed(&self) {
        self.parent_constructed();
        // Un clic à côté de la fenêtre la ferme sans rien supprimer.
        ui::dialog::close_on_click_outside(&*self.obj());
    }
}
impl WidgetImpl for DeleteProjectDialog {}
impl AdwDialogImpl for DeleteProjectDialog {}

impl DeleteProjectDialog {
    pub(super) fn setup(&self, name: &str, color: &str, contents: ProjectContents) {
        let obj = self.obj();
        self.name.replace(name.to_owned());
        ui::tint(&*self.planet, "planet", color);
        let title = format!("Supprimer {name} ?");
        obj.set_title(&title);
        self.title.set_label(&title);

        let lines = contents.lines();
        self.text
            .set_label(if lines.is_empty() { NOTHING } else { SOMETHING });
        self.lines.set_visible(!lines.is_empty());
        for (count, what) in lines {
            let count = gtk::Label::builder()
                .label(count.to_string())
                .xalign(1.0)
                .build();
            count.add_css_class("count");
            let what = gtk::Label::builder().label(what).xalign(0.0).build();
            let line = gtk::Box::default();
            line.append(&count);
            line.append(&what);
            self.lines.append(&line);
        }
        self.note.set_label(&if contents.github {
            format!("{RECOVERABLE} {GITHUB_KEPT}")
        } else {
            RECOVERABLE.to_owned()
        });

        // « Supprimer » attend le nom du projet. Entrée valide.
        self.name_entry.set_placeholder_text(Some(name));
        self.delete_button.set_sensitive(false);
        self.name_entry.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |entry| {
                let ready = confirms(&entry.text(), &imp.name.borrow());
                imp.delete_button.set_sensitive(ready);
            }
        ));
        self.delete_button.connect_clicked(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.confirm()
        ));
        self.name_entry.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.confirm()
        ));
        obj.set_focus(Some(&*self.name_entry));
    }

    fn dismiss(&self) {
        if self.obj().root().is_some() {
            self.obj().close();
        }
    }

    /// Ferme la fenêtre et lance la suppression, si le nom est le bon.
    pub(super) fn confirm(&self) {
        if !confirms(&self.name_entry.text(), &self.name.borrow()) {
            return;
        }
        let confirmed = self.confirmed.take();
        self.dismiss();
        if let Some(confirmed) = confirmed {
            confirmed();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    fn texts(root: &impl IsA<gtk::Widget>) -> Vec<String> {
        let mut found = Vec::new();
        let mut child = root.as_ref().first_child();
        while let Some(widget) = child {
            if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                found.push(label.label().to_string());
            }
            found.extend(texts(&widget));
            child = widget.next_sibling();
        }
        found
    }

    fn dialog(contents: ProjectContents) -> (super::super::DeleteProjectDialog, Rc<Cell<u32>>) {
        crate::testing::init_widgets();
        let dialog = super::super::DeleteProjectDialog::new("Dashboard Overkill", "blue", contents);
        let confirmed = Rc::new(Cell::new(0));
        dialog.connect_confirmed({
            let confirmed = confirmed.clone();
            move || confirmed.set(confirmed.get() + 1)
        });
        (dialog, confirmed)
    }

    #[test]
    fn the_name_typed_must_be_the_one_of_the_project() {
        assert!(confirms("Dashboard Overkill", "Dashboard Overkill"));
        assert!(confirms("  Dashboard Overkill ", "Dashboard Overkill"));
        assert!(!confirms("dashboard overkill", "Dashboard Overkill"));
        assert!(!confirms("Dashboard", "Dashboard Overkill"));
        assert!(!confirms("", "Dashboard Overkill"));
    }

    #[gtk::test]
    fn the_window_counts_what_leaves_with_the_project() {
        let (dialog, _) = dialog(ProjectContents {
            tickets: 17,
            subtickets: 10,
            features: 4,
            blocs: 0,
            github: true,
        });
        let imp = dialog.imp();
        assert_eq!(imp.title.label(), "Supprimer Dashboard Overkill ?");
        assert!(imp.planet.has_css_class("planet-blue"));
        assert_eq!(imp.text.label(), SOMETHING);
        // Une ligne à zéro ne s'affiche pas.
        assert_eq!(
            texts(&*imp.lines),
            ["17", "tickets et leurs 10 sous-tickets", "4", "features"]
        );
        assert_eq!(
            imp.note.label(),
            "Récupérable pendant 30 jours, avec les projets terminés. Le dépôt GitHub n'est pas touché."
        );
        assert_eq!(
            imp.name_entry.placeholder_text().as_deref(),
            Some("Dashboard Overkill")
        );
    }

    #[gtk::test]
    fn an_empty_project_says_so() {
        let (dialog, _) = dialog(ProjectContents::default());
        let imp = dialog.imp();
        assert_eq!(imp.text.label(), NOTHING);
        assert!(!imp.lines.is_visible());
        assert_eq!(imp.note.label(), RECOVERABLE);
    }

    #[gtk::test]
    fn deleting_waits_for_the_name() {
        let (dialog, confirmed) = dialog(ProjectContents::default());
        let imp = dialog.imp();
        assert!(!imp.delete_button.is_sensitive());

        // Entrée ne valide rien tant que le nom n'est pas le bon.
        imp.name_entry.set_text("Dashboard");
        assert!(!imp.delete_button.is_sensitive());
        imp.name_entry.emit_activate();
        assert_eq!(confirmed.get(), 0);

        imp.name_entry.set_text("Dashboard Overkill");
        assert!(imp.delete_button.is_sensitive());
        imp.name_entry.emit_activate();
        assert_eq!(confirmed.get(), 1);
        // Une seule suppression part, même si Entrée est rejouée.
        imp.name_entry.emit_activate();
        assert_eq!(confirmed.get(), 1);
    }
}
