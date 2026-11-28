use crate::{app::Explorer, theme, views::icon};
use aether_core::{EntryKey, FileEntry, Location, Timestamp};
use aether_platform_macos::appearance::{
    WindowAppearance as NativeAppearance, WindowEffects, WindowMaterial,
};
use gpui_kit::{prelude::*, *};
use gpui_kit_material::prelude::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::PathBuf,
    time::Duration,
};

mod file_icons;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ThumbnailKey {
    entry: EntryKey,
    revision: Option<(u64, u64, u64, Timestamp, Timestamp)>,
    size: u32,
}
#[derive(Default)]
pub struct VisualAssets {
    thumbnails: HashMap<ThumbnailKey, Option<PathBuf>>,
    pending: HashSet<ThumbnailKey>,
    order: VecDeque<ThumbnailKey>,
    generation: u64,
    pub wallpaper: Option<PathBuf>,
    wallpaper_generation: u64,
    effects: Option<WindowEffects>,
    pub native_revision: Option<(String, bool, bool)>,
    pub native_applied: bool,
    pub native_reason: Option<String>,
    pub reduced_motion: bool,
    pub grid_columns: usize,
    pub preview_scroll: ScrollHandle,
    pub preview_scroll_generation: u64,
    pub columns_scroll: ScrollHandle,
    pub table_scroll: ScrollHandle,
    pub preview_application: Option<(EntryKey, u64, String)>,
}
impl Explorer {
    pub fn clear_visual_cache(&mut self, cx: &mut Context<Self>) {
        self.assets.generation += 1;
        self.assets.thumbnails.clear();
        self.assets.pending.clear();
        self.assets.order.clear();
        self.assets.preview_application = None;
        cx.notify();
    }
    pub fn thumbnail_element(
        &mut self,
        entry: &FileEntry,
        size: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let extension = entry
            .path
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let media = matches!(
            extension.as_str(),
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
        );
        let file_icon = || file_icons::file_icon(entry, size.min(80.));
        if (entry.is_dir && extension != "app") || (!media && extension != "app") {
            return file_icon();
        }
        let pixel_size = if size > 128. { 512 } else { 256 };
        let key = ThumbnailKey {
            entry: entry.key.clone(),
            revision: entry
                .identity
                .as_ref()
                .map(|i| (i.device, i.inode, i.size_bytes, i.modified, i.changed)),
            size: pixel_size,
        };
        if let Some(Some(path)) = self.assets.thumbnails.get(&key) {
            return img(path.clone())
                .size(px(size))
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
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
                    this.assets.thumbnails.insert(
                        key.clone(),
                        result.ok().and_then(Result::ok).map(|image| image.path),
                    );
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
    pub fn file_icon_element(&self, entry: &FileEntry, size: f32) -> AnyElement {
        file_icons::file_icon(entry, size)
    }
    pub fn load_wallpaper(&mut self, cx: &mut Context<Self>) {
        self.assets.wallpaper_generation += 1;
        let generation = self.assets.wallpaper_generation;
        let source = self.settings.string("wallpaperUrl").to_owned();
        self.assets.wallpaper = None;
        if source.is_empty() {
            return;
        }
        let blur = self.settings.number("wallpaperBlur") as u32;
        let thumbnails = self.services.thumbnails.clone();
        self.job(
            move || {
                thumbnails
                    .wallpaper(&source, blur)
                    .map_err(|e| e.to_string())
            },
            move |this, result, _| {
                if this.assets.wallpaper_generation != generation {
                    return;
                }
                match result {
                    Ok(image) => this.assets.wallpaper = Some(image.path),
                    Err(error) => this.error = Some(error),
                }
            },
            cx,
        );
    }
    pub fn update_window_effects(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let revision = (
            self.settings.string("mode").to_owned(),
            self.settings.bool("enableLiquidGlass"),
            false,
        );
        if self.assets.native_revision.as_ref() == Some(&revision) {
            return;
        }
        if let Ok(system) = aether_platform_macos::appearance::system_appearance() {
            self.assets.reduced_motion = system.reduce_motion;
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
                            self.assets.native_reason = Some(error.to_string());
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
                self.assets.native_reason = status.reason;
                window.set_background_appearance(if status.applied {
                    WindowBackgroundAppearance::Transparent
                } else {
                    WindowBackgroundAppearance::Opaque
                });
            }
            Err(error) => self.assets.native_reason = Some(error.to_string()),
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
                linear_color_stop(color(ColorRole::SURFACE_CONTAINER).opacity(base.a), 0.),
                linear_color_stop(base, 1.),
            )
        } else {
            base.into()
        }
    }
    pub fn schedule_search(&mut self, cx: &mut Context<Self>) {
        self.search_generation += 1;
        let generation = self.search_generation;
        if self.tab().query.is_empty() {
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
        let background = self
            .settings_group("wallpaper", "壁纸与背景", "Wallpaper & background")
            .child(self.setting_input("wallpaperUrl", "壁纸路径或 HTTPS 地址", window, cx))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        MaterialButton::new("choose-wallpaper")
                            .variant(ButtonVariant::Tonal)
                            .icon(icon("image"))
                            .child(self.t("选择壁纸", "Choose wallpaper"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                match aether_platform_macos::dialogs::choose_files(
                                    false,
                                    &["png", "jpg", "jpeg", "webp", "heic"],
                                ) {
                                    Ok(paths) => {
                                        if let Some(path) = paths.first() {
                                            match aether_core::Settings::local_path_value(path) {
                                                Ok(value) => {
                                                    this.set_setting("wallpaperUrl", value, cx);
                                                    this.setting_inputs.remove("wallpaperUrl");
                                                    this.setting_subscriptions
                                                        .remove("wallpaperUrl");
                                                }
                                                Err(error) => {
                                                    this.error = Some(error.to_string());
                                                    cx.notify();
                                                }
                                            }
                                        }
                                    }
                                    Err(error) => {
                                        this.error = Some(error.to_string());
                                        cx.notify();
                                    }
                                }
                            })),
                    )
                    .child(
                        MaterialButton::new("remove-wallpaper")
                            .variant(ButtonVariant::Text)
                            .child(self.t("移除壁纸", "Remove wallpaper"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_setting("wallpaperUrl", "".into(), cx);
                                this.setting_inputs.remove("wallpaperUrl");
                                this.setting_subscriptions.remove("wallpaperUrl");
                            })),
                    ),
            )
            .child(self.setting_input("wallpaperBlur", "壁纸模糊 0–100", window, cx))
            .child(self.setting_switch(
                "enableGradient",
                "色彩氛围",
                "在工作台背景加入柔和的主题色层次",
                cx,
            ));
        let media = self
            .settings_group("touch_app", "媒体与交互", "Media & interaction")
            .child(self.setting_switch(
                "mediaGridLinked",
                "媒体网格使用常规尺寸",
                "关闭后为图片和视频使用独立的网格尺寸",
                cx,
            ))
            .when(!self.settings.bool("mediaGridLinked"), |d| {
                d.child(self.setting_input("mediaGridWidth", "媒体网格宽度 100–800", window, cx))
                    .child(self.setting_input(
                        "mediaGridHeight",
                        "媒体网格高度 100–800",
                        window,
                        cx,
                    ))
            })
            .child(self.setting_switch(
                "useSystemContextMenu",
                "使用系统右键菜单",
                "右键时显示 macOS 原生菜单",
                cx,
            ))
            .child(
                div().flex().gap_2().children(
                    [
                        ("copy", "复制", "Copy"),
                        ("move", "移动", "Move"),
                        ("ask", "每次询问", "Ask each time"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (value, zh, en))| {
                        MaterialButton::new(("cross-window-drop", i))
                            .variant(if self.settings.string("crossWindowDropDefault") == value {
                                ButtonVariant::Tonal
                            } else {
                                ButtonVariant::Outlined
                            })
                            .child(self.t(zh, en))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_setting("crossWindowDropDefault", value.into(), cx)
                            }))
                    }),
                ),
            );
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(background)
            .child(media)
            .into_any_element()
    }
}
