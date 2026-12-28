//! Une ligne de la frise : la barre ou le point d'un ticket terminé, et son
//! titre posé à côté, là où il tient.

use std::cell::{Cell, RefCell};

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene, gsk};

use super::plan::{Mark, Row};

/// L'écart entre la barre et le titre posé à côté.
const GAP: i32 = 6;
/// Le retrait du titre posé dans la barre.
const INSET: i32 = 2;
/// Un jour seul garde une barre visible.
const BAR_MIN: i32 = 8;

/// Où le titre est posé par rapport à la barre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Right,
    Left,
    Inside,
}

/// Choisit le côté du titre, large de `title`, pour une barre de `left` à
/// `right` sur une frise large de `width`. À droite par défaut, à gauche si
/// la place manque, dans la barre s'il ne tient d'aucun côté. Le titre ne
/// passe pas sur la ligne du jour (`today`). Rend aussi son bord gauche.
pub(super) fn place(
    left: i32,
    right: i32,
    title: i32,
    width: i32,
    today: Option<i32>,
) -> (Side, i32) {
    let crosses = |from: i32, to: i32| today.is_some_and(|today| from < today && today < to);
    let after = right + GAP;
    let before = left - GAP - title;
    if after + title <= width && !crosses(right, after + title) {
        (Side::Right, after)
    } else if before >= 0 && !crosses(before, left) {
        (Side::Left, before)
    } else if title + 2 * INSET <= right - left {
        (Side::Inside, left + INSET)
    } else {
        // Nulle part où tenir : à droite, ramené dans la frise.
        (Side::Right, after.min(width - title).max(0))
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct TimelineRow {
        pub(super) mark: Cell<Option<Mark>>,
        /// La place de la ligne du jour, si elle est affichée.
        pub(super) today: Cell<Option<f64>>,
        /// La barre ou le point.
        pub(super) shape: RefCell<Option<gtk::Widget>>,
        pub(super) title: RefCell<Option<gtk::Widget>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for TimelineRow {
        const NAME: &'static str = "OverkillTimelineRow";
        type Type = super::TimelineRow;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("timeline-row");
        }
    }

    impl ObjectImpl for TimelineRow {
        fn dispose(&self) {
            for child in [self.shape.take(), self.title.take()].into_iter().flatten() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for TimelineRow {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::ConstantSize
        }

        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            // Sa largeur est celle de la frise ; sa hauteur vient du style.
            if orientation == gtk::Orientation::Horizontal {
                return (0, 0, -1, -1);
            }
            let (mut minimum, mut natural) = (0, 0);
            for child in [&self.shape, &self.title] {
                if let Some(child) = child.borrow().as_ref() {
                    let (child_minimum, child_natural, _, _) = child.measure(orientation, -1);
                    minimum = minimum.max(child_minimum);
                    natural = natural.max(child_natural);
                }
            }
            (minimum, natural, -1, -1)
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let Some(mark) = self.mark.get() else {
                return;
            };
            let at = |fraction: f64| (fraction * f64::from(width)).round() as i32;
            let natural = |widget: &gtk::Widget, orientation| widget.measure(orientation, -1).1;
            let put = |widget: &gtk::Widget, left: i32, wide: i32| {
                let tall = natural(widget, gtk::Orientation::Vertical).min(height);
                let offset = graphene::Point::new(left as f32, ((height - tall) / 2) as f32);
                let transform = gsk::Transform::new().translate(&offset);
                widget.allocate(wide, tall, -1, Some(transform));
            };

            let shape = self.shape.borrow();
            let (left, right) = match mark {
                Mark::Bar(start, end) => (at(start), at(end).max(at(start) + BAR_MIN)),
                Mark::Point(middle) => {
                    let wide = shape
                        .as_ref()
                        .map_or(0, |shape| natural(shape, gtk::Orientation::Horizontal));
                    (at(middle) - wide / 2, at(middle) - wide / 2 + wide)
                }
                Mark::Outside(edge) => (at(edge), at(edge)),
            };
            if let Some(shape) = shape.as_ref() {
                put(shape, left, right - left);
            }

            let title = self.title.borrow();
            let Some(title) = title.as_ref() else {
                return;
            };
            let wide = natural(title, gtk::Orientation::Horizontal);
            let (side, x) = place(left, right, wide, width, self.today.get().map(at));
            put(title, x, wide);
            // Dans la barre, le titre prend la couleur du texte sur l'accent.
            if (side == Side::Inside) != title.has_css_class("inside") {
                if side == Side::Inside {
                    title.add_css_class("inside");
                } else {
                    title.remove_css_class("inside");
                }
            }
        }
    }
}

glib::wrapper! {
    pub struct TimelineRow(ObjectSubclass<imp::TimelineRow>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl TimelineRow {
    pub fn new(row: &Row, today: Option<f64>) -> Self {
        let line: Self = glib::Object::builder().property("name", &row.id).build();
        let imp = line.imp();
        imp.mark.set(Some(row.mark));
        imp.today.set(today);
        line.add_css_class(match row.depth {
            0 => "top",
            1 => "sub",
            _ => "deep",
        });

        let shape = match row.mark {
            Mark::Bar(..) => Some("bar"),
            Mark::Point(_) => Some("point"),
            Mark::Outside(_) => None,
        };
        if let Some(class) = shape {
            let shape = gtk::Box::builder().tooltip_text(&row.hint).build();
            shape.add_css_class(class);
            shape.set_parent(&line);
            imp.shape.replace(Some(shape.upcast()));
        }

        let title = title(row);
        title.set_parent(&line);
        imp.title.replace(Some(title));
        line
    }

    pub fn ticket_id(&self) -> String {
        self.widget_name().to_string()
    }

    /// Le titre : un bouton s'il déplie des sous-tickets.
    pub fn title(&self) -> Option<gtk::Widget> {
        self.imp().title.borrow().clone()
    }
}

/// Le titre et les dates d'une ligne. Avec des sous-tickets terminés, c'est
/// un bouton qui les déplie, précédé d'une flèche.
fn title(row: &Row) -> gtk::Widget {
    let content = gtk::Box::default();
    if row.kids > 0 {
        content.append(&gtk::Image::from_icon_name(if row.open {
            "ph-caret-down-symbolic"
        } else {
            "ph-caret-right-symbolic"
        }));
    }
    let name = gtk::Label::new(Some(&row.name));
    name.add_css_class("name");
    content.append(&name);
    let when = gtk::Label::new(Some(&row.when));
    when.add_css_class("when");
    content.append(&when);

    if row.kids == 0 {
        content.add_css_class("title");
        return content.upcast();
    }
    let subs = if row.kids == 1 {
        "1 sous-ticket".to_owned()
    } else {
        format!("{} sous-tickets", row.kids)
    };
    let button = gtk::Button::builder()
        .child(&content)
        .tooltip_text(if row.open {
            "Replier les sous-tickets"
        } else {
            "Déplier les sous-tickets"
        })
        .action_name("timeline.toggle")
        .action_target(&row.id.to_variant())
        .build();
    button.add_css_class("title");
    button.update_property(&[gtk::accessible::Property::Label(&format!(
        "{}, {}, {subs}",
        row.name, row.when
    ))]);
    button.update_state(&[gtk::accessible::State::Expanded(Some(row.open))]);
    button.upcast()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_title_goes_right_then_left_then_inside() {
        // De la place à droite.
        assert_eq!(place(100, 200, 150, 900, None), (Side::Right, 206));
        // Plus de place à droite : à gauche de la barre.
        assert_eq!(place(600, 800, 150, 900, None), (Side::Left, 444));
        // Une barre sur presque toute la largeur : dedans.
        assert_eq!(place(20, 880, 150, 900, None), (Side::Inside, 22));
        // Nulle part : à droite, ramené dans la frise.
        assert_eq!(place(40, 60, 150, 180, None), (Side::Right, 30));
    }

    #[test]
    fn the_title_does_not_cross_the_today_line() {
        // À droite, le titre passerait sur la ligne du jour.
        assert_eq!(place(500, 600, 150, 900, Some(720)), (Side::Left, 344));
        // La ligne est au-delà du titre : il reste à droite.
        assert_eq!(place(500, 600, 100, 900, Some(720)), (Side::Right, 606));
        // Une barre qui finit aujourd'hui contient la ligne : pas de gêne.
        assert_eq!(place(500, 730, 100, 900, Some(720)), (Side::Right, 736));
    }
}
