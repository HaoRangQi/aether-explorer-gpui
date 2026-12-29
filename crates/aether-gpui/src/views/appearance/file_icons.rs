//! The established file identities from the original FileTypeIcon component.
use crate::state::tags::TAG_COLORS;
use aether_core::{
    FileEntry, Settings,
    icon_plugins::{BadgePosition, FileIcon, IconPackage, IconRegistry, original_package},
};
use gpui_kit::{prelude::*, *};
use std::{cell::RefCell, collections::HashMap, sync::Arc};

type VectorCache = HashMap<(&'static str, Option<u32>), Arc<Image>>;

pub(crate) struct FileIconSet {
    pub(crate) package: Arc<IconPackage>,
    vectors: RefCell<VectorCache>,
}

impl Default for FileIconSet {
    fn default() -> Self {
        Self::new(original_package().clone())
    }
}

impl FileIconSet {
    pub(crate) fn new(package: IconPackage) -> Self {
        Self {
            package: Arc::new(package),
            vectors: RefCell::new(HashMap::new()),
        }
    }

    pub(crate) fn refresh(&mut self, settings: &Settings) {
        let registry = IconRegistry::from_settings(settings);
        let package = registry.active_package();
        if self.package.as_ref() != package {
            *self = Self::new(package.clone());
        }
    }

    fn vector(&self, role: &'static str, folder_color: Option<u32>) -> Arc<Image> {
        let folder_color = folder_color.filter(|_| role == "folder");
        let mut vectors = self.vectors.borrow_mut();
        if vectors.len() >= 64 {
            vectors.clear();
        }
        vectors
            .entry((role, folder_color))
            .or_insert_with(|| {
                Arc::new(Image::from_bytes(
                    ImageFormat::Svg,
                    self.package.svg_for(role, folder_color).into_bytes(),
                ))
            })
            .clone()
    }
}

pub(super) fn primary_folder_color(tags: &[String]) -> Option<u32> {
    // 固定七色顺序决定主色，标签插入顺序与自定义标签不改变目录颜色。
    TAG_COLORS
        .iter()
        .find(|tag| tags.iter().any(|id| id == tag.id))
        .map(|tag| tag.rgb)
}

#[cfg(test)]
fn folder_vector(color: u32) -> Vec<u8> {
    original_package()
        .svg_for("folder", Some(color))
        .into_bytes()
}

pub(super) fn file_icon(
    set: &FileIconSet,
    entry: &FileEntry,
    size: f32,
    folder_color: Option<u32>,
) -> AnyElement {
    let extension = entry
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let (name, _, badge) = icon_spec(&extension, entry.is_dir);
    let vector = set.vector(name, folder_color);
    let icon = &set.package.contributes.file_icons.icons[name];
    let label = badge_label(icon, &extension, badge);
    let element = icon_element(vector, size, label, icon.badge_position);
    #[cfg(feature = "visual-test")]
    return crate::ui_test::probe(format!("file-icon-{}", entry.key.0.stable_key()), element);
    #[cfg(not(feature = "visual-test"))]
    element
}

fn badge_label(icon: &FileIcon, extension: &str, fallback: Option<&str>) -> Option<String> {
    icon.extension_badge.then(|| {
        if extension.is_empty() {
            fallback.unwrap_or("FILE").to_owned()
        } else {
            extension.to_uppercase().chars().take(5).collect()
        }
    })
}

fn badge_metrics(size: f32, label: &str, position: BadgePosition) -> (f32, f32, f32) {
    match position {
        BadgePosition::Bottom => (
            size * 0.61,
            size * 0.25,
            size * if label.len() >= 5 { 0.15 } else { 0.18 },
        ),
        BadgePosition::Center => {
            let font = match label.chars().count() {
                0..=3 => 0.28,
                4 => 0.24,
                _ => 0.19,
            };
            (size * 0.28, size * 0.44, size * font)
        }
    }
}

fn icon_element(
    vector: Arc<Image>,
    size: f32,
    label: Option<String>,
    position: BadgePosition,
) -> AnyElement {
    div()
        .relative()
        .size(px(size))
        .flex_shrink_0()
        .child(img(vector).size_full().object_fit(ObjectFit::Contain))
        .when_some(label, |d, label| {
            let (top, height, font_size) = badge_metrics(size, &label, position);
            d.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(top))
                    .h(px(height))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(font_size))
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .text_color(rgb(0xffffff))
                    .child(label),
            )
        })
        .into_any_element()
}

pub(crate) fn preview(package: &IconPackage, role: &'static str, size: f32) -> AnyElement {
    thread_local! { static PREVIEWS: RefCell<HashMap<String, FileIconSet>> = RefCell::new(HashMap::new()); }
    let vector = PREVIEWS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.len() > 32 {
            cache.clear();
        }
        let set = cache
            .entry(package.id.clone())
            .or_insert_with(|| FileIconSet::new(package.clone()));
        if set.package.as_ref() != package {
            *set = FileIconSet::new(package.clone());
        }
        set.vector(role, None)
    });
    let badge = package.contributes.file_icons.icons[role]
        .extension_badge
        .then(|| {
            match role {
                "document" => "DOC",
                "presentation" => "PPT",
                "spreadsheet" => "XLSX",
                "image" => "PNG",
                "code" => "RS",
                "archive" => "ZIP",
                _ => "FILE",
            }
            .to_owned()
        });
    icon_element(
        vector,
        size,
        badge,
        package.contributes.file_icons.icons[role].badge_position,
    )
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
    use super::{
        Arc, BadgePosition, FileIconSet, IconRegistry, Settings, badge_label, badge_metrics,
        folder_vector, icon_spec, original_package, primary_folder_color,
    };

    #[test]
    fn badge_geometry_keeps_legacy_positions_and_centers_full_tile_labels() {
        for size in [16., 24., 40., 80.] {
            assert_eq!(
                badge_metrics(size, "DOCX", BadgePosition::Bottom),
                (size * 0.61, size * 0.25, size * 0.18)
            );
            let (top, height, font) = badge_metrics(size, "PDF", BadgePosition::Center);
            assert!((top + height / 2. - size / 2.).abs() < 0.001);
            assert_eq!(font, size * 0.28);
            assert_eq!(
                badge_metrics(size, "DOCX", BadgePosition::Center).2,
                size * 0.24
            );
            assert_eq!(
                badge_metrics(size, "PAGES", BadgePosition::Center).2,
                size * 0.19
            );
        }
    }

    #[test]
    fn badges_use_real_extensions_and_keep_folders_and_fallbacks_distinct() {
        let package = aether_core::icon_plugins::IconPackage::parse(include_bytes!(
            "../../../../../plugins/icons/lan-color.json"
        ))
        .unwrap();
        for extension in ["dmg", "pdf", "md", "xlsx", "zip", "docx", "json", "mov"] {
            let (role, _, fallback) = icon_spec(extension, false);
            let icon = &package.contributes.file_icons.icons[role];
            assert_eq!(
                badge_label(icon, extension, fallback),
                Some(extension.to_uppercase())
            );
            assert_eq!(icon.badge_position, BadgePosition::Center);
        }
        let generic = &package.contributes.file_icons.icons["generic"];
        assert_eq!(badge_label(generic, "", None).as_deref(), Some("FILE"));
        assert_eq!(
            badge_label(generic, "longextension", None).as_deref(),
            Some("LONGE")
        );
        assert_eq!(
            badge_label(&package.contributes.file_icons.icons["folder"], "pdf", None),
            None
        );
    }

    #[test]
    fn selection_refreshes_cached_images_even_for_same_version_and_restores_original() {
        let mut set = FileIconSet::default();
        let original = set.vector("folder", None);
        assert!(Arc::ptr_eq(&original, &set.vector("folder", None)));
        let mut settings = Settings::default();
        let mut registry = IconRegistry::default();
        let mut package = aether_core::icon_plugins::bundled_packages()[0].clone();
        registry.install(package.clone(), true).unwrap();
        registry.select(Some(&package.id)).unwrap();
        settings
            .set("iconPlugins", serde_json::json!(registry))
            .unwrap();
        set.refresh(&settings);
        let soft = set.vector("folder", None);
        assert!(!Arc::ptr_eq(&original, &soft));
        set.refresh(&settings);
        assert!(Arc::ptr_eq(&soft, &set.vector("folder", None)));
        package
            .contributes
            .file_icons
            .icons
            .get_mut("folder")
            .unwrap()
            .svg
            .push('\n');
        registry.install(package, true).unwrap();
        settings
            .set("iconPlugins", serde_json::json!(registry))
            .unwrap();
        set.refresh(&settings);
        assert!(!Arc::ptr_eq(&soft, &set.vector("folder", None)));
        registry.select(None).unwrap();
        settings
            .set("iconPlugins", serde_json::json!(registry))
            .unwrap();
        set.refresh(&settings);
        assert_eq!(set.package.as_ref(), original_package());
    }

    #[test]
    fn original_package_keeps_exact_vectors_and_badges_for_every_role() {
        for extension in [
            "", "doc", "ppt", "xls", "apk", "dmg", "iso", "epub", "psd", "pdf", "zip", "json",
            "png", "mp4", "mp3", "app", "rs", "txt",
        ] {
            let (role, bytes, badge) = icon_spec(extension, false);
            let original = &original_package().contributes.file_icons.icons[role];
            assert_eq!(original.svg.as_bytes(), bytes);
            assert_eq!(original.extension_badge, badge.is_some());
        }
        assert_eq!(
            original_package().svg_for("folder", None).as_bytes(),
            include_bytes!("assets/folder.svg")
        );
    }

    #[test]
    fn folder_color_tracks_builtin_tags_and_has_a_stable_priority() {
        let tags = |values: &[&str]| {
            values
                .iter()
                .map(|value| (*value).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(primary_folder_color(&[]), None);
        assert_eq!(primary_folder_color(&tags(&["Project"])), None);
        assert_eq!(primary_folder_color(&tags(&["tag-blue"])), Some(0x007aff));
        assert_eq!(
            primary_folder_color(&tags(&["tag-blue", "tag-red"])),
            Some(0xff5f56)
        );
        assert_eq!(
            primary_folder_color(&tags(&["tag-red", "tag-blue"])),
            Some(0xff5f56)
        );
        let red = String::from_utf8(folder_vector(0xff5f56)).unwrap();
        assert!(red.contains("#ff5f56"));
        assert!(!red.contains("#5c90ff"));
        assert_ne!(folder_vector(0xff5f56), folder_vector(0x007aff));
    }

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
