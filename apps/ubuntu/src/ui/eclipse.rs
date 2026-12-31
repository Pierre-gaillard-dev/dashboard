//! L'éclipse : ce qu'une page montre quand elle n'a jamais pu être lue et
//! que le serveur ne répond pas (`docs/chargement-et-erreurs.md`).
//!
//! Un dessin par thème, un titre, une phrase et « Réessayer », qui lance
//! l'action `win.retry-link`. Pendant l'essai (`retrying`), le bouton dit
//! « Essai en cours » et son icône tourne.

use std::cell::Cell;

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

const RESOURCES: &str = "/dev/overkill/Dashboard/illustrations";
const TITLE: &str = "Le serveur ne répond pas";
const TEXT: &str = "Vérifier que l'API d'Overkill est lancée et que le PC est connecté au réseau.";

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Eclipse)]
    pub struct Eclipse {
        /// Un essai est en cours.
        #[property(get, set = Self::set_retrying)]
        retrying: Cell<bool>,

        picture: gtk::Picture,
        pub(super) button: gtk::Button,
        pub(super) button_label: gtk::Label,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Eclipse {
        const NAME: &'static str = "OverkillEclipse";
        type Type = super::Eclipse;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("eclipse");
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for Eclipse {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.set_orientation(gtk::Orientation::Vertical);
            obj.set_halign(gtk::Align::Center);
            obj.set_valign(gtk::Align::Center);

            // Le dessin est fixe, et ne dit rien de plus que le titre.
            self.picture.set_can_shrink(false);
            self.picture.set_halign(gtk::Align::Center);
            self.picture
                .set_accessible_role(gtk::AccessibleRole::Presentation);
            let style = adw::StyleManager::default();
            self.draw(&style);
            style.connect_dark_notify(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |style| imp.draw(style)
            ));

            let title = gtk::Label::new(Some(TITLE));
            title.add_css_class("eclipse-title");
            let text = gtk::Label::builder()
                .label(TEXT)
                .wrap(true)
                .max_width_chars(48)
                .justify(gtk::Justification::Center)
                .build();
            text.add_css_class("eclipse-text");

            let icon = gtk::Image::from_icon_name("ph-arrow-clockwise-symbolic");
            icon.set_accessible_role(gtk::AccessibleRole::Presentation);
            self.button_label.set_label("Réessayer");
            let content = gtk::Box::default();
            content.append(&icon);
            content.append(&self.button_label);
            self.button.set_child(Some(&content));
            self.button.set_halign(gtk::Align::Center);
            self.button.set_action_name(Some("win.retry-link"));
            self.button.add_css_class("btn");
            self.button.add_css_class("btn-primary");

            obj.append(&self.picture);
            obj.append(&title);
            obj.append(&text);
            obj.append(&self.button);

            // Le lecteur d'écran l'apprend à l'apparition de la page.
            obj.connect_map(|obj| {
                obj.announce(
                    &format!("{TITLE}. {TEXT}"),
                    gtk::AccessibleAnnouncementPriority::High,
                );
            });
        }
    }

    impl WidgetImpl for Eclipse {}
    impl BoxImpl for Eclipse {}

    impl Eclipse {
        fn draw(&self, style: &adw::StyleManager) {
            let file = if style.is_dark() {
                "eclipse-nuit.svg"
            } else {
                "eclipse.svg"
            };
            let drawing = gtk::Svg::from_resource(&format!("{RESOURCES}/{file}"));
            self.picture.set_paintable(Some(&drawing));
        }

        fn set_retrying(&self, retrying: bool) {
            self.retrying.set(retrying);
            self.button_label.set_label(if retrying {
                "Essai en cours"
            } else {
                "Réessayer"
            });
            if retrying {
                self.button.add_css_class("turning");
            } else {
                self.button.remove_css_class("turning");
            }
        }
    }
}

glib::wrapper! {
    pub struct Eclipse(ObjectSubclass<imp::Eclipse>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl Default for Eclipse {
    fn default() -> Self {
        glib::Object::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gtk::test]
    fn the_button_tells_a_trial_in_progress() {
        crate::testing::init_widgets();
        let eclipse = Eclipse::default();
        let imp = eclipse.imp();
        assert_eq!(imp.button_label.label(), "Réessayer");
        assert_eq!(imp.button.action_name().as_deref(), Some("win.retry-link"));

        eclipse.set_retrying(true);
        assert_eq!(imp.button_label.label(), "Essai en cours");
        assert!(imp.button.has_css_class("turning"));

        eclipse.set_retrying(false);
        assert_eq!(imp.button_label.label(), "Réessayer");
        assert!(!imp.button.has_css_class("turning"));
    }
}
