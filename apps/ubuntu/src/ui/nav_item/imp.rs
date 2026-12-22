use std::cell::{Cell, RefCell};

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

const PLANETS: [&str; 3] = ["blue", "copper", "teal"];

#[derive(Default, glib::Properties, gtk::CompositeTemplate)]
#[properties(wrapper_type = super::NavItem)]
#[template(resource = "/dev/overkill/Dashboard/ui/nav_item.ui")]
pub struct NavItem {
    /// Nom de l'icône. Vide : pas d'icône.
    #[property(get, set)]
    icon: RefCell<String>,
    /// Couleur de la planète d'un projet (`blue`, `copper`, `teal`). Vide : pas de planète.
    #[property(get, set)]
    planet: RefCell<String>,
    #[property(get, set)]
    title: RefCell<String>,
    /// Compteur affiché en fin de ligne. Vide : masqué.
    #[property(get, set)]
    count: RefCell<String>,
    /// Badge affiché en fin de ligne (« Bientôt »). Vide : masqué.
    #[property(get, set)]
    badge: RefCell<String>,
    /// Pastille de nouveauté.
    #[property(get, set)]
    dot: Cell<bool>,
    /// L'entrée correspond à la page affichée.
    #[property(get, set)]
    active: Cell<bool>,
    /// Barre latérale repliée : seule l'icône ou la planète reste, le titre passe en infobulle.
    #[property(get, set)]
    compact: Cell<bool>,

    #[template_child]
    content: TemplateChild<gtk::Box>,
    #[template_child]
    title_label: TemplateChild<gtk::Label>,
    #[template_child]
    icon_image: TemplateChild<gtk::Image>,
    #[template_child]
    planet_box: TemplateChild<gtk::Box>,
    #[template_child]
    count_label: TemplateChild<gtk::Label>,
    #[template_child]
    dot_box: TemplateChild<gtk::Box>,
    #[template_child]
    badge_label: TemplateChild<gtk::Label>,
}

#[glib::object_subclass]
impl ObjectSubclass for NavItem {
    const NAME: &'static str = "OverkillNavItem";
    type Type = super::NavItem;
    type ParentType = gtk::Button;

    fn class_init(klass: &mut Self::Class) {
        klass.bind_template();
        klass.set_css_name("nav-item");
    }

    fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
        obj.init_template();
    }
}

#[glib::derived_properties]
impl ObjectImpl for NavItem {
    fn constructed(&self) {
        self.parent_constructed();
        self.sync();
        self.obj()
            .connect_notify_local(None, |obj, _| obj.imp().sync());
    }
}

impl WidgetImpl for NavItem {}
impl ButtonImpl for NavItem {}

impl NavItem {
    /// Aligne les enfants du gabarit sur les propriétés.
    fn sync(&self) {
        let obj = self.obj();
        let compact = self.compact.get();

        self.icon_image.set_visible(!self.icon.borrow().is_empty());
        self.title_label.set_visible(!compact);
        self.count_label
            .set_visible(!compact && !self.count.borrow().is_empty());
        self.badge_label
            .set_visible(!compact && !self.badge.borrow().is_empty());
        self.dot_box.set_visible(!compact && self.dot.get());

        let planet = self.planet.borrow();
        self.planet_box.set_visible(!planet.is_empty());
        for name in PLANETS {
            let class = format!("planet-{name}");
            if *planet == name {
                self.planet_box.add_css_class(&class);
            } else {
                self.planet_box.remove_css_class(&class);
            }
        }

        let (align, tooltip) = if compact {
            (gtk::Align::Center, Some(self.title.borrow().clone()))
        } else {
            (gtk::Align::Fill, None)
        };
        self.content.set_halign(align);
        obj.set_tooltip_text(tooltip.as_deref());

        set_class(&*obj, "active", self.active.get());
        set_class(&*obj, "compact", compact);
    }
}

fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, on: bool) {
    if on {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}
