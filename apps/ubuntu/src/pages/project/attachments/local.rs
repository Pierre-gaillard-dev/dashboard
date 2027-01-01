//! Les fichiers de l'ordinateur : lire celui qu'on joint, décoder une image,
//! poser un fichier joint sur le disque pour l'ouvrir ailleurs.

use std::path::{Path, PathBuf};

use bytes::Bytes;
use gtk::prelude::*;
use gtk::{gdk, gdk_pixbuf, gio, glib};

use crate::models::Attachment;
use crate::services::attachments::{Attachments, LocalFile, MAX_BYTES, TOO_LARGE};

const UNREADABLE: &str = "Fichier illisible";
const FOLDER: &str = "Dossier refusé";
/// Le nom d'une image collée : le presse-papiers n'en donne pas.
const PASTED: &str = "Image collée.png";

/// La plus grande vignette, en pixels : deux fois sa taille à l'écran.
const THUMB: (i32, i32) = (432, 296);

/// Lit un fichier choisi, déposé ou collé, puis le joint au ticket. Un
/// fichier trop lourd est refusé sur son poids, sans être lu.
pub async fn attach(attachments: &Attachments, ticket: &str, file: &gio::File) {
    let fallback = || {
        file.basename()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Fichier".to_owned())
    };
    let info = file
        .query_info_future(
            "standard::display-name,standard::content-type,standard::size,standard::type",
            gio::FileQueryInfoFlags::NONE,
            glib::Priority::DEFAULT,
        )
        .await;
    let Ok(info) = info else {
        attachments.refuse(ticket, &fallback(), "", 0, UNREADABLE);
        return;
    };
    let name = info.display_name().to_string();
    let size = u64::try_from(info.size()).unwrap_or_default();
    let mime = info
        .content_type()
        .and_then(|kind| gio::content_type_get_mime_type(&kind))
        .map(|mime| mime.to_string())
        .unwrap_or_default();
    if info.file_type() == gio::FileType::Directory {
        attachments.refuse(ticket, &name, "", 0, FOLDER);
        return;
    }
    if size > MAX_BYTES {
        attachments.refuse(ticket, &name, &mime, size, TOO_LARGE);
        return;
    }
    match file.load_contents_future().await {
        Ok((content, _)) => {
            let content = Bytes::copy_from_slice(&content);
            attachments
                .send(
                    ticket,
                    LocalFile {
                        name,
                        mime,
                        content,
                    },
                )
                .await;
        }
        Err(error) => {
            glib::g_warning!("overkill", "pièce jointe : {error}");
            attachments.refuse(ticket, &name, &mime, size, UNREADABLE);
        }
    }
}

/// Joint une image collée : elle part en PNG.
pub async fn attach_texture(attachments: &Attachments, ticket: &str, texture: gdk::Texture) {
    let encoded = gio::spawn_blocking(move || texture.save_to_png_bytes()).await;
    let Ok(png) = encoded else {
        return;
    };
    let file = LocalFile {
        name: PASTED.to_owned(),
        mime: "image/png".to_owned(),
        content: Bytes::copy_from_slice(&png),
    };
    attachments.send(ticket, file).await;
}

/// Décode une image pour sa vignette, hors du fil de l'interface. `None` si
/// ce n'est pas une image lisible.
pub async fn thumbnail(content: Bytes) -> Option<gdk::Texture> {
    let decoded = gio::spawn_blocking(move || {
        let stream = gio::MemoryInputStream::from_bytes(&glib::Bytes::from_owned(content));
        let pixbuf = gdk_pixbuf::Pixbuf::from_stream_at_scale(
            &stream,
            THUMB.0,
            THUMB.1,
            true,
            gio::Cancellable::NONE,
        )
        .ok()?;
        // Une photo dit parfois dans quel sens elle a été prise.
        let pixbuf = pixbuf.apply_embedded_orientation().unwrap_or(pixbuf);
        let format = if pixbuf.has_alpha() {
            gdk::MemoryFormat::R8g8b8a8
        } else {
            gdk::MemoryFormat::R8g8b8
        };
        let texture = gdk::MemoryTexture::new(
            pixbuf.width(),
            pixbuf.height(),
            format,
            &pixbuf.read_pixel_bytes(),
            usize::try_from(pixbuf.rowstride()).ok()?,
        );
        Some(texture.upcast::<gdk::Texture>())
    });
    decoded.await.ok().flatten()
}

/// Décode une image entière, pour la montrer en grand.
pub async fn picture(content: Bytes) -> Option<gdk::Texture> {
    let decoded = gio::spawn_blocking(move || {
        gdk::Texture::from_bytes(&glib::Bytes::from_owned(content)).ok()
    });
    decoded.await.ok().flatten()
}

/// Le dossier où un fichier joint est posé avant de s'ouvrir ailleurs.
fn cache() -> PathBuf {
    glib::user_cache_dir().join("overkill").join("attachments")
}

/// Le nom du fichier sur le disque : celui de la pièce jointe, sans chemin.
fn disk_name(name: &str) -> String {
    Path::new(name)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "fichier".to_owned())
}

/// Pose un fichier joint dans `folder`, sous un dossier à son identifiant :
/// deux fichiers du même nom ne s'écrasent pas.
pub fn store(folder: &Path, file: &Attachment, content: &[u8]) -> std::io::Result<PathBuf> {
    let folder = folder.join(disk_name(&file.id));
    std::fs::create_dir_all(&folder)?;
    let path = folder.join(disk_name(&file.name));
    std::fs::write(&path, content)?;
    Ok(path)
}

/// Ouvre un fichier joint dans l'application par défaut de l'ordinateur.
/// Renvoie faux s'il n'a pas pu être lu, posé ou ouvert.
pub async fn open_outside(
    attachments: &Attachments,
    file: &Attachment,
    window: Option<gtk::Window>,
) -> bool {
    let Some(content) = attachments.content(&file.id).await else {
        return false;
    };
    let stored = gio::spawn_blocking({
        let file = file.clone();
        move || store(&cache(), &file, &content)
    })
    .await;
    let Ok(Ok(path)) = stored else {
        return false;
    };
    gtk::FileLauncher::new(Some(&gio::File::for_path(path)))
        .launch_future(window.as_ref())
        .await
        .inspect_err(|error| glib::g_warning!("overkill", "pièce jointe : {error}"))
        .is_ok()
}

/// Enregistre un fichier joint à l'endroit choisi.
pub async fn save(target: &gio::File, content: Bytes) -> bool {
    target
        .replace_contents_future(
            content,
            None,
            false,
            gio::FileCreateFlags::REPLACE_DESTINATION,
        )
        .await
        .inspect_err(|(_, error)| glib::g_warning!("overkill", "pièce jointe : {error}"))
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::attachments::tests::PIXEL;

    fn file(id: &str, name: &str) -> Attachment {
        Attachment {
            id: id.to_owned(),
            ticket: "ticket".to_owned(),
            name: name.to_owned(),
            mime: "text/plain".to_owned(),
            size: 5,
            created: chrono::Utc::now(),
        }
    }

    #[test]
    fn a_stored_file_keeps_its_name_inside_its_own_folder() {
        let folder = std::env::temp_dir().join(format!("overkill-pj-{}", std::process::id()));
        let first = store(&folder, &file("a1", "notes.txt"), b"notes").unwrap();
        assert_eq!(first, folder.join("a1").join("notes.txt"));
        assert_eq!(std::fs::read(&first).unwrap(), b"notes");
        // Un nom qui cherche à sortir du dossier n'en sort pas.
        let sly = store(&folder, &file("a2", "../../ailleurs.txt"), b"x").unwrap();
        assert_eq!(sly, folder.join("a2").join("ailleurs.txt"));
        let odd = store(&folder, &file("a3", ".."), b"x").unwrap();
        assert_eq!(odd, folder.join("a3").join("fichier"));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[gtk::test]
    fn an_image_is_decoded_and_anything_else_is_not() {
        crate::testing::init_widgets();
        glib::MainContext::default().block_on(async {
            let small = thumbnail(Bytes::from_static(PIXEL)).await;
            assert!(small.is_some());
            let whole = picture(Bytes::from_static(PIXEL)).await.unwrap();
            assert_eq!((whole.width(), whole.height()), (1, 1));
            assert!(thumbnail(Bytes::from_static(b"du texte")).await.is_none());
            assert!(picture(Bytes::from_static(b"du texte")).await.is_none());
        });
    }
}
