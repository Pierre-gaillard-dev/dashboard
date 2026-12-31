//! La couleur d'un projet : la teinte d'une planète ou d'un fond d'image, et
//! la rangée de planètes où elle se choisit.

use std::cell::RefCell;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

/// Donne à un widget la couleur `color` d'un projet, sous la forme d'une
/// classe `<kind>-<color>` : `planet-blue`, `cover-teal`. La classe d'une
/// autre couleur est retirée.
pub fn tint(widget: &impl IsA<gtk::Widget>, kind: &str, color: &str) {
    let prefix = format!("{kind}-");
    for class in widget.css_classes() {
        if class.starts_with(&prefix) {
            widget.remove_css_class(&class);
        }
    }
    if !color.is_empty() {
        widget.add_css_class(&format!("{prefix}{color}"));
    }
}

/// Ce que fait le choix d'une couleur.
type Picked = Box<dyn Fn(&str)>;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Planets {
        /// Une planète par couleur, dans l'ordre de la rangée.
        pub choices: RefCell<Vec<(String, gtk::ToggleButton)>>,
        pub picked: RefCell<Option<Picked>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Planets {
        const NAME: &'static str = "OverkillPlanets";
        type Type = super::Planets;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("planets");
            klass.set_accessible_role(gtk::AccessibleRole::RadioGroup);
        }
    }

    impl ObjectImpl for Planets {}
    impl WidgetImpl for Planets {}
    impl BoxImpl for Planets {}
}

glib::wrapper! {
    /// Une rangée de planètes, une par couleur : une seule est choisie, et
    /// entourée d'un anneau. Le widget ne connaît pas les couleurs : il montre
    /// celles qu'on lui donne et dit laquelle a été choisie.
    pub struct Planets(ObjectSubclass<imp::Planets>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Default for Planets {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Planets {
    /// Montre une planète par couleur : sa clé (`blue`), puis ce que dit son
    /// infobulle. `selected` est la couleur choisie.
    pub fn show(&self, colors: &[(String, String)], selected: &str) {
        let same = {
            let choices = self.imp().choices.borrow();
            choices.len() == colors.len()
                && choices
                    .iter()
                    .zip(colors)
                    .all(|((old, _), (new, _))| old == new)
        };
        if !same {
            self.build(colors);
        }
        for ((color, button), (_, hint)) in self.imp().choices.borrow().iter().zip(colors) {
            button.set_tooltip_text(Some(hint));
            button.update_property(&[gtk::accessible::Property::Label(hint)]);
            button.set_active(color == selected);
        }
    }

    /// La couleur choisie.
    pub fn selected(&self) -> Option<String> {
        let choices = self.imp().choices.borrow();
        let chosen = choices.iter().find(|(_, button)| button.is_active());
        chosen.map(|(color, _)| color.clone())
    }

    /// Ce que dit l'infobulle d'une couleur.
    pub fn hint(&self, color: &str) -> Option<String> {
        let choices = self.imp().choices.borrow();
        let (_, button) = choices.iter().find(|(known, _)| known == color)?;
        button.tooltip_text().map(String::from)
    }

    /// Appelle `callback` avec la couleur de la planète cliquée.
    pub fn connect_picked(&self, callback: impl Fn(&str) + 'static) {
        self.imp().picked.replace(Some(Box::new(callback)));
    }

    /// Choisit une couleur, comme un clic sur sa planète.
    pub fn pick(&self, color: &str) {
        let button = {
            let choices = self.imp().choices.borrow();
            let found = choices.iter().find(|(known, _)| known == color);
            found.map(|(_, button)| button.clone())
        };
        if let Some(button) = button {
            button.emit_clicked();
        }
    }

    fn build(&self, colors: &[(String, String)]) {
        while let Some(child) = self.first_child() {
            self.remove(&child);
        }
        let mut choices: Vec<(String, gtk::ToggleButton)> = Vec::new();
        for (color, _) in colors {
            let planet = gtk::Box::builder()
                .halign(gtk::Align::Center)
                .valign(gtk::Align::Center)
                .build();
            planet.add_css_class("planet");
            tint(&planet, "planet", color);
            let button = gtk::ToggleButton::builder()
                .child(&planet)
                .accessible_role(gtk::AccessibleRole::Radio)
                .build();
            if let Some((_, first)) = choices.first() {
                button.set_group(Some(first));
            }
            button.connect_toggled(|button| {
                let checked = if button.is_active() {
                    gtk::AccessibleTristate::True
                } else {
                    gtk::AccessibleTristate::False
                };
                button.update_state(&[gtk::accessible::State::Checked(checked)]);
            });
            // Le bouton s'est déjà coché quand le clic arrive ici.
            button.connect_clicked(glib::clone!(
                #[weak(rename_to = planets)]
                self,
                #[strong]
                color,
                move |_| {
                    if let Some(picked) = planets.imp().picked.borrow().as_ref() {
                        picked(&color);
                    }
                }
            ));
            self.append(&button);
            choices.push((color.clone(), button));
        }
        self.imp().choices.replace(choices);
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;

    fn colors() -> Vec<(String, String)> {
        [("blue", "Bleu"), ("olive", "Olive"), ("grey", "Gris")]
            .map(|(color, hint)| (color.to_owned(), hint.to_owned()))
            .to_vec()
    }

    #[gtk::test]
    fn a_tint_replaces_the_one_before() {
        let planet = gtk::Box::default();
        planet.add_css_class("planet");
        tint(&planet, "planet", "blue");
        tint(&planet, "planet", "olive");
        assert!(planet.has_css_class("planet") && planet.has_css_class("planet-olive"));
        assert!(!planet.has_css_class("planet-blue"));
        tint(&planet, "planet", "");
        assert!(planet.has_css_class("planet") && !planet.has_css_class("planet-olive"));
    }

    #[gtk::test]
    fn one_planet_is_chosen_and_a_click_tells_its_color() {
        let planets = Planets::default();
        let told = Rc::new(RefCell::new(Vec::new()));
        planets.connect_picked({
            let told = told.clone();
            move |color| told.borrow_mut().push(color.to_owned())
        });

        planets.show(&colors(), "olive");
        assert_eq!(planets.selected().as_deref(), Some("olive"));
        assert_eq!(planets.hint("grey").as_deref(), Some("Gris"));
        // Montrer une couleur ne dit pas qu'elle a été choisie.
        assert!(told.borrow().is_empty());

        planets.pick("grey");
        assert_eq!(planets.selected().as_deref(), Some("grey"));
        assert_eq!(*told.borrow(), ["grey"]);

        // Les mêmes couleurs : les planètes restent, leurs infobulles changent.
        let first = planets.first_child();
        let mut renamed = colors();
        renamed[2].1 = "Gris, déjà pris par Portfolio".to_owned();
        planets.show(&renamed, "blue");
        assert_eq!(planets.first_child(), first);
        assert_eq!(planets.selected().as_deref(), Some("blue"));
        assert_eq!(
            planets.hint("grey").as_deref(),
            Some("Gris, déjà pris par Portfolio")
        );
    }
}
