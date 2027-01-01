//! Une image jointe ouverte en grand. Les flèches, à l'écran ou au clavier,
//! passent d'une image du ticket à l'autre.

use std::cell::{Cell, OnceCell, RefCell};

use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{CompositeTemplate, TemplateChild, gdk, glib};

use super::local;
use crate::models::Attachment;
use crate::services::attachments::Attachments;
use crate::ui;

mod imp {
    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/dev/overkill/Dashboard/ui/attachment_viewer.ui")]
    pub struct Viewer {
        #[template_child]
        pub(super) name: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) weight: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) unsaved: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) save: TemplateChild<gtk::Button>,
        #[template_child]
        pub(super) close: TemplateChild<gtk::Button>,
        #[template_child]
        pub(super) stage: TemplateChild<gtk::Stack>,
        #[template_child]
        pub(super) picture: TemplateChild<gtk::Picture>,
        #[template_child]
        pub(super) previous: TemplateChild<gtk::Button>,
        #[template_child]
        pub(super) next: TemplateChild<gtk::Button>,
        pub(super) attachments: OnceCell<Attachments>,
        /// Les images du ticket, dans l'ordre de leurs vignettes.
        pub(super) images: RefCell<Vec<Attachment>>,
        pub(super) index: Cell<usize>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Viewer {
        const NAME: &'static str = "OverkillAttachmentViewer";
        type Type = super::Viewer;
        type ParentType = adw::Dialog;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for Viewer {
        fn constructed(&self) {
            self.parent_constructed();
            let viewer = self.obj();
            ui::dialog::close_on_click_outside(&*viewer);
            self.close.connect_clicked(glib::clone!(
                #[weak]
                viewer,
                move |_| {
                    viewer.close();
                }
            ));
            self.previous.connect_clicked(glib::clone!(
                #[weak]
                viewer,
                move |_| viewer.step(-1)
            ));
            self.next.connect_clicked(glib::clone!(
                #[weak]
                viewer,
                move |_| viewer.step(1)
            ));
            self.save.connect_clicked(glib::clone!(
                #[weak]
                viewer,
                move |_| viewer.save_as()
            ));
            let keys = gtk::EventControllerKey::new();
            keys.connect_key_pressed(glib::clone!(
                #[weak]
                viewer,
                #[upgrade_or]
                glib::Propagation::Proceed,
                move |_, key, _, _| {
                    match key {
                        gdk::Key::Left | gdk::Key::KP_Left => viewer.step(-1),
                        gdk::Key::Right | gdk::Key::KP_Right => viewer.step(1),
                        _ => return glib::Propagation::Proceed,
                    }
                    glib::Propagation::Stop
                }
            ));
            viewer.add_controller(keys);
        }
    }

    impl WidgetImpl for Viewer {}
    impl AdwDialogImpl for Viewer {}
}

glib::wrapper! {
    pub struct Viewer(ObjectSubclass<imp::Viewer>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl Viewer {
    /// Prépare la fenêtre sur l'image `index` de `images`.
    pub fn new(attachments: &Attachments, images: Vec<Attachment>, index: usize) -> Self {
        let viewer: Self = glib::Object::new();
        let imp = viewer.imp();
        imp.attachments.set(attachments.clone()).ok();
        let several = images.len() > 1;
        imp.previous.set_visible(several);
        imp.next.set_visible(several);
        imp.images.replace(images);
        viewer.show(index);
        viewer
    }

    fn current(&self) -> Option<Attachment> {
        let imp = self.imp();
        imp.images.borrow().get(imp.index.get()).cloned()
    }

    /// Passe à l'image d'avant ou d'après. Après la dernière vient la première.
    fn step(&self, by: isize) {
        let imp = self.imp();
        let count = imp.images.borrow().len();
        if count < 2 {
            return;
        }
        let next = (imp.index.get() as isize + by).rem_euclid(count as isize);
        self.show(next as usize);
    }

    fn show(&self, index: usize) {
        let imp = self.imp();
        imp.index.set(index);
        let Some(image) = self.current() else {
            return;
        };
        imp.name.set_label(&image.name);
        imp.weight.set_label(&image.weight());
        imp.unsaved.set_visible(false);
        self.update_property(&[gtk::accessible::Property::Label(&image.name)]);
        imp.stage.set_visible_child_name("loading");
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = viewer)]
            self,
            async move {
                let imp = viewer.imp();
                let attachments = imp.attachments.get().expect("la fenêtre a son service");
                let texture = match attachments.content(&image.id).await {
                    Some(content) => local::picture(content).await,
                    None => None,
                };
                // Une autre image a pu être demandée entre-temps.
                if imp.index.get() != index {
                    return;
                }
                match texture {
                    Some(texture) => {
                        imp.picture.set_paintable(Some(&texture));
                        imp.picture
                            .update_property(&[gtk::accessible::Property::Label(&image.name)]);
                        imp.stage.set_visible_child_name("image");
                    }
                    None => imp.stage.set_visible_child_name("failed"),
                }
            }
        ));
    }

    /// Demande où enregistrer l'image affichée, puis l'y écrit.
    fn save_as(&self) {
        let Some(image) = self.current() else {
            return;
        };
        let window = self.root().and_downcast::<gtk::Window>();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = viewer)]
            self,
            async move {
                let imp = viewer.imp();
                imp.unsaved.set_visible(false);
                let chooser = gtk::FileDialog::builder()
                    .title("Enregistrer sous")
                    .initial_name(&image.name)
                    .build();
                // Une fenêtre refermée sans choix n'est pas un échec.
                let Ok(target) = chooser.save_future(window.as_ref()).await else {
                    return;
                };
                let attachments = imp.attachments.get().expect("la fenêtre a son service");
                let saved = match attachments.content(&image.id).await {
                    Some(content) => local::save(&target, content).await,
                    None => false,
                };
                imp.unsaved.set_visible(!saved);
            }
        ));
    }
}

/// Ce qu'un test lit et fait de la fenêtre.
#[cfg(test)]
impl Viewer {
    pub fn title(&self) -> String {
        self.imp().name.label().to_string()
    }

    pub fn weight(&self) -> String {
        self.imp().weight.label().to_string()
    }

    pub fn page(&self) -> String {
        self.imp()
            .stage
            .visible_child_name()
            .unwrap_or_default()
            .to_string()
    }

    pub fn offers_steps(&self) -> bool {
        self.imp().next.is_visible() && self.imp().previous.is_visible()
    }

    pub fn next(&self) {
        self.imp().next.emit_clicked();
    }

    pub fn previous(&self) {
        self.imp().previous.emit_clicked();
    }
}
