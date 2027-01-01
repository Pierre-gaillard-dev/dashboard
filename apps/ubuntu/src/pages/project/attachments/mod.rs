//! Les pièces jointes du ticket ouvert : leurs vignettes sous les
//! sous-tickets, l'ajout d'un fichier, son envoi, son ouverture et son
//! retrait (`docs/projets-et-tickets.md`, « Pièces jointes »).

mod local;
mod tile;
mod viewer;

use std::cell::{OnceCell, RefCell};

use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{CompositeTemplate, TemplateChild, gdk, gio, glib};

use tile::Tile;
use viewer::Viewer;

use crate::models::{Attachment, is_image};
use crate::pages::attempt::attempt;
use crate::services::attachments::Attachments;
use crate::services::board::Board;
use crate::ui;

const COLUMNS: usize = 4;
const REMOVE_REFUSED: &str = "Le fichier n'a pas été retiré";
const RESTORE_REFUSED: &str = "Le fichier n'a pas été remis";
const OPEN_REFUSED: &str = "Le fichier n'a pas pu être ouvert";

/// Ce qu'une vignette montre : un fichier joint, ou un fichier qui part.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Key {
    File(String),
    Pending(u32),
}

mod imp {
    use super::*;

    #[derive(Default, CompositeTemplate)]
    #[template(resource = "/dev/overkill/Dashboard/ui/attachments_section.ui")]
    pub struct AttachmentsSection {
        #[template_child]
        pub(super) head: TemplateChild<gtk::Box>,
        #[template_child]
        pub(super) count: TemplateChild<gtk::Label>,
        #[template_child]
        pub(super) add: TemplateChild<gtk::Button>,
        #[template_child]
        pub(super) grid: TemplateChild<gtk::Grid>,
        #[template_child]
        pub(super) add_first: TemplateChild<gtk::Button>,
        #[template_child]
        pub(super) unread: TemplateChild<gtk::Box>,
        #[template_child]
        pub(super) retry: TemplateChild<gtk::Button>,
        pub(super) board: OnceCell<Board>,
        pub(super) toast: OnceCell<ui::Toast>,
        /// Le ticket dont les fichiers sont montrés.
        pub(super) ticket: RefCell<Option<String>>,
        /// Les vignettes affichées, dans l'ordre : elles ne sont refaites
        /// que si les fichiers changent.
        pub(super) tiles: RefCell<Vec<(Key, Tile)>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for AttachmentsSection {
        const NAME: &'static str = "OverkillAttachmentsSection";
        type Type = super::AttachmentsSection;
        type ParentType = gtk::Box;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
            klass.set_css_name("attachments");
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for AttachmentsSection {}
    impl WidgetImpl for AttachmentsSection {}
    impl BoxImpl for AttachmentsSection {}
}

glib::wrapper! {
    pub struct AttachmentsSection(ObjectSubclass<imp::AttachmentsSection>)
        @extends gtk::Box, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Orientable;
}

impl AttachmentsSection {
    pub fn ensure_type() {
        <Self as glib::prelude::StaticType>::static_type();
    }

    /// Branche la section sur les tickets du projet et sur le toast de
    /// l'onglet, qui confirme un retrait et dit une action refusée.
    pub fn setup(&self, board: &Board, toast: &ui::Toast) {
        let imp = self.imp();
        imp.board
            .set(board.clone())
            .expect("la section n'est branchée qu'une fois");
        imp.toast.set(toast.clone()).ok();
        board.attachments().connect_changed(glib::clone!(
            #[weak(rename_to = section)]
            self,
            move |_, ticket| {
                if section.ticket().as_deref() == Some(ticket) {
                    section.refresh();
                }
            }
        ));
        for button in [&*imp.add, &*imp.add_first] {
            button.connect_clicked(glib::clone!(
                #[weak(rename_to = section)]
                self,
                move |_| section.choose()
            ));
        }
        imp.retry.connect_clicked(glib::clone!(
            #[weak(rename_to = section)]
            self,
            move |_| section.read()
        ));
    }

    fn board(&self) -> &Board {
        self.imp().board.get().expect("la section est branchée")
    }

    fn attachments(&self) -> &Attachments {
        self.board().attachments()
    }

    fn toast(&self) -> &ui::Toast {
        self.imp().toast.get().expect("la section est branchée")
    }

    /// Le ticket montré.
    pub fn ticket(&self) -> Option<String> {
        self.imp().ticket.borrow().clone()
    }

    /// Montre les fichiers d'un ticket, et les relit : ceux qu'on connaît
    /// déjà s'affichent en attendant.
    pub fn show(&self, ticket: Option<&str>) {
        if self.ticket().as_deref() == ticket {
            return;
        }
        self.imp().ticket.replace(ticket.map(str::to_owned));
        self.refresh();
        self.read();
    }

    fn read(&self) {
        let Some(ticket) = self.ticket() else {
            return;
        };
        // Une section disparue avant que la lecture parte ne lit rien.
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = section)]
            self,
            async move {
                let attachments = section.attachments().clone();
                drop(section);
                attachments.read(&ticket).await;
            }
        ));
    }

    fn files(&self) -> Vec<Attachment> {
        self.ticket()
            .and_then(|ticket| self.attachments().files(&ticket))
            .unwrap_or_default()
    }

    fn refresh(&self) {
        let imp = self.imp();
        let Some(ticket) = self.ticket() else {
            self.set_visible(false);
            self.place(Vec::new());
            return;
        };
        let attachments = self.attachments();
        let files = attachments.files(&ticket);
        let pending = attachments.pending(&ticket);
        let known = files.is_some();
        let files = files.unwrap_or_default();
        let unread = attachments.failed(&ticket) && !known;
        let empty = files.is_empty() && pending.is_empty();

        // Rien à montrer tant que la première lecture n'a rien dit.
        self.set_visible(known || unread || !empty);
        imp.head.set_visible(!empty);
        imp.grid.set_visible(!empty);
        imp.count.set_label(&files.len().to_string());
        imp.count.set_visible(!files.is_empty());
        imp.add_first.set_visible(empty && known);
        imp.unread.set_visible(unread);

        let mut old = imp.tiles.take();
        let mut tiles = Vec::with_capacity(files.len() + pending.len());
        for file in &files {
            let key = Key::File(file.id.clone());
            let tile = take(&mut old, &key).unwrap_or_else(|| self.file_tile(file));
            tiles.push((key, tile));
        }
        for pending in &pending {
            let key = Key::Pending(pending.key);
            let tile = take(&mut old, &key).unwrap_or_else(|| {
                let tile = self.tile(&key);
                let picture = pending
                    .content
                    .clone()
                    .filter(|_| is_image(&pending.mime))
                    .map(|content| async move { Some(content) });
                if let Some(picture) = picture {
                    decorate(&tile, picture);
                }
                tile
            });
            tile.show_pending(pending);
            tiles.push((key, tile));
        }
        self.place(tiles);
    }

    /// Pose les vignettes dans la grille, si elles ont changé.
    fn place(&self, tiles: Vec<(Key, Tile)>) {
        let imp = self.imp();
        // La grille dit ce qu'elle montre déjà.
        let unchanged = grid_children(&imp.grid).iter().eq(tiles
            .iter()
            .map(|(_, tile)| tile.root.upcast_ref::<gtk::Widget>()));
        if !unchanged {
            while let Some(child) = imp.grid.first_child() {
                imp.grid.remove(&child);
            }
            for (index, (_, tile)) in tiles.iter().enumerate() {
                let (column, row) = (index % COLUMNS, index / COLUMNS);
                imp.grid.attach(&tile.root, column as i32, row as i32, 1, 1);
            }
            // Une ligne incomplète garde ses quatre colonnes.
            for column in tiles.len()..COLUMNS {
                let filler = gtk::Box::default();
                filler.add_css_class("attachment-filler");
                imp.grid.attach(&filler, column as i32, 0, 1, 1);
            }
        }
        imp.tiles.replace(tiles);
    }

    fn tile(&self, key: &Key) -> Tile {
        let tile = Tile::new();
        tile.root.set_hexpand(true);
        tile.open.connect_clicked(glib::clone!(
            #[weak(rename_to = section)]
            self,
            #[strong]
            key,
            move |_| section.open(&key)
        ));
        tile.remove.connect_clicked(glib::clone!(
            #[weak(rename_to = section)]
            self,
            #[strong]
            key,
            move |_| section.remove(&key)
        ));
        tile
    }

    fn file_tile(&self, file: &Attachment) -> Tile {
        let tile = self.tile(&Key::File(file.id.clone()));
        tile.show_file(file);
        if file.is_image() {
            let (attachments, id) = (self.attachments().clone(), file.id.clone());
            decorate(&tile, async move { attachments.content(&id).await });
        }
        tile
    }

    fn find(&self, key: &Key) -> Option<Attachment> {
        let Key::File(id) = key else {
            return None;
        };
        self.files().into_iter().find(|file| file.id == *id)
    }

    /// La fenêtre qui montre une image du ticket en grand, avec les autres.
    fn viewer(&self, image: &Attachment) -> Viewer {
        let images: Vec<Attachment> = self
            .files()
            .into_iter()
            .filter(Attachment::is_image)
            .collect();
        let index = images
            .iter()
            .position(|other| other.id == image.id)
            .unwrap_or_default();
        Viewer::new(self.attachments(), images, index)
    }

    /// Ouvre un fichier : une image en grand, un autre dans son application.
    fn open(&self, key: &Key) {
        let Some(file) = self.find(key) else {
            return;
        };
        if file.is_image() {
            self.viewer(&file).present(Some(self));
            return;
        }
        let attachments = self.attachments().clone();
        let window = self.root().and_downcast::<gtk::Window>();
        attempt(
            &self.board().link(),
            self.toast(),
            OPEN_REFUSED,
            move || {
                let (attachments, file, window) =
                    (attachments.clone(), file.clone(), window.clone());
                async move { local::open_outside(&attachments, &file, window).await }
            },
            |_| {},
        );
    }

    /// Retire un fichier joint, ou écarte un fichier refusé.
    fn remove(&self, key: &Key) {
        let attachments = self.attachments().clone();
        if let (Key::Pending(pending), Some(ticket)) = (key, self.ticket()) {
            attachments.dismiss(&ticket, *pending);
            return;
        }
        let Some(file) = self.find(key) else {
            return;
        };
        attempt(
            &self.board().link(),
            self.toast(),
            REMOVE_REFUSED,
            move || {
                let (attachments, file) = (attachments.clone(), file.clone());
                async move { attachments.remove(&file).await }
            },
            glib::clone!(
                #[weak(rename_to = section)]
                self,
                move |removed| {
                    if removed {
                        section.offer_restore();
                    }
                }
            ),
        );
    }

    /// Confirme un retrait : « Annuler » remet le fichier.
    fn offer_restore(&self) {
        let link = self.board().link();
        let toast = self.toast().clone();
        let attachments = self.attachments().clone();
        self.toast().show_undoable("Fichier retiré", move || {
            let attachments = attachments.clone();
            attempt(
                &link,
                &toast,
                RESTORE_REFUSED,
                move || {
                    let attachments = attachments.clone();
                    async move { attachments.restore().await }
                },
                |_| {},
            );
        });
    }

    /// Demande quels fichiers joindre.
    fn choose(&self) {
        let Some(ticket) = self.ticket() else {
            return;
        };
        let window = self.root().and_downcast::<gtk::Window>();
        glib::spawn_future_local(glib::clone!(
            #[weak(rename_to = section)]
            self,
            async move {
                let chooser = gtk::FileDialog::builder()
                    .title("Joindre des fichiers")
                    .accept_label("Joindre")
                    .build();
                // Une fenêtre refermée sans choix ne joint rien.
                let Ok(chosen) = chooser.open_multiple_future(window.as_ref()).await else {
                    return;
                };
                let files = chosen.iter::<gio::File>().flatten().collect();
                section.attach_to(&ticket, files);
            }
        ));
    }

    /// Joint des fichiers au ticket montré : choisis, déposés ou collés.
    /// Chacun part de son côté, un refus n'arrête pas les autres.
    pub fn attach(&self, files: Vec<gio::File>) {
        if let Some(ticket) = self.ticket() {
            self.attach_to(&ticket, files);
        }
    }

    fn attach_to(&self, ticket: &str, files: Vec<gio::File>) {
        for file in files {
            let (attachments, ticket) = (self.attachments().clone(), ticket.to_owned());
            glib::spawn_future_local(async move {
                local::attach(&attachments, &ticket, &file).await;
            });
        }
    }

    /// Joint une image collée au ticket montré.
    pub fn attach_texture(&self, texture: gdk::Texture) {
        let Some(ticket) = self.ticket() else {
            return;
        };
        let attachments = self.attachments().clone();
        glib::spawn_future_local(async move {
            local::attach_texture(&attachments, &ticket, texture).await;
        });
    }
}

/// Pour une capture d'écran.
#[cfg(debug_assertions)]
impl AttachmentsSection {
    /// Ouvre la pièce jointe de ce rang, comme un clic sur sa vignette.
    pub fn open_at(&self, index: usize) {
        if let Some(file) = self.files().get(index) {
            self.open(&Key::File(file.id.clone()));
        }
    }
}

/// Retire de `tiles` la vignette de `key`, si elle existe déjà.
fn take(tiles: &mut Vec<(Key, Tile)>, key: &Key) -> Option<Tile> {
    let found = tiles.iter().position(|(other, _)| other == key)?;
    Some(tiles.swap_remove(found).1)
}

/// Les vignettes d'une grille, dans l'ordre de lecture.
fn grid_children(grid: &gtk::Grid) -> Vec<gtk::Widget> {
    let mut children = Vec::new();
    let mut next = grid.first_child();
    while let Some(child) = next {
        next = child.next_sibling();
        if !child.has_css_class("attachment-filler") {
            children.push(child);
        }
    }
    children
}

/// Pose sur une vignette l'image que `content` finit par donner. Une
/// vignette disparue entre-temps ne fait rien lire.
fn decorate(tile: &Tile, content: impl Future<Output = Option<bytes::Bytes>> + 'static) {
    let slot = tile.picture_slot();
    glib::spawn_future_local(async move {
        if slot.upgrade().is_none() {
            return;
        }
        let Some(content) = content.await else {
            return;
        };
        if let Some(texture) = local::thumbnail(content).await {
            tile::set_picture(&slot, &texture);
        }
    });
}

/// Ce qu'un test lit et fait de la section.
#[cfg(test)]
impl AttachmentsSection {
    pub fn tiles(&self) -> Vec<Tile> {
        let tiles = self.imp().tiles.borrow();
        tiles.iter().map(|(_, tile)| tile.clone()).collect()
    }

    pub fn titles(&self) -> Vec<String> {
        self.tiles().iter().map(Tile::title).collect()
    }

    pub fn count(&self) -> String {
        self.imp().count.label().to_string()
    }

    /// La section n'a que sa ligne « Ajouter un fichier ».
    pub fn is_bare(&self) -> bool {
        let imp = self.imp();
        imp.add_first.is_visible() && !imp.head.is_visible() && !imp.grid.is_visible()
    }

    pub fn is_unread(&self) -> bool {
        self.imp().unread.is_visible()
    }

    /// La fenêtre de l'image numéro `index` parmi les vignettes.
    pub fn viewer_of(&self, index: usize) -> Viewer {
        let file = self.files()[index].clone();
        self.viewer(&file)
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    use super::*;
    use crate::services::attachments::tests::{PIXEL, file, file_id, mount_files};
    use crate::services::attachments::{LocalFile, TOO_LARGE};
    use crate::services::board::tests::id;
    use crate::services::session::Session;
    use crate::services::session::tests::{MemoryStore, on_gtk_loop, prepare, server, session};

    /// Laisse tourner la boucle jusqu'à ce que `done` soit vrai.
    async fn until(done: impl Fn() -> bool) {
        for _ in 0..400 {
            if done() {
                return;
            }
            glib::timeout_future(std::time::Duration::from_millis(5)).await;
        }
        panic!("l'état attendu n'est pas arrivé");
    }

    /// Attend que plus aucun appel ne parte : ce qu'un test a lancé ne
    /// déborde pas sur le suivant, qui peut reprendre le même faux serveur.
    async fn quiet(api: &wiremock::MockServer) {
        let calls = async || api.received_requests().await.unwrap_or_default().len();
        loop {
            let before = calls().await;
            glib::timeout_future(std::time::Duration::from_millis(30)).await;
            if calls().await == before {
                return;
            }
        }
    }

    async fn section(session: &Session) -> (AttachmentsSection, Board, ui::Toast) {
        session.restore().await;
        let board = Board::new(session);
        let toast = ui::Toast::new();
        let section: AttachmentsSection = glib::Object::new();
        section.setup(&board, &toast);
        (section, board, toast)
    }

    #[gtk::test]
    fn the_files_of_the_ticket_show_as_tiles() {
        let api = prepare(async {
            let api = server().await;
            mount_files(&api).await;
            // Le ticket 2 n'a aucun fichier.
            Mock::given(method("GET"))
                .and(path(format!("/v1/tickets/{}/attachments", id(2))))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            let (section, _board, _toast) = section(&session).await;
            // Sans ticket, puis avant la première lecture : rien.
            assert!(!section.is_visible());
            section.show(Some(&id(1)));
            assert!(!section.is_visible());

            until(|| section.tiles().len() == 2).await;
            assert!(section.is_visible() && !section.is_bare());
            assert_eq!(section.titles(), ["maquette.png", "notes.pdf"]);
            assert_eq!(section.count(), "2");
            let tiles = section.tiles();
            assert_eq!(tiles[0].detail(), "248 Ko");
            assert_eq!(tiles[1].detail(), "84 Ko");
            // L'image montre son contenu, l'autre fichier l'icône de son type.
            until(|| tiles[0].shows_picture()).await;
            assert!(!tiles[1].shows_picture());

            // Un ticket sans fichier n'a que la ligne d'ajout.
            section.show(Some(&id(2)));
            until(|| section.is_bare()).await;
            assert!(section.tiles().is_empty());

            // Un ticket dont les fichiers ne se lisent pas le dit.
            section.show(Some(&id(9)));
            until(|| section.is_unread()).await;
            assert!(!section.is_bare());

            // De retour sur le premier : ses fichiers sont là tout de suite.
            section.show(Some(&id(1)));
            assert_eq!(section.titles(), ["maquette.png", "notes.pdf"]);
            quiet(&api).await;
        });
    }

    #[gtk::test]
    fn a_file_is_sent_refused_removed_and_put_back() {
        let api = prepare(async {
            let api = server().await;
            // L'envoi prend un instant : de quoi voir le fichier partir.
            Mock::given(method("POST"))
                .and(path(format!("/v1/tickets/{}/attachments", id(1))))
                .respond_with(
                    ResponseTemplate::new(201)
                        .set_body_json(file(3, "croquis.png", "image/png", 69))
                        .set_delay(std::time::Duration::from_millis(150)),
                )
                .with_priority(1)
                .mount(&api)
                .await;
            mount_files(&api).await;
            api
        });
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            let (section, board, toast) = section(&session).await;
            section.show(Some(&id(1)));
            until(|| section.tiles().len() == 2).await;
            let attachments = board.attachments().clone();

            // Un fichier qui part a sa vignette, estompée, puis rejoint les autres.
            let sending = glib::spawn_future_local({
                let attachments = attachments.clone();
                async move {
                    let file = LocalFile {
                        name: "croquis.png".to_owned(),
                        mime: "image/png".to_owned(),
                        content: bytes::Bytes::from_static(PIXEL),
                    };
                    attachments.send(&id(1), file).await
                }
            });
            until(|| section.tiles().len() == 3).await;
            let last = section.tiles()[2].clone();
            assert!(last.is_sending() && last.detail().starts_with("Envoi, "));
            assert!(sending.await.unwrap());
            assert_eq!(
                section.titles(),
                ["maquette.png", "notes.pdf", "croquis.png"]
            );
            assert!(!section.tiles()[2].is_sending());
            assert_eq!(section.count(), "3");

            // Un fichier refusé reste avec sa raison, jusqu'à être écarté.
            attachments.refuse(&id(1), "film.mkv", "video/x-matroska", 3 << 30, TOO_LARGE);
            let refused = section.tiles()[3].clone();
            assert!(refused.is_refused());
            assert_eq!(refused.detail(), "Plus de 20 Mo");
            assert_eq!(section.count(), "3");
            refused.remove.emit_clicked();
            assert_eq!(section.tiles().len(), 3);

            // Retiré, un fichier revient par « Annuler ».
            let kept = section.tiles()[1].clone();
            section.tiles()[0].remove.emit_clicked();
            until(|| section.tiles().len() == 2).await;
            assert_eq!(section.titles(), ["notes.pdf", "croquis.png"]);
            // Les vignettes qui restent ne sont pas refaites.
            assert_eq!(section.tiles()[0].root, kept.root);
            assert_eq!(toast.text(), "Fichier retiré");
            assert!(toast.offers_undo());
            toast.undo();
            until(|| section.tiles().len() == 3).await;
            assert_eq!(
                section.titles(),
                ["maquette.png", "notes.pdf", "croquis.png"]
            );

            // Un retrait que l'API refuse laisse le fichier et le dit.
            section.tiles()[1].remove.emit_clicked();
            until(|| toast.refuses()).await;
            assert_eq!(toast.text(), "Le fichier n'a pas été retiré");
            assert_eq!(section.tiles().len(), 3);
            quiet(&api).await;
        });
    }

    #[gtk::test]
    fn an_image_opens_large_among_the_images_of_the_ticket() {
        let api = prepare(async {
            let api = server().await;
            Mock::given(method("GET"))
                .and(path(format!("/v1/tickets/{}/attachments", id(1))))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                    file(1, "maquette.png", "image/png", 248 * 1024),
                    file(2, "notes.pdf", "application/pdf", 84 * 1024),
                    file(3, "croquis.png", "image/png", 3 * 1024),
                ])))
                .mount(&api)
                .await;
            Mock::given(method("GET"))
                .and(path(format!("/v1/attachments/{}/content", file_id(1))))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(PIXEL))
                .mount(&api)
                .await;
            // Le contenu de la troisième n'est pas une image.
            Mock::given(method("GET"))
                .and(path(format!("/v1/attachments/{}/content", file_id(3))))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(b"rien".to_vec()))
                .mount(&api)
                .await;
            api
        });
        on_gtk_loop(async {
            crate::testing::init_widgets();
            let session = session(api.uri(), MemoryStore::holding("renouv-1"), None);
            let (section, _board, _toast) = section(&session).await;
            section.show(Some(&id(1)));
            until(|| section.tiles().len() == 3).await;

            let viewer = Rc::new(section.viewer_of(0));
            assert_eq!(viewer.title(), "maquette.png");
            assert_eq!(viewer.weight(), "248 Ko");
            assert!(viewer.offers_steps());
            until(|| viewer.page() == "image").await;

            // La flèche saute le fichier qui n'est pas une image.
            viewer.next();
            assert_eq!(viewer.title(), "croquis.png");
            until(|| viewer.page() == "failed").await;
            // Après la dernière vient la première, et inversement.
            viewer.next();
            assert_eq!(viewer.title(), "maquette.png");
            until(|| viewer.page() == "image").await;
            viewer.previous();
            assert_eq!(viewer.title(), "croquis.png");
            quiet(&api).await;
        });
    }
}
