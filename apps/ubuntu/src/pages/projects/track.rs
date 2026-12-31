//! La barre d'un projet sur la frise, terminée par sa planète.

use std::cell::{Cell, RefCell};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

use super::plan::Line;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Track {
        /// Le début et la fin de la barre, de 0 à 1.
        pub(super) from: Cell<f64>,
        pub(super) to: Cell<f64>,
        pub(super) bar: RefCell<Option<gtk::Widget>>,
        pub(super) planet: RefCell<Option<gtk::Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Track {
        const NAME: &'static str = "OverkillProjectTrack";
        type Type = super::Track;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("project-track");
        }
    }

    impl ObjectImpl for Track {
        fn dispose(&self) {
            for child in [self.bar.take(), self.planet.take()].into_iter().flatten() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Track {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::ConstantSize
        }

        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            // Sa largeur est celle de la frise ; sa hauteur, celle de la planète.
            if orientation == gtk::Orientation::Horizontal {
                return (0, 0, -1, -1);
            }
            let (mut minimum, mut natural) = (0, 0);
            for child in [&self.bar, &self.planet] {
                if let Some(child) = child.borrow().as_ref() {
                    let (child_minimum, child_natural, _, _) = child.measure(orientation, -1);
                    minimum = minimum.max(child_minimum);
                    natural = natural.max(child_natural);
                }
            }
            (minimum, natural, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let (left, right) = super::edges(self.from.get(), self.to.get(), width);
            let natural = |widget: &gtk::Widget, orientation| widget.measure(orientation, -1).1;
            let put = |widget: &gtk::Widget, left: i32, wide: i32| {
                let tall = natural(widget, gtk::Orientation::Vertical).min(height);
                let offset = graphene::Point::new(left as f32, ((height - tall) / 2) as f32);
                widget.allocate(
                    wide,
                    tall,
                    -1,
                    Some(gsk::Transform::new().translate(&offset)),
                );
            };
            if let Some(bar) = self.bar.borrow().as_ref() {
                put(bar, left, right - left);
            }
            // La planète est centrée sur la fin de la barre : elle dépasse.
            if let Some(planet) = self.planet.borrow().as_ref() {
                let wide = natural(planet, gtk::Orientation::Horizontal);
                put(planet, right - wide / 2, wide);
            }
        }
    }
}

/// Les bords d'une barre qui va de `from` à `to` sur une frise large de
/// `width`.
fn edges(from: f64, to: f64, width: i32) -> (i32, i32) {
    let at = |fraction: f64| (fraction.clamp(0.0, 1.0) * f64::from(width)).round() as i32;
    let left = at(from);
    (left, at(to).max(left))
}

glib::wrapper! {
    pub struct Track(ObjectSubclass<imp::Track>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Track {
    /// La barre d'un projet dans sa couleur, puis sa planète : grande pour
    /// un projet en cours, petite et estompée pour un projet terminé.
    pub(super) fn new(line: &Line) -> Self {
        let track: Self = glib::Object::builder()
            .property("accessible-role", gtk::AccessibleRole::Presentation)
            .build();
        let imp = track.imp();
        imp.from.set(line.from);
        imp.to.set(line.to);

        let bar = gtk::Box::default();
        bar.add_css_class("bar");
        bar.add_css_class(&format!("bar-{}", line.color));
        let planet = gtk::Box::default();
        planet.add_css_class("planet");
        planet.add_css_class(&format!("planet-{}", line.color));
        if line.finished {
            bar.add_css_class("finished");
            planet.add_css_class("finished");
        }
        // Sans durée, la planète seule.
        bar.set_visible(line.to > line.from);
        for (child, slot) in [(bar, &imp.bar), (planet, &imp.planet)] {
            let child: gtk::Widget = child.upcast();
            child.set_parent(&track);
            slot.replace(Some(child));
        }
        track
    }
}

#[cfg(test)]
mod tests {
    use super::edges;

    #[test]
    fn a_bar_spans_its_share_of_the_width() {
        assert_eq!(edges(0.0, 1.0, 600), (0, 600));
        assert_eq!(edges(0.25, 0.5, 600), (150, 300));
        // Sans durée, ou à l'envers : la planète seule, à la fin.
        assert_eq!(edges(0.5, 0.5, 600), (300, 300));
        assert_eq!(edges(0.5, 0.2, 600), (300, 300));
        assert_eq!(edges(-1.0, 3.0, 600), (0, 600));
    }
}
