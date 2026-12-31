//! Les contours d'une page pendant sa première lecture
//! (`docs/chargement-et-erreurs.md`) : des formes grises aux places et aux
//! tailles du contenu.
//!
//! [`Skeleton`] porte les formes d'une page. Il ne les montre qu'après
//! 200 ms : une lecture plus courte ne montre rien. Elles pulsent lentement,
//! et restent fixes sous « réduire les animations ». Le lecteur d'écran les
//! ignore : la page annonce « Chargement ».
//!
//! Une page compose ses contours avec les formes de ce module ([`line`],
//! [`part`], [`block`], [`bar`], [`disc`]), rangées par [`row`] et
//! [`column`]. [`show`] fait apparaître le contenu une fois lu.

use std::cell::{Cell, RefCell};
use std::time::Duration;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::glib;

/// Ce que dure l'attente avant de montrer les contours.
pub const WAIT: Duration = Duration::from_millis(200);

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Skeleton {
        pub(super) waiting: RefCell<Option<glib::JoinHandle<()>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Skeleton {
        const NAME: &'static str = "OverkillSkeleton";
        type Type = super::Skeleton;
        type ParentType = adw::Bin;

        fn class_init(klass: &mut Self::Class) {
            klass.set_css_name("skeleton");
            klass.set_accessible_role(gtk::AccessibleRole::Presentation);
        }
    }

    impl ObjectImpl for Skeleton {}

    impl WidgetImpl for Skeleton {
        fn map(&self) {
            self.parent_map();
            let waiting = glib::spawn_future_local(glib::clone!(
                #[weak(rename_to = imp)]
                self,
                async move {
                    glib::timeout_future(WAIT).await;
                    imp.waiting.replace(None);
                    let obj = imp.obj();
                    obj.add_css_class("shown");
                    obj.announce("Chargement", gtk::AccessibleAnnouncementPriority::Medium);
                }
            ));
            self.waiting.replace(Some(waiting));
        }

        fn unmap(&self) {
            if let Some(waiting) = self.waiting.take() {
                waiting.abort();
            }
            self.obj().remove_css_class("shown");
            self.parent_unmap();
        }
    }

    impl BinImpl for Skeleton {}
}

glib::wrapper! {
    pub struct Skeleton(ObjectSubclass<imp::Skeleton>)
        @extends adw::Bin, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Default for Skeleton {
    fn default() -> Self {
        glib::Object::new()
    }
}

impl Skeleton {
    /// Pose les formes de la page.
    pub fn fill(&self, shapes: &gtk::Widget) {
        self.set_child(Some(shapes));
    }

    /// Vrai une fois l'attente passée : les formes se voient.
    pub fn is_shown(&self) -> bool {
        self.has_css_class("shown")
    }
}

/// La largeur d'une forme : en pixels, ou une part de la largeur offerte,
/// à partir de `from`.
#[derive(Clone, Copy)]
enum Width {
    Fixed(i32),
    Part { from: f64, share: f64 },
}

/// Une forme grise, de la couleur du texte de son parent : `skeleton` la
/// règle sur `neutral-soft`.
fn shape(width: Width, height: i32, radius: f64) -> gtk::Widget {
    let area = gtk::DrawingArea::builder()
        .content_height(height)
        .valign(gtk::Align::Center)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    match width {
        Width::Fixed(width) => {
            area.set_content_width(width);
            area.set_halign(gtk::Align::Start);
        }
        Width::Part { .. } => area.set_hexpand(true),
    }
    area.set_draw_func(move |area, cairo, offered, height| {
        let (offered, height) = (f64::from(offered), f64::from(height));
        let (left, width) = match width {
            Width::Fixed(_) => (0.0, offered),
            Width::Part { from, share } => (offered * from, offered * share),
        };
        if width <= 0.0 {
            return;
        }
        let radius = radius.min(height / 2.0).min(width / 2.0);
        let color = area.color();
        cairo.set_source_rgba(
            color.red().into(),
            color.green().into(),
            color.blue().into(),
            color.alpha().into(),
        );
        let (right, quarter) = (left + width, std::f64::consts::FRAC_PI_2);
        cairo.new_sub_path();
        cairo.arc(right - radius, radius, radius, -quarter, 0.0);
        cairo.arc(right - radius, height - radius, radius, 0.0, quarter);
        cairo.arc(
            left + radius,
            height - radius,
            radius,
            quarter,
            2.0 * quarter,
        );
        cairo.arc(left + radius, radius, radius, 2.0 * quarter, 3.0 * quarter);
        cairo.close_path();
        // Un dessin qui échoue laisse la forme vide.
        let _ = cairo.fill();
    });
    area.upcast()
}

/// Une ligne de texte, aux bouts ronds : 10 px de haut, 8 px pour une ligne
/// secondaire.
pub fn line(width: i32, height: i32) -> gtk::Widget {
    shape(Width::Fixed(width), height, f64::from(height) / 2.0)
}

/// Une ligne de texte qui prend une part de la largeur offerte.
pub fn part(share: f64, height: i32) -> gtk::Widget {
    bar(0.0, share, height, height / 2)
}

/// Un bloc de taille fixe : une puce, un interrupteur.
pub fn block(width: i32, height: i32, radius: i32) -> gtk::Widget {
    shape(Width::Fixed(width), height, f64::from(radius))
}

/// Un bloc qui commence à `from` et prend `share` de la largeur offerte.
pub fn bar(from: f64, share: f64, height: i32, radius: i32) -> gtk::Widget {
    shape(Width::Part { from, share }, height, f64::from(radius))
}

/// Un rond : une case à cocher, une planète.
pub fn disc(size: i32) -> gtk::Widget {
    block(size, size, size / 2)
}

fn pack(
    orientation: gtk::Orientation,
    gap: i32,
    children: impl IntoIterator<Item = gtk::Widget>,
) -> gtk::Widget {
    let pack = gtk::Box::new(orientation, gap);
    for child in children {
        pack.append(&child);
    }
    pack.upcast()
}

/// Des formes côte à côte, séparées de `gap`.
pub fn row(gap: i32, children: impl IntoIterator<Item = gtk::Widget>) -> gtk::Widget {
    pack(gtk::Orientation::Horizontal, gap, children)
}

/// Des formes l'une sous l'autre, séparées de `gap`.
pub fn column(gap: i32, children: impl IntoIterator<Item = gtk::Widget>) -> gtk::Widget {
    pack(gtk::Orientation::Vertical, gap, children)
}

/// Un vide qui pousse la forme suivante au bout de sa rangée.
pub fn gap() -> gtk::Widget {
    gtk::Box::builder().hexpand(true).build().upcast()
}

/// Le trait qui sépare deux parties d'une carte.
pub fn rule() -> gtk::Widget {
    gtk::Separator::new(gtk::Orientation::Horizontal).upcast()
}

thread_local! {
    /// Alterne deux animations identiques, pour repartir à chaque arrivée.
    static TURN: Cell<bool> = const { Cell::new(false) };
}

/// Fait apparaître le contenu d'une page qui vient d'être lue : un fondu,
/// et 4 px de montée.
pub fn arrive(content: &impl IsA<gtk::Widget>) {
    let turn = TURN.with(|turn| turn.replace(!turn.get()));
    let (on, off) = if turn {
        ("arrive-a", "arrive-b")
    } else {
        ("arrive-b", "arrive-a")
    };
    content.remove_css_class(off);
    content.add_css_class(on);
}

/// Montre la vue `page` d'une pile dont l'attente s'appelle `loading`. Ce
/// qui remplace l'attente arrive en fondu ; une vue déjà lue change sans
/// animation.
pub fn show(stack: &gtk::Stack, page: &str) {
    let waited = stack.visible_child_name().as_deref() == Some("loading");
    stack.set_visible_child_name(page);
    if waited
        && page != "loading"
        && let Some(content) = stack.visible_child()
    {
        arrive(&content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gtk::test]
    fn the_shapes_wait_before_they_show() {
        crate::testing::init_widgets();
        let skeleton = Skeleton::default();
        skeleton.fill(&column(8, [line(64, 10), part(0.5, 8)]));
        let window = gtk::Window::new();
        window.set_child(Some(&skeleton));
        window.present();
        assert!(!skeleton.is_shown());

        let context = glib::MainContext::default();
        context.block_on(glib::timeout_future(WAIT + Duration::from_millis(100)));
        assert!(skeleton.is_shown());

        // Une page qui quitte l'écran repart de zéro.
        window.set_visible(false);
        assert!(!skeleton.is_shown());
        window.destroy();
    }

    #[gtk::test]
    fn a_short_reading_shows_nothing() {
        crate::testing::init_widgets();
        let skeleton = Skeleton::default();
        let window = gtk::Window::new();
        window.set_child(Some(&skeleton));
        window.present();
        window.set_visible(false);

        let context = glib::MainContext::default();
        context.block_on(glib::timeout_future(WAIT + Duration::from_millis(100)));
        assert!(!skeleton.is_shown());
        window.destroy();
    }

    #[gtk::test]
    fn each_arrival_plays_again() {
        crate::testing::init_widgets();
        let content = gtk::Box::default();
        arrive(&content);
        let first = content.has_css_class("arrive-a");
        assert_ne!(first, content.has_css_class("arrive-b"));
        arrive(&content);
        assert_ne!(first, content.has_css_class("arrive-a"));
        assert_ne!(first, !content.has_css_class("arrive-b"));
    }
}
