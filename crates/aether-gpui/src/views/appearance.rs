use super::glass::{GlassBackend, backdrop::WallpaperSource};
use crate::{app::Explorer, theme, views::icon};
use aether_core::{EntryKey, FileEntry, Location, Timestamp};
use aether_platform::appearance::WindowEffects;
use aether_platform::thumbnails::{Thumbnail, ThumbnailKind};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

pub(crate) mod file_icons;
mod native;
use native::NativeRevision;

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

fn thumbnail_kind_visible(kind: ThumbnailKind, is_application: bool) -> bool {
    kind != ThumbnailKind::Icon || is_application
}

#[cfg(test)]
mod thumbnail_tests {
    use super::{ThumbnailKind, thumbnail_kind_visible};

    #[test]
    fn refresh_batches_results_and_never_consumes_a_new_generation() {
        let mut assets = super::VisualAssets::default();
        assert!(assets.schedule_refresh());
        assert!(!assets.schedule_refresh());
        assets.generation += 1;
        assert!(assets.schedule_refresh());
        assert!(!assets.take_refresh(0));
        assert!(assets.take_refresh(1));
        assert!(!assets.take_refresh(1));
        assert!(assets.schedule_refresh());
        assert!(assets.take_refresh(1));
    }

    #[test]
    fn only_real_media_previews_override_file_icons_while_apps_keep_native_icons() {
        assert!(!thumbnail_kind_visible(ThumbnailKind::Icon, false));
        assert!(thumbnail_kind_visible(ThumbnailKind::Icon, true));
        assert!(thumbnail_kind_visible(ThumbnailKind::Preview, false));
    }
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
    pub(crate) materials: aether_core::material_plugins::MaterialRegistry,
    pub(crate) glass: super::glass::GlassState,
    pub(crate) glass_ui: super::glass::integration::GlassUi,
    pub(crate) glass_policy: super::glass::GlassSystemPolicy,
    application_icons: HashMap<PathBuf, Option<Arc<Image>>>,
    thumbnails: HashMap<ThumbnailKey, Option<Thumbnail>>,
    pending: HashSet<ThumbnailKey>,
    order: VecDeque<ThumbnailKey>,
    generation: u64,
    thumbnail_refresh: Option<u64>,
    pub wallpaper: Option<PathBuf>,
    wallpaper_generation: u64,
    wallpaper_source: Option<WallpaperSource>,
    wallpaper_failed: bool,
    effects: Option<WindowEffects>,
    pub(crate) native_revision: Option<NativeRevision>,
    pub(crate) native_supported: bool,
    pub native_applied: bool,
    pub native_reason: Option<String>,
    pub reduced_motion: bool,
    pub preview_scroll: ScrollHandle,
    pub dialog_scroll: ScrollHandle,
    pub remote_history_scroll: ScrollHandle,
    pub preview_scroll_generation: u64,
    pub column_width_preview: Option<f32>,
    pub(crate) column_resize: Option<super::files::ColumnResize>,
    pub(super) pane_resize: Option<super::dual_pane::PaneResize>,
    pub(crate) list_column_resize: Option<crate::state::list_columns::ColumnResize>,
    pub preview_application: Option<(EntryKey, u64, String)>,
}
impl VisualAssets {
    fn schedule_refresh(&mut self) -> bool {
        self.thumbnail_refresh.replace(self.generation) != Some(self.generation)
    }

    fn take_refresh(&mut self, generation: u64) -> bool {
        if self.thumbnail_refresh != Some(generation) {
            return false;
        }
        self.thumbnail_refresh = None;
        self.generation == generation
    }

    #[cfg(all(feature = "visual-test", target_os = "macos"))]
    pub(crate) fn has_pending_thumbnails(&self) -> bool {
        !self.pending.is_empty()
    }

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
        self.terminals.active = None;
        self.assets.pending.clear();
        self.assets.order.clear();
        self.assets.preview_application = None;
        cx.notify();
    }
    pub(in crate::views) fn cache_application_icons(
        &mut self,
        applications: &[aether_platform::workspace::OpenWithApplication],
    ) {
        for application in applications {
            self.assets
                .application_icons
                .entry(application.path.clone())
                .or_insert_with(|| {
                    aether_platform::workspace::application_icon(&application.path)
                        .ok()
                        .map(|png| Arc::new(Image::from_bytes(ImageFormat::Png, png)))
                });
        }
    }

    pub(in crate::views) fn application_icon(&self, path: &Path, size: f32) -> Option<Img> {
        self.assets
            .application_icons
            .get(path)?
            .as_ref()
            .map(|image| {
                img(image.clone())
                    .size(px(size))
                    .flex_shrink_0()
                    .object_fit(ObjectFit::Contain)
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
        let icon_set = &self.file_icons;
        let file_icon = || {
            div()
                .w(px(width))
                .h(px(height))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .child(crate::ui_test::probe(
                    format!(
                        "file-icon-content-{}-{width:.0}x{height:.0}",
                        entry.key.0.stable_key()
                    ),
                    file_icons::file_icon(icon_set, entry, width.min(height), folder_color),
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
                    if this.assets.schedule_refresh() {
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(Duration::from_millis(16))
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                if this.assets.take_refresh(generation) {
                                    cx.notify();
                                }
                            });
                        })
                        .detach();
                    }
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
            .filter(|image| {
                thumbnail_kind_visible(
                    image.kind,
                    entry
                        .path
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("app")),
                )
            })
    }
    pub fn file_icon_element(&self, entry: &FileEntry, size: f32) -> AnyElement {
        file_icons::file_icon(&self.file_icons, entry, size, self.folder_tag_color(entry))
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
        let generation = self.assets.wallpaper_generation;
        let source = self.settings.string("wallpaperUrl").to_owned();
        self.assets.wallpaper = None;
        self.assets.wallpaper_source = None;
        self.assets.wallpaper_failed = false;
        if !self.settings.bool("wallpaperEnabled") || source.is_empty() {
            self.refresh_glass_material();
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
                if this.assets.wallpaper_generation != generation {
                    return;
                }
                match result {
                    Ok(source) => {
                        this.assets.wallpaper = Some(source.path().to_owned());
                        this.assets.wallpaper_source = Some(source);
                    }
                    Err(error) => {
                        this.assets.wallpaper_failed = true;
                        this.error = Some(error);
                    }
                }
            },
            cx,
        );
    }
    pub fn workspace_background(&self) -> Rgba {
        let decision = self.glass_decision();
        if !self.transparent_surfaces_allowed()
            || (decision.effective == GlassBackend::Solid
                && decision.requested != GlassBackend::Solid)
        {
            return theme::surface().alpha(1.0);
        }
        let alpha = if decision.effective == GlassBackend::Native {
            theme::transparency::surface_opacity(&self.settings, self.surface_key("colorAppBg"))
                as f32
                / 100.
        } else {
            1.
        };
        theme::surface().opacity(alpha)
    }
    pub(crate) fn transparent_surfaces_allowed(&self) -> bool {
        !self.assets.glass_policy.reduce_transparency && !self.assets.glass_policy.increase_contrast
    }
    // 换肤后保留的手动颜色不是当前绘制值，不能让旧颜色强制材质不透明。
    pub(super) fn surface_key(&self, key: &'static str) -> Option<&'static str> {
        (!self.appearance.uses_skin_colors(self.dark)).then_some(key)
    }
    pub(super) fn custom_panel_color(&self) -> bool {
        self.surface_key("colorPanelBg")
            .is_some_and(|key| theme::parse_rgba(self.settings.string(key)).is_some())
    }
    pub(crate) fn panel_background(&self) -> Rgba {
        let panel = theme::tokens().panel;
        if !self.transparent_surfaces_allowed() {
            return panel.alpha(1.0);
        }
        if self.assets.wallpaper.is_none() || self.custom_panel_color() {
            return panel;
        }
        // 默认面板与玻璃共用一次底色；显式颜色仍使用自己的 alpha。
        match self.glass_decision().requested {
            GlassBackend::Solid => panel.alpha(0.0),
            GlassBackend::WallpaperLens => panel.alpha(
                theme::transparency::wallpaper_surface_opacity(&self.settings, None) as f32 / 100.,
            ),
            GlassBackend::Native => panel,
        }
    }
    pub(crate) fn panel_overlay(&self, color: Rgba) -> Rgba {
        color.opacity(self.panel_background().a)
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
            .child(self.setting_switch(
                "wallpaperEnabled",
                "启用壁纸",
                "关闭后保留已选图片和模糊设置",
                cx,
            ))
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
                                    aether_platform::dialogs::choose_files(
                                        false,
                                        &[
                                            "png", "jpg", "jpeg", "webp", "gif", "bmp", "tif",
                                            "tiff", "heic", "avif",
                                        ],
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
