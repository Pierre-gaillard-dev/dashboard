//! Un fichier joint à un ticket.

use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    pub id: String,
    pub ticket: String,
    pub name: String,
    /// Son type, de la forme `type/sous-type`.
    pub mime: String,
    /// Son poids, en octets.
    pub size: u64,
    pub created: DateTime<Utc>,
}

impl Attachment {
    /// Le fichier s'affiche comme une image : en vignette, puis en grand.
    pub fn is_image(&self) -> bool {
        is_image(&self.mime)
    }

    /// L'icône de sa vignette, quand ce n'est pas une image.
    pub fn icon(&self) -> &'static str {
        icon(&self.mime)
    }

    pub fn weight(&self) -> String {
        weight(self.size)
    }
}

pub fn is_image(mime: &str) -> bool {
    mime.starts_with("image/")
}

/// L'icône d'un type de fichier.
pub fn icon(mime: &str) -> &'static str {
    match mime {
        "application/pdf" => "ph-file-pdf-symbolic",
        _ if mime.starts_with("image/") => "ph-image-symbolic",
        _ if mime.starts_with("text/") => "ph-file-text-symbolic",
        _ => "ph-file-symbolic",
    }
}

/// Un poids lisible : « 512 o », « 248 Ko », « 1,2 Mo ». Un kilo-octet vaut
/// 1024 octets, comme dans la limite de l'API.
pub fn weight(bytes: u64) -> String {
    const KILO: u64 = 1024;
    const MEGA: u64 = KILO * KILO;
    if bytes < KILO {
        return format!("{bytes} o");
    }
    if bytes < MEGA {
        // Arrondi au plus proche, sans jamais afficher « 1024 Ko ».
        let kilos = ((bytes + KILO / 2) / KILO).min(KILO - 1);
        return format!("{kilos} Ko");
    }
    let tenths = (bytes * 10 + MEGA / 2) / MEGA;
    match tenths % 10 {
        0 => format!("{} Mo", tenths / 10),
        tenth => format!("{},{tenth} Mo", tenths / 10),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_weight_reads_in_bytes_kilobytes_or_megabytes() {
        assert_eq!(weight(0), "0 o");
        assert_eq!(weight(512), "512 o");
        assert_eq!(weight(1024), "1 Ko");
        assert_eq!(weight(248 * 1024 + 300), "248 Ko");
        assert_eq!(weight(1024 * 1024 - 1), "1023 Ko");
        assert_eq!(weight(1024 * 1024), "1 Mo");
        assert_eq!(weight(1_258_291), "1,2 Mo");
        assert_eq!(weight(20 * 1024 * 1024), "20 Mo");
    }

    #[test]
    fn a_file_shows_its_picture_or_the_icon_of_its_type() {
        assert!(is_image("image/png"));
        assert!(!is_image("application/pdf"));
        assert_eq!(icon("application/pdf"), "ph-file-pdf-symbolic");
        assert_eq!(icon("text/markdown"), "ph-file-text-symbolic");
        assert_eq!(icon("application/zip"), "ph-file-symbolic");
    }
}
