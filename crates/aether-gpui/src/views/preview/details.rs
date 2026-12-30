use super::*;
use aether_core::{EntryKey, ObjectIdentity};
use aether_platform::metadata::{MediaMetadata, media_metadata};

pub(crate) struct PreviewDetails {
    key: EntryKey,
    identity: Option<ObjectIdentity>,
    generation: u64,
    fields: DetailFields,
    // 切换选区即丢弃此任务，取消尚未到期的延时和已失效的结果回调。
    _request: Task<()>,
}

#[derive(Default)]
struct DetailFields {
    media: MediaMetadata,
    permissions: Option<String>,
}

impl PreviewDetails {
    #[cfg(all(target_os = "macos", any(test, feature = "visual-test")))]
    pub(crate) const TEST_CLIP: &'static [u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../aether-platform-macos/tests/fixtures/tiny-rotated.mp4"
    ));

    fn matches(&self, entry: &FileEntry, generation: u64) -> bool {
        self.generation == generation && self.key == entry.key && self.identity == entry.identity
    }
}

impl DetailFields {
    fn read(entry: &FileEntry) -> Self {
        let mut details = Self::default();
        let Ok(meta) = std::fs::symlink_metadata(&entry.path) else {
            return details;
        };
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if entry
                .identity
                .as_ref()
                .is_some_and(|expected| expected != &ObjectIdentity::from_metadata(&meta))
            {
                return details;
            }
            let mode = meta.permissions().mode();
            details.permissions = Some(format!("{:04o}", mode & 0o7777));
        }
        // 不解引用链接，不用缩略图尺寸冒充原始像素。
        let ext = entry
            .path
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if meta.is_file()
            && !entry.is_symlink
            && entry.capabilities.preview
            && matches!(
                ext.as_str(),
                "png"
                    | "jpg"
                    | "jpeg"
                    | "gif"
                    | "webp"
                    | "heic"
                    | "avif"
                    | "tif"
                    | "tiff"
                    | "bmp"
                    | "mp4"
                    | "mov"
                    | "m4v"
                    | "mp3"
                    | "m4a"
                    | "wav"
                    | "aiff"
                    | "aac"
                    | "flac"
            )
            && let Ok(media) = media_metadata(&entry.path)
        {
            details.media = media;
        }
        details
    }
}

fn duration_label(seconds: f64) -> Option<String> {
    if !seconds.is_finite() || seconds < 0. {
        return None;
    }
    let n = seconds.round() as u64;
    Some(if n >= 3600 {
        format!("{}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60)
    } else {
        format!("{}:{:02}", n / 60, n % 60)
    })
}

impl Explorer {
    pub(super) fn sync_preview_details(
        &mut self,
        entry: Option<&FileEntry>,
        cx: &mut Context<Self>,
    ) {
        let Some(entry) = entry else {
            self.preview_details = None;
            return;
        };
        if !matches!(entry.key.0, Location::Local(_)) {
            self.preview_details = None;
            return;
        }
        let generation = self.preview_generation;
        if self
            .preview_details
            .as_ref()
            .is_some_and(|details| details.matches(entry, generation))
        {
            return;
        }
        let pending = entry.clone();
        let runtime = self.services.runtime.handle().clone();
        let request = cx.spawn(async move |this, cx| {
            // 连续按键只为停留的条目请求原始元数据。AVFoundation 已开始的读取仍有平台超时。
            cx.background_executor()
                .timer(std::time::Duration::from_millis(75))
                .await;
            if this
                .update(cx, |this, _| {
                    this.show_preview && this.preview_generation == generation
                })
                .ok()
                != Some(true)
            {
                return;
            }
            let Ok(fields) = runtime
                .spawn_blocking(move || DetailFields::read(&pending))
                .await
            else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if this.show_preview
                    && this.preview_generation == generation
                    && let Some(details) = this.preview_details.as_mut()
                {
                    details.fields = fields;
                    cx.notify();
                }
            });
        });
        self.preview_details = Some(PreviewDetails {
            key: entry.key.clone(),
            identity: entry.identity.clone(),
            generation,
            fields: DetailFields::default(),
            _request: request,
        });
    }

    pub(super) fn preview_metadata_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(details) = &self.preview_details else {
            return vec![];
        };
        let media = &details.fields.media;
        let mut rows = Vec::new();
        if let (Some(width), Some(height)) = (media.width, media.height)
            && width > 0
            && height > 0
        {
            rows.push(self.preview_detail(
                "dimensions",
                self.t("尺寸", "Pixels"),
                format!("{width} × {height} px"),
                cx,
            ));
        }
        if let Some(duration) = media.duration_seconds.and_then(duration_label) {
            rows.push(self.preview_detail("duration", self.t("时长", "Duration"), duration, cx));
        }
        if let Some(mode) = &details.fields.permissions {
            rows.push(self.preview_detail(
                "permissions",
                self.t("权限位", "Mode"),
                mode.clone(),
                cx,
            ));
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::duration_label;

    #[test]
    fn media_duration_handles_rounding_hours_and_invalid_values() {
        for (seconds, label) in [(0., "0:00"), (59.9, "1:00"), (3605., "1:00:05")] {
            assert_eq!(duration_label(seconds).as_deref(), Some(label));
        }
        for invalid in [f64::NAN, f64::INFINITY, -1.] {
            assert_eq!(duration_label(invalid), None);
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn local_media_reads_real_duration_and_rotation_without_resolving_a_link_or_replacement() {
        use super::{DetailFields, FileEntry, MediaMetadata, PreviewDetails};
        let profile = tempfile::tempdir().unwrap();
        let path = profile.path().join("clip.mp4");
        std::fs::write(&path, PreviewDetails::TEST_CLIP).unwrap();
        let entry = FileEntry::from_path(&path).unwrap();
        let media = DetailFields::read(&entry).media;
        assert_eq!((media.width, media.height), (Some(18), Some(32)));
        assert!((media.duration_seconds.unwrap() - 1.).abs() < 0.01);
        let link = profile.path().join("link.mp4");
        std::os::unix::fs::symlink(&path, &link).unwrap();
        assert_eq!(
            DetailFields::read(&FileEntry::from_path(&link).unwrap()).media,
            MediaMetadata::default()
        );
        std::fs::rename(&path, profile.path().join("original.mp4")).unwrap();
        std::fs::write(&path, PreviewDetails::TEST_CLIP).unwrap();
        assert_eq!(DetailFields::read(&entry).media, MediaMetadata::default());
    }
}
