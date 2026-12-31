//! La courbe des tickets terminés : un point par mois ou par trimestre, un
//! tracé lissé, et sous lui les repères du temps
//! ([accueil.md](../../../docs/accueil.md#courbe-des-tickets-terminés)).
//!
//! Seuls le maximum et le dernier point portent leur nombre. Au survol, un
//! point montre le sien, et `caption` donne sa période.

use std::cell::{Cell, RefCell};
use std::f64::consts::TAU;

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{cairo, gdk, glib, graphene, pango};

use super::plan::{self, Curve as Plan};

/// La place des nombres, au-dessus du tracé.
const HEAD: f64 = 26.0;
/// La hauteur du tracé : celle du plus grand nombre.
const PLOT: f64 = 82.0;
/// De quoi laisser déborder le dernier point et son nombre.
const SIDE: f64 = 6.0;
/// Les repères, et ce qui les sépare du tracé.
const MARKS_GAP: f64 = 8.0;
const MARKS: f64 = 16.0;
const HEIGHT: f64 = HEAD + PLOT + MARKS_GAP + MARKS;
const STROKE: f64 = 2.0;
/// Le point survolé : son rayon, et le liseré qui le détache du tracé.
const DOT: f64 = 4.5;
const DOT_EDGE: f64 = 2.0;
/// L'écart entre un point et son nombre.
const NUMBER_GAP: f64 = 9.0;

/// Les encres du dessin. Chacune est la couleur du texte d'un enfant sans
/// taille, que la feuille de style règle par sa classe : le code ne connaît
/// pas les tokens. Les nombres prennent la couleur du texte de la courbe.
const INKS: [&str; 6] = ["stroke", "fill", "rule", "guide", "ground", "mark"];
const FILL_ALPHA: f32 = 0.1;

/// Le rectangle du tracé : son bord gauche, son haut, sa largeur, sa hauteur.
pub(super) type Frame = (f64, f64, f64, f64);

/// Trace la courbe lissée de `values` dans `frame`, dont la hauteur vaut
/// `top`. Elle passe par chaque point, sans jamais sortir de l'intervalle de
/// ses deux voisins.
pub(super) fn trace(cairo: &cairo::Context, values: &[f64], top: f64, frame: Frame) {
    let (left, head, width, height) = frame;
    if values.len() < 2 || top <= 0.0 {
        return;
    }
    let step = width / (values.len() - 1) as f64;
    let x = |index: usize| left + index as f64 * step;
    let y = |value: f64| head + height * (1.0 - value / top);
    let slopes = plan::slopes(values);
    cairo.move_to(x(0), y(values[0]));
    for index in 1..values.len() {
        cairo.curve_to(
            x(index - 1) + step / 3.0,
            y(values[index - 1] + slopes[index - 1] / 3.0),
            x(index) - step / 3.0,
            y(values[index] - slopes[index] / 3.0),
            x(index),
            y(values[index]),
        );
    }
}

fn ink(cairo: &cairo::Context, color: &gdk::RGBA, alpha: f32) {
    cairo.set_source_rgba(
        color.red().into(),
        color.green().into(),
        color.blue().into(),
        (color.alpha() * alpha).into(),
    );
}

mod imp {
    use super::*;

    #[derive(Default, glib::Properties)]
    #[properties(wrapper_type = super::Curve)]
    pub struct Curve {
        /// Ce que la courbe montre : la période survolée, sinon ce qu'elle
        /// couvre (« 12 derniers mois »).
        #[property(get)]
        caption: RefCell<String>,

        pub(super) plan: RefCell<Option<Plan>>,
        /// Le point survolé.
        pub(super) hovered: Cell<Option<usize>>,
        inks: RefCell<Vec<gtk::Box>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Curve {
        const NAME: &'static str = "OverkillCurve";
        type Type = super::Curve;
        type ParentType = gtk::Widget;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("curve");
            klass.set_accessible_role(gtk::AccessibleRole::Img);
        }
    }

    #[glib::derived_properties]
    impl ObjectImpl for Curve {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            let inks = INKS.map(|class| {
                let ink = gtk::Box::builder()
                    .accessible_role(gtk::AccessibleRole::Presentation)
                    .can_target(false)
                    .build();
                ink.add_css_class(class);
                ink.set_parent(&*obj);
                ink
            });
            self.inks.replace(inks.to_vec());

            let pointer = gtk::EventControllerMotion::new();
            pointer.connect_motion(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_, x, _| imp.hover(Some(x))
            ));
            pointer.connect_leave(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                move |_| imp.hover(None)
            ));
            obj.add_controller(pointer);
        }

        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Curve {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::ConstantSize
        }

        fn measure(&self, orientation: gtk::Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
            match orientation {
                gtk::Orientation::Vertical => (HEIGHT as i32, HEIGHT as i32, -1, -1),
                _ => (120, 240, -1, -1),
            }
        }

        fn size_allocate(&self, _width: i32, _height: i32, _baseline: i32) {
            // Les encres n'ont pas de taille : seule leur couleur est lue.
            for ink in self.inks.borrow().iter() {
                ink.allocate(0, 0, -1, None);
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let plan = self.plan.borrow();
            let Some(plan) = plan.as_ref() else {
                return;
            };
            let obj = self.obj();
            let (width, height) = (f64::from(obj.width()), f64::from(obj.height()));
            let frame = self.frame();
            let (left, head, plot_width, plot_height) = frame;
            let values: Vec<f64> = plan
                .periods
                .iter()
                .map(|period| period.count as f64)
                .collect();
            let top = plan.top() as f64;
            let base = head + plot_height;
            let last = values.len() - 1;
            let shown = self.hovered.get().unwrap_or(last);
            let at = |index: usize| {
                (
                    left + index as f64 / last as f64 * plot_width,
                    head + plot_height * (1.0 - values[index] / top),
                )
            };

            let bounds = graphene::Rect::new(0.0, 0.0, width as f32, height as f32);
            let cairo = snapshot.append_cairo(&bounds);
            // Un dessin qui échoue laisse sa couche vide.
            trace(&cairo, &values, top, frame);
            cairo.line_to(left + plot_width, base);
            cairo.line_to(left, base);
            cairo.close_path();
            ink(&cairo, &self.ink("fill"), FILL_ALPHA);
            let _ = cairo.fill();

            cairo.rectangle(left, base - 1.0, plot_width, 1.0);
            ink(&cairo, &self.ink("rule"), 1.0);
            let _ = cairo.fill();

            trace(&cairo, &values, top, frame);
            cairo.set_line_width(STROKE);
            cairo.set_line_join(cairo::LineJoin::Round);
            cairo.set_line_cap(cairo::LineCap::Round);
            ink(&cairo, &self.ink("stroke"), 1.0);
            let _ = cairo.stroke();

            // Le point montré : un trait jusqu'à la base, et un rond.
            let (x, y) = at(shown);
            cairo.rectangle(x - 0.5, y, 1.0, base - y);
            ink(&cairo, &self.ink("guide"), 1.0);
            let _ = cairo.fill();
            cairo.arc(x, y, DOT + DOT_EDGE, 0.0, TAU);
            ink(&cairo, &self.ink("ground"), 1.0);
            let _ = cairo.fill();
            cairo.arc(x, y, DOT, 0.0, TAU);
            ink(&cairo, &self.ink("stroke"), 1.0);
            let _ = cairo.fill();
            drop(cairo);

            let write = |text: &str, x: f64, y: f64, color: &gdk::RGBA, bold: bool| {
                let layout = obj.create_pango_layout(Some(text));
                if bold {
                    let attributes = pango::AttrList::new();
                    attributes.insert(pango::AttrInt::new_weight(pango::Weight::Semibold));
                    layout.set_attributes(Some(&attributes));
                }
                let (text_width, text_height) = layout.pixel_size();
                snapshot.save();
                snapshot.translate(&graphene::Point::new(
                    (x - f64::from(text_width) / 2.0).round() as f32,
                    (y - f64::from(text_height)).round() as f32,
                ));
                snapshot.append_layout(&layout, color);
                snapshot.restore();
            };
            let ground = obj.color();
            for index in super::numbered(plan.peak(), last, shown) {
                let (x, y) = at(index);
                write(
                    &plan.periods[index].count.to_string(),
                    x,
                    y - NUMBER_GAP,
                    &ground,
                    true,
                );
            }
            let muted = self.ink("mark");
            for (index, period) in plan.periods.iter().enumerate() {
                if !period.mark.is_empty() {
                    write(&period.mark, at(index).0, height, &muted, false);
                }
            }
        }
    }

    impl Curve {
        fn ink(&self, class: &str) -> gdk::RGBA {
            let inks = self.inks.borrow();
            INKS.iter()
                .position(|known| *known == class)
                .and_then(|index| inks.get(index))
                .map_or(gdk::RGBA::BLACK, |ink| ink.color())
        }

        /// Le rectangle du tracé dans le widget.
        pub(super) fn frame(&self) -> Frame {
            let width = f64::from(self.obj().width());
            (SIDE, HEAD, (width - 2.0 * SIDE).max(1.0), PLOT)
        }

        /// Le pointeur est à `x`, ou a quitté la courbe.
        pub(super) fn hover(&self, x: Option<f64>) {
            let points = self
                .plan
                .borrow()
                .as_ref()
                .map_or(0, |plan| plan.periods.len());
            let (left, _, width, _) = self.frame();
            let hovered = x.filter(|_| points > 1).map(|x| {
                let last = (points - 1) as f64;
                ((x - left) / width * last).round().clamp(0.0, last) as usize
            });
            if self.hovered.replace(hovered) != hovered {
                self.tell();
                self.obj().queue_draw();
            }
        }

        /// Met à jour ce que la courbe dit d'elle : `caption`.
        pub(super) fn tell(&self) {
            let caption = match (self.plan.borrow().as_ref(), self.hovered.get()) {
                (Some(plan), Some(hovered)) => plan.periods[hovered].name.clone(),
                (Some(plan), None) => plan.span.clone(),
                (None, _) => String::new(),
            };
            if self.caption.replace(caption.clone()) != caption {
                self.obj().notify_caption();
            }
        }
    }
}

/// Les points qui portent leur nombre : celui qui est montré, le maximum et
/// le dernier, sauf s'ils sont voisins du point survolé.
fn numbered(peak: usize, last: usize, shown: usize) -> Vec<usize> {
    let mut numbered = vec![shown];
    let hovering = shown != last;
    if peak != shown && (!hovering || peak.abs_diff(shown) > 1) {
        numbered.push(peak);
    }
    if hovering && last != peak && last.abs_diff(shown) > 1 {
        numbered.push(last);
    }
    numbered
}

glib::wrapper! {
    pub struct Curve(ObjectSubclass<imp::Curve>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Curve {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Curve {
    /// Montre une courbe. Le lecteur d'écran reçoit ses nombres en une phrase.
    pub fn show(&self, plan: Plan) {
        let imp = self.imp();
        self.update_property(&[gtk::accessible::Property::Label(&plan.told())]);
        imp.plan.replace(Some(plan));
        imp.hovered.set(None);
        imp.tell();
        self.queue_draw();
    }
}

#[cfg(test)]
impl Curve {
    /// Survole le point de rang `index`, ou quitte la courbe.
    pub fn point_at(&self, index: Option<usize>) {
        let imp = self.imp();
        let points = imp
            .plan
            .borrow()
            .as_ref()
            .map_or(0, |plan| plan.periods.len());
        let (left, _, width, _) = imp.frame();
        imp.hover(index.map(|index| left + index as f64 / (points - 1) as f64 * width));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_peak_and_the_last_point_are_numbered() {
        // Sans survol, le dernier point est montré.
        assert_eq!(numbered(7, 11, 11), [11, 7]);
        assert_eq!(numbered(11, 11, 11), [11]);
        // Même voisin du dernier, le maximum garde son nombre.
        assert_eq!(numbered(10, 11, 11), [11, 10]);
    }

    #[test]
    fn a_hovered_point_hides_the_numbers_next_to_it() {
        assert_eq!(numbered(7, 11, 3), [3, 7, 11]);
        assert_eq!(numbered(7, 11, 6), [6, 11]);
        assert_eq!(numbered(7, 11, 7), [7, 11]);
        assert_eq!(numbered(7, 11, 10), [10, 7]);
        assert_eq!(numbered(11, 11, 10), [10]);
        assert_eq!(numbered(11, 11, 4), [4, 11]);
    }
}
