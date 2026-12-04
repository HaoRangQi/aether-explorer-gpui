use super::glass::backdrop::WallpaperSource;
use crate::{app::Explorer, theme, views::icon};
use aether_core::{EntryKey, FileEntry, Location, Timestamp};
use aether_platform_macos::appearance::{
    WindowAppearance as NativeAppearance, WindowEffects, WindowMaterial,
};
use aether_platform_macos::thumbnails::Thumbnail;
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

mod file_icons;

fn native_glass_requested(settings: &aether_core::Settings) -> bool {
    settings.bool("enableLiquidGlass") && settings.liquid_glass_source() == "native"
}

#[cfg(test)]
mod glass_tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn wallpaper_request_never_enables_the_native_backend() {
        let mut settings = aether_core::Settings::default();
        settings.set("enableLiquidGlass", true.into()).unwrap();
        assert!(native_glass_requested(&settings));
        settings
            .set("liquidGlassSource", "wallpaper".into())
            .unwrap();
        assert!(!native_glass_requested(&settings));
    }
}

fn media_extension(extension: &str) -> bool {
    matches!(
        extension,
        "jpg"
            | "jpeg"
            | "png"
            | "gif"
            | "webp"
            | "heic"
            | "avif"
            | "tif"
            | "tiff"
            | "bmp"
            | "svg"
            | "mp4"
            | "mov"
            | "m4v"
            | "webm"
    )
}

pub(in crate::views) fn media_thumbnail_supported(entry: &FileEntry) -> bool {
    !entry.is_dir
        && entry
            .path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| media_extension(&extension.to_ascii_lowercase()))
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ThumbnailKey {
    entry: EntryKey,
    revision: Option<(u64, u64, u64, Timestamp, Timestamp)>,
    size: u32,
}
impl ThumbnailKey {
    fn new(entry: &FileEntry, size: f32) -> Self {
        Self {
            entry: entry.key.clone(),
            revision: entry
                .identity
                .as_ref()
                .map(|i| (i.device, i.inode, i.size_bytes, i.modified, i.changed)),
            size: if size > 128. { 512 } else { 256 },
        }
    }
}
#[derive(Default)]
pub struct VisualAssets {
    pub(crate) glass: super::glass::GlassState,
    pub(crate) glass_ui: super::glass::integration::GlassUi,
    pub(crate) glass_policy: super::glass::GlassSystemPolicy,
    application_icons: HashMap<PathBuf, Option<Arc<Image>>>,
    thumbnails: HashMap<ThumbnailKey, Option<Thumbnail>>,
    pending: HashSet<ThumbnailKey>,
    order: VecDeque<ThumbnailKey>,
    generation: u64,
    pub wallpaper: Option<PathBuf>,
    wallpaper_generation: u64,
    wallpaper_source: Option<WallpaperSource>,
    effects: Option<WindowEffects>,
    pub native_revision: Option<(String, bool, bool)>,
    pub native_applied: bool,
    pub native_reason: Option<String>,
    pub reduced_motion: bool,
    pub preview_scroll: ScrollHandle,
    pub dialog_scroll: ScrollHandle,
    pub preview_scroll_generation: u64,
    pub column_width_preview: Option<f32>,
    pub(crate) column_resize: Option<super::files::ColumnResize>,
    pub(crate) list_column_resize: Option<crate::state::list_columns::ColumnResize>,
    pub preview_application: Option<(EntryKey, u64, String)>,
}
impl VisualAssets {
    pub(crate) fn wallpaper_source(&self) -> Option<&WallpaperSource> {
        self.wallpaper_source.as_ref()
    }
    pub(crate) fn wallpaper_revision(&self) -> u64 {
        self.wallpaper_generation
    }
}
impl Explorer {
    pub fn clear_visual_cache(&mut self, cx: &mut Context<Self>) {
        self.assets.generation += 1;
        self.assets.thumbnails.clear();
        self.assets.application_icons.clear();
        self.assets.pending.clear();
        self.assets.order.clear();
        self.assets.preview_application = None;
        cx.notify();
    }
    pub(in crate::views) fn cache_application_icons(
        &mut self,
        applications: &[aether_platform_macos::workspace::OpenWithApplication],
    ) {
        for application in applications {
            self.assets
                .application_icons
                .entry(application.path.clone())
                .or_insert_with(|| {
                    aether_platform_macos::workspace::application_icon(&application.path)
                        .ok()
                        .map(|png| Arc::new(Image::from_bytes(ImageFormat::Png, png)))
                });
        }
    }

    pub(in crate::views) fn application_icon(&self, path: &Path, size: f32) -> Option<AnyElement> {
        self.assets
            .application_icons
            .get(path)?
            .as_ref()
            .map(|image| {
                img(image.clone())
                    .size(px(size))
                    .flex_shrink_0()
                    .object_fit(ObjectFit::Contain)
                    .into_any_element()
            })
    }
    pub fn thumbnail_element(
        &mut self,
        entry: &FileEntry,
        size: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.thumbnail_element_sized(entry, size, size, ObjectFit::Contain, cx)
    }

    pub(in crate::views) fn thumbnail_element_sized(
        &mut self,
        entry: &FileEntry,
        width: f32,
        height: f32,
        fit: ObjectFit,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let size = width.max(height);
        let extension = entry
            .path
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let media = media_extension(&extension);
        let folder_color = self.folder_tag_color(entry);
        let file_icon = || {
            div()
                .w(px(width))
                .h(px(height))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(file_icons::file_icon(
                    entry,
                    width.min(height).min(80.),
                    folder_color,
                ))
                .into_any_element()
        };
        if (entry.is_dir && extension != "app") || (!media && extension != "app") {
            return file_icon();
        }
        if let Some(image) = self.cached_thumbnail(entry, size) {
            return img(image.path.clone())
                .w(px(width))
                .h(px(height))
                .flex_shrink_0()
                .object_fit(fit)
                .into_any_element();
        }
        let key = ThumbnailKey::new(entry, size);
        let pixel_size = key.size;
        if matches!(entry.key.0, Location::Local(_))
            && !self.assets.thumbnails.contains_key(&key)
            && self.assets.pending.len() < 24
            && self.assets.pending.insert(key.clone())
        {
            let generation = self.assets.generation;
            let path = entry.path.clone();
            let services = self.services.clone();
            let jobs = services.thumbnail_slots.clone();
            cx.spawn(async move |this, cx| {
                let Ok(permit) = jobs.acquire_owned().await else {
                    return;
                };
                let thumbnails = services.thumbnails.clone();
                let result = services
                    .runtime
                    .spawn_blocking(move || thumbnails.thumbnail(&path, pixel_size))
                    .await;
                drop(permit);
                let _ = this.update(cx, |this, cx| {
                    if this.assets.generation != generation {
                        return;
                    }
                    this.assets.pending.remove(&key);
                    this.assets
                        .thumbnails
                        .insert(key.clone(), result.ok().and_then(Result::ok));
                    this.assets.order.push_back(key);
                    while this.assets.order.len() > 256 {
                        if let Some(old) = this.assets.order.pop_front() {
                            this.assets.thumbnails.remove(&old);
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        file_icon()
    }
    /// 设置预览只复用已有缩略图，不发起源文件读取或生成任务。
    pub(in crate::views) fn cached_thumbnail_element(
        &self,
        entry: &FileEntry,
        size: f32,
    ) -> Option<AnyElement> {
        self.cached_thumbnail(entry, size).map(|image| {
            img(image.path.clone())
                .size(px(size))
                .object_fit(ObjectFit::Contain)
                .into_any_element()
        })
    }

    pub(in crate::views) fn cached_thumbnail_dimensions(
        &self,
        entry: &FileEntry,
        size: f32,
    ) -> Option<(u32, u32)> {
        self.cached_thumbnail(entry, size)
            .map(|image| (image.width, image.height))
    }

    fn cached_thumbnail(&self, entry: &FileEntry, size: f32) -> Option<&Thumbnail> {
        self.assets
            .thumbnails
            .get(&ThumbnailKey::new(entry, size))?
            .as_ref()
    }
    pub fn file_icon_element(&self, entry: &FileEntry, size: f32) -> AnyElement {
        file_icons::file_icon(entry, size, self.folder_tag_color(entry))
    }
    pub(crate) fn folder_tag_color(&self, entry: &FileEntry) -> Option<u32> {
        if !entry.is_dir
            || entry
                .path
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
        {
            return None;
        }
        file_icons::primary_folder_color(self.sidebar.tags_for(&entry.key.0))
    }
    pub fn load_wallpaper(&mut self, cx: &mut Context<Self>) {
        self.assets.wallpaper_generation += 1;
        let generation = self.assets.wallpaper_revision();
        let source = self.settings.string("wallpaperUrl").to_owned();
        self.assets.wallpaper = None;
        self.assets.wallpaper_source = None;
        if source.is_empty() {
            return;
        }
        let blur = self.settings.number("wallpaperBlur") as u32;
        let thumbnails = self.services.thumbnails.clone();
        let store = self.services.store.clone();
        self.job(
            move || {
                let retained = store
                    .settings_wallpaper(&source)
                    .map_err(crate::i18n::UiError::from)?;
                let source = retained
                    .as_ref()
                    .map(|path| path.to_string_lossy().into_owned())
                    .unwrap_or(source);
                let image = thumbnails
                    .wallpaper(&source, blur)
                    .map_err(crate::i18n::UiError::from)?;
                WallpaperSource::from_thumbnail(&image, generation)
                    .map_err(crate::i18n::UiError::from)
            },
            move |this, result, _| {
                if this.assets.wallpaper_revision() != generation {
                    return;
                }
                match result {
                    Ok(source) => {
                        this.assets.wallpaper_source = Some(source);
                        this.assets.wallpaper = this
                            .assets
                            .wallpaper_source()
                            .map(|source| source.path().to_owned());
                    }
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn update_window_effects(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let revision = (
            self.settings.string("mode").to_owned(),
            native_glass_requested(&self.settings),
            false,
        );
        if self.assets.native_revision.as_ref() == Some(&revision) {
            return;
        }
        if let Ok(system) = aether_platform_macos::appearance::system_appearance() {
            self.assets.reduced_motion = system.reduce_motion;
            self.assets.glass_policy.reduce_transparency = system.reduce_transparency;
            self.assets.glass_policy.reduce_motion = system.reduce_motion;
            if cx.reduce_motion() != system.reduce_motion {
                let reduce_motion = system.reduce_motion;
                cx.defer(move |cx| cx.set_reduce_motion(reduce_motion));
            }
        }
        if self.assets.effects.is_none() {
            match HasWindowHandle::window_handle(window).map(|h| h.as_raw()) {
                Ok(RawWindowHandle::AppKit(handle)) => {
                    // The NSView is owned by this live GPUI window; the effects
                    // owner stays on the main thread and is dropped with Explorer.
                    match unsafe { WindowEffects::from_view(handle.ns_view.as_ptr()) } {
                        Ok(effects) => self.assets.effects = Some(effects),
                        Err(error) => {
                            self.assets.native_reason = Some(crate::i18n::display_error(error));
                            return;
                        }
                    }
                }
                _ => return,
            }
        }
        let material = if revision.1 {
            WindowMaterial::LiquidGlass
        } else {
            WindowMaterial::Solid
        };
        let appearance = match revision.0.as_str() {
            "dark" => NativeAppearance::Dark,
            "light" => NativeAppearance::Light,
            _ => NativeAppearance::System,
        };
        match self
            .assets
            .effects
            .as_mut()
            .unwrap()
            .apply(material, appearance)
        {
            Ok(status) => {
                self.assets.native_applied = status.applied;
                self.assets.native_reason = status.reason.as_ref().map(crate::i18n::app_error);
                window.set_background_appearance(if status.applied {
                    WindowBackgroundAppearance::Transparent
                } else {
                    WindowBackgroundAppearance::Opaque
                });
            }
            Err(error) => self.assets.native_reason = Some(crate::i18n::display_error(error)),
        }
        self.assets.native_revision = Some(revision);
    }
    pub fn workspace_background(&self) -> Rgba {
        let alpha = if self.assets.native_applied {
            self.settings.number("transparency") as f32 / 100.
        } else if self.assets.wallpaper.is_some() {
            0.92
        } else {
            1.
        };
        theme::surface().opacity(alpha)
    }
    pub fn workspace_fill(&self) -> Background {
        let base = self.workspace_background();
        if self.settings.bool("enableGradient") {
            linear_gradient(
                135.,
                linear_color_stop(color(ColorRole::SURFACE_CONTAINER_LOW).opacity(base.a), 0.),
                linear_color_stop(base, 1.),
            )
        } else {
            base.into()
        }
    }
    pub fn schedule_search(&mut self, cx: &mut Context<Self>) {
        self.search_generation += 1;
        let generation = self.search_generation;
        if self.tab().browser().query.is_empty() {
            self.reproject(cx);
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(150))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.search_generation == generation {
                    this.reproject(cx);
                }
            });
        })
        .detach();
    }
    pub fn render_appearance_extras(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let wallpaper = self.settings.string("wallpaperUrl");
        let has_wallpaper = !wallpaper.is_empty();
        let wallpaper_name = if has_wallpaper {
            let path = self.settings.local_path("wallpaperUrl").unwrap_or_else(|| {
                PathBuf::from(wallpaper.split(['?', '#']).next().unwrap_or(wallpaper))
            });
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| wallpaper.to_owned())
        } else {
            self.t("尚未设置壁纸", "No wallpaper selected")
        };
        let background = self
            .settings_group("wallpaper", "壁纸与背景", "Wallpaper & background")
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        icon("image")
                            .size(px(24.))
                            .color(color(ColorRole::ON_SURFACE_VARIANT)),
                    )
                    .child(
                        div()
                            .id("settings-wallpaper-current")
                            .role(accesskit::Role::Label)
                            .aria_label(wallpaper_name.clone())
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(15.))
                            .child(wallpaper_name)
                            .map(|value| {
                                crate::ui_test::probe("settings-wallpaper-current", value)
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        MaterialButton::new("choose-wallpaper")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("image"))
                            .child(self.t("选择壁纸", "Choose wallpaper"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.native_dialog(
                                    aether_platform_macos::dialogs::choose_files(
                                        false,
                                        &["png", "jpg", "jpeg", "webp", "heic"],
                                    ),
                                    cx,
                                    move |this, result, cx| match result {
                                        Ok(paths) => {
                                            if let Some(path) = paths.first() {
                                                match aether_core::Settings::local_path_value(path)
                                                {
                                                    Ok(value) => {
                                                        this.set_setting("wallpaperUrl", value, cx);
                                                    }
                                                    Err(error) => {
                                                        this.error =
                                                            Some(crate::i18n::display_error(error));
                                                        cx.notify();
                                                    }
                                                }
                                            }
                                        }
                                        Err(error) => {
                                            this.error = Some(crate::i18n::display_error(error));
                                            cx.notify();
                                        }
                                    },
                                )
                            }))
                            .map(|button| crate::ui_test::probe("choose-wallpaper", button)),
                    )
                    .child(
                        MaterialButton::new("remove-wallpaper")
                            .variant(ButtonVariant::Text)
                            .disabled(!has_wallpaper)
                            .child(self.t("移除壁纸", "Remove wallpaper"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_setting("wallpaperUrl", "".into(), cx);
                            }))
                            .map(|button| crate::ui_test::probe("remove-wallpaper", button)),
                    ),
            )
            .child(self.setting_text_action("wallpaperUrl", "壁纸路径或 HTTPS 地址", window, cx))
            .child(Self::settings_connected_rows().child(self.setting_slider(
                "wallpaperBlur",
                "壁纸模糊",
                window,
                cx,
            )))
            .child(self.setting_switch(
                "enableGradient",
                "色彩氛围",
                "在工作台背景加入柔和的主题色层次",
                cx,
            ));
        crate::ui_test::probe("settings-card-wallpaper", background)
    }
}
