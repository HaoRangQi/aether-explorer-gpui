//! The established file identities from the original FileTypeIcon component.
use aether_core::FileEntry;
use gpui_kit::{prelude::*, *};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

thread_local! {
    // One decoded image per fixed vector, rather than one allocation per row/frame.
    static VECTORS: RefCell<HashMap<&'static str, Arc<Image>>> = RefCell::new(HashMap::new());
}

pub(super) fn file_icon(entry: &FileEntry, size: f32) -> AnyElement {
    let extension = entry
        .path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let (name, bytes, badge) = icon_spec(&extension, entry.is_dir);
    let vector = VECTORS.with(|cache| {
        cache
            .borrow_mut()
            .entry(name)
            .or_insert_with(|| Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec())))
            .clone()
    });
    div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .child(img(vector).size_full().object_fit(ObjectFit::Contain))
        .when_some(badge, |d, fallback| {
            let label = if extension.is_empty() {
                fallback.to_owned()
            } else {
                extension.to_uppercase().chars().take(5).collect()
            };
            d.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(size * 0.61))
                    .h(px(size * 0.25))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(size * if label.len() >= 5 { 0.15 } else { 0.18 }))
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .text_color(rgb(0xffffff))
                    .child(label),
            )
        })
        .into_any_element()
}

fn icon_spec(extension: &str, is_dir: bool) -> (&'static str, &'static [u8], Option<&'static str>) {
    if is_dir && extension != "app" {
        ("folder", include_bytes!("assets/folder.svg"), None)
    } else {
        match extension {
            "doc" | "docx" | "odt" | "pages" | "rtf" | "wps" => (
                "document",
                include_bytes!("assets/document.svg"),
                Some("DOC"),
            ),
            "ppt" | "pptx" | "key" | "keynote" | "odp" | "dps" => (
                "presentation",
                include_bytes!("assets/presentation.svg"),
                Some("PPT"),
            ),
            "csv" | "tsv" | "xls" | "xlsx" | "numbers" | "ods" | "et" => (
                "spreadsheet",
                include_bytes!("assets/spreadsheet.svg"),
                Some("XLS"),
            ),
            "apk" => ("apk", include_bytes!("assets/apk.svg"), Some("APK")),
            "dmg" | "pkg" => (
                "installer",
                include_bytes!("assets/installer.svg"),
                Some("PKG"),
            ),
            "iso" => (
                "disk-image",
                include_bytes!("assets/disk-image.svg"),
                Some("ISO"),
            ),
            "epub" => ("ebook", include_bytes!("assets/ebook.svg"), Some("EPUB")),
            "psd" | "ai" | "fig" | "sketch" | "xd" => {
                ("design", include_bytes!("assets/design.svg"), Some("PSD"))
            }
            "pdf" => ("pdf", include_bytes!("assets/pdf.svg"), Some("PDF")),
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "tgz" => {
                ("archive", include_bytes!("assets/archive.svg"), Some("ZIP"))
            }
            "json" => ("json", include_bytes!("assets/json.svg"), None),
            "jpg" | "jpeg" | "png" | "gif" | "webp" | "heic" | "avif" | "tif" | "tiff" | "bmp"
            | "svg" => ("image", include_bytes!("assets/image.svg"), None),
            "mp4" | "mov" | "mkv" | "webm" | "m4v" => {
                ("video", include_bytes!("assets/video.svg"), None)
            }
            "mp3" | "wav" | "m4a" | "flac" | "aac" | "ogg" => {
                ("audio", include_bytes!("assets/audio.svg"), None)
            }
            "app" => (
                "application",
                include_bytes!("assets/application.svg"),
                None,
            ),
            "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "java" | "c" | "cpp" | "h"
            | "swift" | "html" | "css" | "sh" => ("code", include_bytes!("assets/code.svg"), None),
            "txt" | "md" | "log" | "yaml" | "yml" | "toml" | "xml" => {
                ("text", include_bytes!("assets/text.svg"), None)
            }
            _ => ("generic", include_bytes!("assets/generic.svg"), None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::icon_spec;

    #[test]
    fn established_file_identities_cover_folders_apps_and_document_types() {
        assert_eq!(icon_spec("", true).0, "folder");
        assert_eq!(icon_spec("pdf", true).0, "folder");
        assert_eq!(icon_spec("app", true).0, "application");
        for (extension, expected) in [
            ("docx", "document"),
            ("pptx", "presentation"),
            ("xlsx", "spreadsheet"),
            ("dmg", "installer"),
            ("pdf", "pdf"),
            ("zip", "archive"),
            ("webp", "image"),
            ("rs", "code"),
            ("unknown", "generic"),
        ] {
            assert_eq!(icon_spec(extension, false).0, expected);
        }
        assert!(icon_spec("pdf", false).2.is_some());
        assert!(icon_spec("png", false).2.is_none());
    }
}
