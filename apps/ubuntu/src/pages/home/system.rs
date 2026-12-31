//! Le système des projets : le soleil, ses trois orbites, et ce que la page
//! pose dessus, chaque projet à sa place ([accueil.md](../../../docs/accueil.md)).
//!
//! Le dessin tient dans un carré de 520 px. Quand la carte est plus petite,
//! les orbites et les places se resserrent ; les planètes et leurs noms
//! gardent leur taille. Rien ne bouge : les planètes ne tournent pas.

use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

use super::plan::{self, ORBITS, SIDE, TILT};

/// L'opacité des orbites, de la plus proche du soleil à la plus lointaine.
const ORBIT_ALPHA: [f32; 3] = [0.5, 0.36, 0.24];
const ORBIT_WIDTH: f64 = 1.2;
/// La carte ne descend pas sous cette taille.
const SIDE_MIN: i32 = 260;

/// Un widget posé dans le système : son centre dans le carré, et la hauteur
/// de ce qui doit y être centré (une planète, sans son nom).
struct Body {
    widget: gtk::Widget,
    at: (f64, f64),
    size: i32,
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct System {
        /// Les contours de la page : des orbites d'un seul gris, sans soleil.
        pub plain: Cell<bool>,
        pub halo: gtk::Box,
        pub sun: gtk::Box,
        pub(super) bodies: RefCell<Vec<Body>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for System {
        const NAME: &'static str = "OverkillSystem";
        type Type = super::System;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("system");
            klass.set_accessible_role(gtk::AccessibleRole::Group);
        }
    }

    impl ObjectImpl for System {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.set_overflow(gtk::Overflow::Hidden);
            for (star, class) in [(&self.halo, "halo"), (&self.sun, "sun")] {
                star.add_css_class(class);
                star.set_accessible_role(gtk::AccessibleRole::Presentation);
                star.set_parent(&*obj);
            }
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for System {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::ConstantSize
        }

        fn measure(&self, _orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            (SIDE_MIN, SIDE as i32, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let centred = |widget: &gtk::Widget, at: (f64, f64), size: Option<i32>| {
                let (_, natural_width, _, _) = widget.measure(gtk::Orientation::Horizontal, -1);
                let (_, natural_height, _, _) =
                    widget.measure(gtk::Orientation::Vertical, natural_width);
                let (x, y) = self.shown(at, width, height);
                let left = x - f64::from(natural_width) / 2.0;
                let top = y - f64::from(size.unwrap_or(natural_height)) / 2.0;
                let offset = graphene::Point::new(left.round() as f32, top.round() as f32);
                widget.allocate(
                    natural_width,
                    natural_height,
                    -1,
                    Some(gsk::Transform::new().translate(&offset)),
                );
            };
            for star in [&self.halo, &self.sun] {
                if star.should_layout() {
                    centred(star.upcast_ref(), plan::centre(), None);
                }
            }
            for body in self.bodies.borrow().iter() {
                centred(&body.widget, body.at, Some(body.size));
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let obj = self.obj();
            let (width, height) = (obj.width(), obj.height());
            let bounds = graphene::Rect::new(0.0, 0.0, width as f32, height as f32);
            let cairo = snapshot.append_cairo(&bounds);
            let color = obj.color();
            let (scale, left, top) = frame(width, height);
            let (stretch_x, stretch_y) = plan::stretch();
            let (centre_x, centre_y) = plan::centre();
            for ((rx, ry), alpha) in ORBITS.into_iter().zip(ORBIT_ALPHA) {
                // L'ellipse est un cercle déformé : la transformation est
                // défaite avant le trait, qui garde ainsi son épaisseur.
                let _ = cairo.save();
                cairo.translate(left + centre_x * scale, top + centre_y * scale);
                cairo.scale(scale * stretch_x, scale * stretch_y);
                cairo.rotate(TILT.to_radians());
                cairo.scale(rx, ry);
                cairo.new_sub_path();
                cairo.arc(0.0, 0.0, 1.0, 0.0, TAU);
                let _ = cairo.restore();
                let alpha = if self.plain.get() { 1.0 } else { alpha };
                cairo.set_source_rgba(
                    color.red().into(),
                    color.green().into(),
                    color.blue().into(),
                    (color.alpha() * alpha).into(),
                );
                cairo.set_line_width(ORBIT_WIDTH);
                // Un dessin qui échoue laisse l'orbite vide.
                let _ = cairo.stroke();
            }
            drop(cairo);
            self.parent_snapshot(snapshot);
        }
    }

    impl System {
        /// Un point du carré, dans le widget.
        fn shown(&self, at: (f64, f64), width: i32, height: i32) -> (f64, f64) {
            let (scale, left, top) = frame(width, height);
            (left + at.0 * scale, top + at.1 * scale)
        }
    }
}

/// L'échelle du carré dans un widget de cette taille, et son coin en haut à
/// gauche : il est centré, et ne dépasse jamais sa taille d'origine.
fn frame(width: i32, height: i32) -> (f64, f64, f64) {
    let side = f64::from(width.min(height)).min(SIDE);
    (
        side / SIDE,
        (f64::from(width) - side) / 2.0,
        (f64::from(height) - side) / 2.0,
    )
}

glib::wrapper! {
    pub struct System(ObjectSubclass<imp::System>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for System {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl System {
    /// Les contours de la page : des orbites d'un seul gris, sans soleil.
    pub fn contours() -> Self {
        let system = Self::default();
        let imp = system.imp();
        imp.plain.set(true);
        imp.halo.set_visible(false);
        imp.sun.set_visible(false);
        system
    }

    /// Pose un widget, centré en largeur sur `at`. En hauteur, ce sont ses
    /// `size` premiers pixels qui y sont centrés : la planète, pas son nom.
    pub fn place(&self, body: &impl IsA<gtk::Widget>, at: (f64, f64), size: i32) {
        body.set_parent(self);
        self.imp().bodies.borrow_mut().push(Body {
            widget: body.clone().upcast(),
            at,
            size,
        });
        self.queue_allocate();
    }

    /// Retire tout ce qui a été posé.
    pub fn clear(&self) {
        for body in self.imp().bodies.take() {
            body.widget.unparent();
        }
    }

    /// Ce qui est posé, dans l'ordre.
    pub fn bodies(&self) -> Vec<gtk::Widget> {
        let bodies = self.imp().bodies.borrow();
        bodies.iter().map(|body| body.widget.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_square_shrinks_with_the_card_and_stays_centred() {
        assert_eq!(frame(520, 520), (1.0, 0.0, 0.0));
        // Plus grande que le dessin : il garde sa taille.
        assert_eq!(frame(700, 560), (1.0, 90.0, 20.0));
        assert_eq!(frame(390, 260), (0.5, 65.0, 0.0));
    }
}
