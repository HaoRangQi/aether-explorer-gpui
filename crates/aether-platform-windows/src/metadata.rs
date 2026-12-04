use aether_core::{AppError, AppErrorKind, Result};
use std::path::Path;
#[derive(Clone, Debug, Default)]
pub struct MediaMetadata {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub duration_seconds: Option<f64>,
}
pub fn media_metadata(path: &Path) -> Result<MediaMetadata> {
    let (width, height) = image::image_dimensions(path)
        .map_err(|e| AppError::new(AppErrorKind::Unsupported, e.to_string()).at(path))?;
    Ok(MediaMetadata {
        width: Some(width),
        height: Some(height),
        duration_seconds: None,
    })
}
