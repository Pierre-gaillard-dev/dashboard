//! Des repères le long d'un axe horizontal : chaque enfant est posé à une
//! fraction de la largeur, à sa largeur naturelle, sur toute la hauteur.

use std::cell::RefCell;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

/// L'écart à garder entre deux repères pour qu'ils se lisent.
const CLEARANCE: i32 = 4;

struct Mark {
    widget: gtk::Widget,
    /// De 0 (le bord gauche) à 1 (le bord droit).
    fraction: f64,
    /// S'efface quand il toucherait un repère qui ne cède pas.
    yields: bool,
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Rail {
        pub(super) marks: RefCell<Vec<Mark>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Rail {
        const NAME: &'static str = "OverkillRail";
        type Type = super::Rail;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("rail");
        }
    }

    impl ObjectImpl for Rail {
        fn constructed(&self) {
            self.parent_constructed();
            // Un repère au bord droit est coupé, pas débordant.
            self.obj().set_overflow(gtk::Overflow::Hidden);
        }

        fn dispose(&self) {
            for mark in self.marks.take() {
                mark.widget.unparent();
            }
        }
    }

    impl WidgetImpl for Rail {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::ConstantSize
        }

        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            // Sa largeur lui est donnée : les repères n'en demandent aucune.
            if orientation == gtk::Orientation::Horizontal {
                return (0, 0, -1, -1);
            }
            let (mut minimum, mut natural) = (0, 0);
            for mark in self.marks.borrow().iter() {
                let (mark_minimum, mark_natural, _, _) = mark.widget.measure(orientation, -1);
                minimum = minimum.max(mark_minimum);
                natural = natural.max(mark_natural);
            }
            (minimum, natural, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let marks = self.marks.borrow();
            let spans: Vec<(i32, i32)> = marks
                .iter()
                .map(|mark| {
                    let (_, natural, _, _) = mark.widget.measure(gtk::Orientation::Horizontal, -1);
                    let left = (mark.fraction * f64::from(width)).round() as i32;
                    (left, natural)
                })
                .collect();
            for (index, mark) in marks.iter().enumerate() {
                let (left, natural) = spans[index];
                let offset = graphene::Point::new(left as f32, 0.0);
                mark.widget.allocate(
                    natural,
                    height,
                    -1,
                    Some(gsk::Transform::new().translate(&offset)),
                );
                let hidden = mark.yields
                    && marks.iter().zip(&spans).any(|(other, (start, size))| {
                        !other.yields
                            && left < start + size + CLEARANCE
                            && *start < left + natural + CLEARANCE
                    });
                mark.widget.set_opacity(if hidden { 0.0 } else { 1.0 });
            }
        }
    }
}

glib::wrapper! {
    pub struct Rail(ObjectSubclass<imp::Rail>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Rail {
    /// Pose un repère à `fraction` de la largeur. S'il `yields`, il s'efface
    /// quand il toucherait un repère qui ne cède pas.
    pub fn place(&self, widget: &impl IsA<gtk::Widget>, fraction: f64, yields: bool) {
        let widget = widget.as_ref().clone();
        widget.set_parent(self);
        self.imp().marks.borrow_mut().push(Mark {
            widget,
            fraction,
            yields,
        });
        self.queue_resize();
    }

    /// Retire tous les repères.
    pub fn clear(&self) {
        for mark in self.imp().marks.take() {
            mark.widget.unparent();
        }
        self.queue_resize();
    }
}
