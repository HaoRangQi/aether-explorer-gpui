//! 包 ID 仅在各自的 Registry 内唯一；来源由宿主的安装记录或官方目录决定。
use super::{PluginSource, invalid};
use crate::{AppError, AppErrorKind, Result};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PluginKind {
    Sidebar,
    Theme,
    Material,
    Menu,
    Language,
    Icon,
    Skin,
    Code,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PluginKey {
    pub kind: PluginKind,
    pub source: PluginSource,
    pub id: String,
}

impl PluginKey {
    pub fn new(kind: PluginKind, source: PluginSource, id: impl Into<String>) -> Self {
        Self {
            kind,
            source,
            id: id.into(),
        }
    }

    pub fn official(kind: PluginKind, id: impl Into<String>) -> Self {
        Self::new(kind, PluginSource::Official, id)
    }

    pub fn declarative(kind: PluginKind, bundled: bool, id: impl Into<String>) -> Self {
        let source = if bundled {
            PluginSource::Official
        } else {
            PluginSource::Local
        };
        Self::new(kind, source, id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginSelectionImpact {
    pub key: PluginKey,
    /// None 表示本次审阅将安装，而非已安装但停用。
    pub before: Option<bool>,
    pub after: bool,
}

#[derive(Clone, Copy)]
pub(super) enum Selection<'a> {
    Official,
    Ids(&'a BTreeSet<String>),
    Keys(&'a BTreeSet<PluginKey>),
}

impl Selection<'_> {
    pub fn includes(self, key: &PluginKey) -> bool {
        match self {
            Self::Official => key.source == PluginSource::Official,
            Self::Ids(ids) => ids.contains(&key.id),
            Self::Keys(keys) => keys.contains(key),
        }
    }

    /// 校验完整投影后才能交出计划；旧接口不凭来源或遍历顺序猜测目标。
    pub fn validate(self, impacts: &[PluginSelectionImpact]) -> Result<()> {
        let unavailable = |id: &str| invalid(format!("Selected plugin is unavailable: {id}"));
        match self {
            Self::Official => return Ok(()),
            Self::Ids(ids) => {
                for id in ids {
                    let mut matches = impacts.iter().filter(|impact| impact.key.id == *id);
                    if matches.next().is_none() {
                        return Err(unavailable(id));
                    }
                    if matches.next().is_some() {
                        return Err(AppError::new(
                            AppErrorKind::Conflict,
                            format!("Ambiguous plugin ID {id}; select a plugin kind and source"),
                        ));
                    }
                }
            }
            Self::Keys(keys) => {
                for key in keys {
                    if !impacts.iter().any(|impact| impact.key == *key) {
                        return Err(unavailable(&key.id));
                    }
                }
            }
        }
        if impacts.is_empty() {
            return Err(invalid("Select at least one plugin"));
        }
        Ok(())
    }
}
