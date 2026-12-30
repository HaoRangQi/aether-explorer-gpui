use super::{AppError, AppErrorKind, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConnectionId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TagId(pub String);
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CollectionId {
    Favorites,
    Recent,
    Tag(TagId),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Location {
    Local(#[serde(with = "path_serde")] PathBuf),
    Remote {
        connection: ConnectionId,
        path: String,
    },
    Collection(CollectionId),
    /// 只存在于本进程的插件结果中，不得写入收藏、持久历史或导出文件。
    #[serde(skip)]
    Snapshot(super::SnapshotItem),
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntryKey(pub Location);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PathRecord {
    pub platform: String,
    pub bytes_base64: String,
    pub display: String,
}
impl PathRecord {
    pub fn from_path(path: &Path) -> Self {
        Self {
            platform: crate::os::PATH_PLATFORM.into(),
            bytes_base64: STANDARD.encode(crate::os::path_bytes(path.as_os_str())),
            display: path.to_string_lossy().into_owned(),
        }
    }
    pub fn to_path(&self) -> Result<PathBuf> {
        if self.platform != crate::os::PATH_PLATFORM {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Unsupported path platform",
            ));
        }
        let bytes = STANDARD
            .decode(&self.bytes_base64)
            .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "Invalid path encoding"))?;
        crate::os::path_from_bytes(bytes)
    }
}
impl Location {
    pub fn local_path(&self) -> Result<&Path> {
        match self {
            Self::Local(path) => Ok(path),
            _ => Err(AppError::new(
                AppErrorKind::Unsupported,
                "This operation requires a local item",
            )),
        }
    }
    pub fn stable_key(&self) -> String {
        match self {
            Self::Local(path) => format!(
                "local:{}",
                STANDARD.encode(crate::os::path_bytes(path.as_os_str()))
            ),
            Self::Remote { connection, path } => format!(
                "remote:{}",
                serde_json::to_string(&(connection, path)).expect("strings serialize")
            ),
            Self::Collection(id) => format!("collection:{id:?}"),
            Self::Snapshot(item) => item.stable_key(),
        }
    }
    pub fn display(&self) -> String {
        match self {
            Self::Local(path) => path.display().to_string(),
            Self::Remote { connection, path } => format!("{}:{path}", connection.0),
            Self::Snapshot(item) => {
                let root = item.root();
                if item == &root {
                    root.name().into()
                } else {
                    format!("{} › {}", root.name(), item.relative_path())
                }
            }
            Self::Collection(CollectionId::Favorites) => "Favorites".into(),
            Self::Collection(CollectionId::Recent) => "Recent".into(),
            Self::Collection(CollectionId::Tag(tag)) => tag.0.clone(),
        }
    }
}
pub fn validate_child_name(name: &OsStr) -> Result<()> {
    let bytes = name.as_encoded_bytes();
    if bytes.is_empty()
        || bytes == b"."
        || bytes == b".."
        || bytes.contains(&b'/')
        || bytes.contains(&0)
    {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Name must be one nonempty path component",
        ));
    }
    #[cfg(windows)]
    {
        let text = name.to_string_lossy();
        let stem = text
            .split('.')
            .next()
            .unwrap_or_default()
            .trim_end()
            .to_ascii_uppercase();
        let device = matches!(
            stem.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || ["COM", "LPT"].iter().any(|prefix| {
            stem.strip_prefix(prefix).is_some_and(|n| {
                matches!(
                    n,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });
        if device
            || text.ends_with(['.', ' '])
            || text.chars().any(|c| c < ' ' || "\\:<>\"|?*".contains(c))
        {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Name is reserved or invalid on Windows",
            ));
        }
    }
    Ok(())
}
pub mod path_serde {
    use super::*;
    use serde::{Deserializer, Serializer};
    pub fn serialize<S: Serializer>(
        path: &Path,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        PathRecord::from_path(path).serialize(serializer)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<PathBuf, D::Error> {
        PathRecord::deserialize(deserializer)?
            .to_path()
            .map_err(serde::de::Error::custom)
    }
}
pub mod optional_path_serde {
    use super::*;
    use serde::{Deserializer, Serializer};
    pub fn serialize<S: Serializer>(
        path: &Option<PathBuf>,
        s: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        path.as_ref().map(|p| PathRecord::from_path(p)).serialize(s)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> std::result::Result<Option<PathBuf>, D::Error> {
        Option::<PathRecord>::deserialize(d)?
            .map(|p| p.to_path().map_err(serde::de::Error::custom))
            .transpose()
    }
}
