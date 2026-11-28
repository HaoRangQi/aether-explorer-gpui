use super::{AppError, AppErrorKind, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{
    ffi::{OsStr, OsString},
    os::unix::ffi::{OsStrExt, OsStringExt},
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
            platform: "macos".into(),
            bytes_base64: STANDARD.encode(path.as_os_str().as_bytes()),
            display: path.to_string_lossy().into_owned(),
        }
    }
    pub fn to_path(&self) -> Result<PathBuf> {
        if self.platform != "macos" {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Unsupported path platform",
            ));
        }
        let bytes = STANDARD
            .decode(&self.bytes_base64)
            .map_err(|_| AppError::new(AppErrorKind::InvalidPath, "Invalid path encoding"))?;
        if bytes.contains(&0) {
            return Err(AppError::new(
                AppErrorKind::InvalidPath,
                "Path contains NUL",
            ));
        }
        Ok(OsString::from_vec(bytes).into())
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
            Self::Local(path) => format!("local:{}", STANDARD.encode(path.as_os_str().as_bytes())),
            Self::Remote { connection, path } => format!(
                "remote:{}",
                serde_json::to_string(&(connection, path)).expect("strings serialize")
            ),
            Self::Collection(id) => format!("collection:{id:?}"),
        }
    }
    pub fn display(&self) -> String {
        match self {
            Self::Local(path) => path.display().to_string(),
            Self::Remote { connection, path } => format!("{}:{path}", connection.0),
            Self::Collection(CollectionId::Favorites) => "Favorites".into(),
            Self::Collection(CollectionId::Recent) => "Recent".into(),
            Self::Collection(CollectionId::Tag(tag)) => tag.0.clone(),
        }
    }
}
pub fn validate_child_name(name: &OsStr) -> Result<()> {
    let bytes = name.as_bytes();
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
