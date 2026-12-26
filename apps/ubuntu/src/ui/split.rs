//! Deux panneaux côte à côte : une liste de largeur bornée, et un détail qui
//! prend le reste. Quand la place manque, la liste se resserre d'abord.

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

/// Largeurs de la liste, et largeur en dessous de laquelle le détail ne
/// descend pas ([projets-et-tickets.md](../../docs/projets-et-tickets.md)).
const SIDE_MIN: i32 = 250;
const SIDE_MAX: i32 = 384;
const MAIN_MIN: i32 = 340;
/// `space-20`.
const GAP: i32 = 20;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Split;

    #[glib::object_subclass]
    impl ObjectSubclass for Split {
        const NAME: &'static str = "OverkillSplit";
        type Type = super::Split;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("split");
        }
    }

    impl ObjectImpl for Split {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Split {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::ConstantSize
        }

        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            if orientation == gtk::Orientation::Horizontal {
                let fixed = SIDE_MIN + GAP + MAIN_MIN;
                return (fixed, SIDE_MAX + GAP + MAIN_MIN, -1, -1);
            }
            let obj = self.obj();
            let (mut minimum, mut natural) = (0, 0);
            let mut child = obj.first_child();
            while let Some(widget) = child {
                let (child_minimum, child_natural, _, _) = widget.measure(orientation, -1);
                minimum = minimum.max(child_minimum);
                natural = natural.max(child_natural);
                child = widget.next_sibling();
            }
            (minimum, natural, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let obj = self.obj();
            let (Some(side), Some(main)) = (obj.first_child(), obj.last_child()) else {
                return;
            };
            let side_width = (width - GAP - MAIN_MIN).clamp(SIDE_MIN, SIDE_MAX);
            side.allocate(side_width, height, -1, None);
            let offset = graphene::Point::new((side_width + GAP) as f32, 0.0);
            main.allocate(
                (width - side_width - GAP).max(MAIN_MIN),
                height,
                -1,
                Some(gsk::Transform::new().translate(&offset)),
            );
        }
    }
}

glib::wrapper! {
    /// Son premier enfant est la liste, le second le détail.
    pub struct Split(ObjectSubclass<imp::Split>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}
