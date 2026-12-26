use aether_core::{CancelToken, Store, ai::SettingsPlan};
use aether_platform::thumbnails::ThumbnailService;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(super) struct PreparedSettings {
    pub plan: SettingsPlan,
    pub assets: Vec<(String, PathBuf)>,
    pub preview: Option<PathBuf>,
    pub sample: Option<super::software::Appearance>,
    owned: Vec<PathBuf>,
}
impl Drop for PreparedSettings {
    fn drop(&mut self) {
        for path in &self.owned {
            let _ = fs::remove_file(path);
        }
    }
}
impl PreparedSettings {
    pub fn retain(&mut self) {
        self.owned.clear();
    }
}

pub(super) fn prepare(
    plan: SettingsPlan,
    store: &Store,
    thumbnails: &ThumbnailService,
    data: &Path,
    cancel: &CancelToken,
) -> Result<PreparedSettings, crate::i18n::UiError> {
    let mut prepared = PreparedSettings {
        plan,
        assets: Vec::new(),
        preview: None,
        sample: None,
        owned: Vec::new(),
    };
    let change = prepared
        .plan
        .changes()
        .iter()
        .find(|diff| diff.key == "wallpaperUrl")
        .cloned();
    if let Some(change) = change {
        for (value, preview) in [(&change.before, false), (&change.after, true)] {
            let Some(source) = value.as_str().filter(|source| !source.is_empty()) else {
                continue;
            };
            cancel.check().map_err(crate::i18n::UiError::from)?;
            let saved = store
                .settings_wallpaper(source)
                .map_err(crate::i18n::UiError::from)?;
            let path = if let Some(path) = saved {
                if !path.is_file() {
                    return Err("已保存的壁纸文件丢失，请先恢复配置目录中的壁纸。".into());
                }
                path
            } else {
                let image = thumbnails
                    .wallpaper(source, 0)
                    .map_err(crate::i18n::UiError::from)?;
                cancel.check().map_err(crate::i18n::UiError::from)?;
                let directory = data.join("settings-wallpapers");
                fs::create_dir_all(&directory).map_err(crate::i18n::UiError::from)?;
                let path = directory.join(format!("{}.png", uuid::Uuid::new_v4()));
                let mut options = fs::OpenOptions::new();
                options.create_new(true).write(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                let mut output = options.open(&path).map_err(crate::i18n::UiError::from)?;
                prepared.owned.push(path.clone());
                let mut input = fs::File::open(image.path).map_err(crate::i18n::UiError::from)?;
                std::io::copy(&mut input, &mut output).map_err(crate::i18n::UiError::from)?;
                output
                    .flush()
                    .and_then(|_| output.sync_all())
                    .map_err(crate::i18n::UiError::from)?;
                #[cfg(unix)]
                fs::File::open(&directory)
                    .and_then(|directory| directory.sync_all())
                    .map_err(crate::i18n::UiError::from)?;
                prepared.assets.push((source.to_owned(), path.clone()));
                path
            };
            if preview {
                prepared.preview = Some(path);
            }
        }
    }
    cancel.check().map_err(crate::i18n::UiError::from)?;
    Ok(prepared)
}
