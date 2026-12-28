//! Les technologies du projet : leurs étiquettes, et la liste à cocher qui
//! les choisit, avec une recherche qui en crée aussi une.

use gtk::glib;
use gtk::prelude::*;

use super::imp::{FAILURE, InfosTab, clear};
use crate::models::{Change, ProjectInfo, Stack};
use crate::ui;

/// Les technologies dont le nom contient la recherche, et s'il faut
/// proposer de créer celle qui est cherchée : aucune ne porte déjà ce nom.
pub(super) fn matching<'a>(catalog: &'a [Stack], query: &str) -> (Vec<&'a Stack>, bool) {
    let query = query.trim().to_lowercase();
    let found = catalog
        .iter()
        .filter(|stack| stack.title.to_lowercase().contains(&query))
        .collect();
    let known = catalog
        .iter()
        .any(|stack| stack.title.to_lowercase() == query);
    (found, !query.is_empty() && !known)
}

impl InfosTab {
    pub(super) fn setup_stacks(&self) {
        self.stacks_panel.connect_show(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                imp.stack_search.set_text("");
                imp.fill_picker();
                imp.stack_search.grab_focus();
            }
        ));
        self.stack_search.connect_changed(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| imp.fill_picker()
        ));
        // Entrée crée la technologie cherchée, ou coche la seule trouvée.
        self.stack_search.connect_activate(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            move |_| {
                let query = imp.stack_search.text();
                let (found, create) = {
                    let info = imp.info.borrow();
                    let (found, create) = matching(&info.catalog, &query);
                    (
                        found
                            .into_iter()
                            .map(|stack| stack.id.clone())
                            .collect::<Vec<_>>(),
                        create,
                    )
                };
                if create {
                    imp.create_stack();
                } else if let [only] = found.as_slice() {
                    let chosen = imp.has_stack(only);
                    imp.set_stack(only, !chosen);
                    imp.fill_picker();
                }
            }
        ));
    }

    fn has_stack(&self, id: &str) -> bool {
        self.info.borrow().stacks.iter().any(|stack| stack.id == id)
    }

    /// Ajoute ou retire une technologie du projet, tout de suite.
    pub(super) fn set_stack(&self, id: &str, chosen: bool) {
        let mut ids: Vec<String> = self
            .info
            .borrow()
            .stacks
            .iter()
            .map(|stack| stack.id.clone())
            .filter(|kept| kept != id)
            .collect();
        if chosen {
            ids.push(id.to_owned());
        }
        self.apply(Change::Stacks(ids));
    }

    /// Crée la technologie cherchée et l'ajoute au projet.
    pub(super) fn create_stack(&self) {
        let Some((projects, id)) = self.target() else {
            return;
        };
        let title = self.stack_search.text().trim().to_owned();
        if title.is_empty() {
            return;
        }
        self.stack_search.set_sensitive(false);
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = imp)]
            self,
            async move {
                let created = projects.create_stack(&title).await;
                imp.stack_search.set_sensitive(true);
                if !imp.shows(&id) {
                    return;
                }
                let Some(stack) = created else {
                    imp.toast.show(FAILURE, false, false);
                    return;
                };
                {
                    let mut info = imp.info.borrow_mut();
                    info.catalog.push(stack.clone());
                    info.catalog.sort_by_key(|stack| stack.title.to_lowercase());
                }
                imp.set_stack(&stack.id, true);
                imp.stack_search.set_text("");
                imp.fill_picker();
                imp.stack_search.grab_focus();
            }
        ));
    }

    /// Les étiquettes des technologies du projet.
    pub(super) fn fill_stacks(&self, info: &ProjectInfo) {
        while let Some(chip) = self.stacks.first_child() {
            self.stacks.remove(&chip);
        }
        for stack in &info.stacks {
            let chip = gtk::Label::new(Some(&stack.title));
            chip.add_css_class("stack-chip");
            self.stacks.append(&chip);
        }
        if info.stacks.is_empty() {
            let none = gtk::Label::new(Some("Aucune technologie"));
            none.add_css_class("muted");
            self.stacks.append(&none);
        }
    }

    /// La liste à cocher du panneau, selon la recherche.
    pub(super) fn fill_picker(&self) {
        clear(&self.stack_rows);
        let info = self.info.borrow().clone();
        let query = self.stack_search.text();
        let (found, create) = matching(&info.catalog, &query);
        for stack in found {
            let name = gtk::Label::builder()
                .label(&stack.title)
                .xalign(0.0)
                .hexpand(true)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .build();
            let check = gtk::Image::from_icon_name("ph-check-symbolic");
            check.add_css_class("check");
            let content = gtk::Box::default();
            content.append(&ui::dot(&stack.color, 10));
            content.append(&name);
            content.append(&check);
            let row = gtk::ToggleButton::builder()
                .child(&content)
                .active(info.stacks.contains(stack))
                .build();
            row.add_css_class("menu-row");
            row.set_widget_name(&stack.id);
            row.connect_toggled(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |row| imp.set_stack(&row.widget_name(), row.is_active())
            ));
            self.stack_rows.append(&row);
        }
        if create {
            let content = gtk::Box::default();
            content.append(&gtk::Image::from_icon_name("ph-plus-symbolic"));
            content.append(&gtk::Label::new(Some(&format!(
                "Créer « {} »",
                query.trim()
            ))));
            let row = gtk::Button::builder().child(&content).build();
            row.add_css_class("menu-row");
            row.add_css_class("create");
            row.connect_clicked(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.create_stack()
            ));
            self.stack_rows.append(&row);
        }
        if self.stack_rows.first_child().is_none() {
            let none = gtk::Label::builder()
                .label("Aucune technologie")
                .xalign(0.0)
                .build();
            none.add_css_class("muted");
            none.add_css_class("none");
            self.stack_rows.append(&none);
        }
    }
}
