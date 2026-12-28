//! 只在后台读取完整快照。本地首次扫描仍分批送达，所有来源交付相同的条目块。
use crate::state::directory_entries::DirectoryEntries;
use aether_core::{
    AppError, AppErrorKind, CancelToken, FileEntry, Location, Result, Store, remote::RemoteService,
};

pub(crate) struct Snapshot {
    pub entries: DirectoryEntries,
    /// 只报告连接根目录和配置版本；是否记录本次访问由仍持有请求的窗口决定。
    pub remote_root: Option<(String, u64)>,
}

pub(crate) fn read_snapshot(
    location: &Location,
    hidden: bool,
    cancel: &CancelToken,
    store: &Store,
    remote: &RemoteService,
) -> Result<Snapshot> {
    cancel.check()?;
    let mut remote_root = None;
    let entries = match location {
        Location::Local(path) => aether_core::fs::list_directory(path, hidden, cancel)?,
        Location::Snapshot(folder) => {
            if folder.kind() != aether_plugin_protocol::directory::EntryType::Directory {
                return Err(AppError::new(
                    AppErrorKind::InvalidPath,
                    "Snapshot item is not a folder",
                ));
            }
            let mut items = Vec::with_capacity(folder.children().len());
            for child in folder.children() {
                cancel.check()?;
                if hidden || !child.name().starts_with('.') {
                    items.push(child.file_entry());
                }
            }
            items
        }
        Location::Collection(collection) => {
            let mut entries = Vec::new();
            for item in store.list_collection(collection)? {
                cancel.check()?;
                if let Location::Local(path) = item
                    && let Ok(entry) = FileEntry::from_path(&path)
                {
                    entries.push(entry);
                }
            }
            entries
        }
        Location::Remote { connection, path } => {
            let config = remote
                .connections()?
                .into_iter()
                .find(|c| c.id == connection.0)
                .ok_or_else(|| {
                    AppError::new(
                        AppErrorKind::NotFound,
                        "Connection configuration was not found",
                    )
                })?;
            let rows = remote.list(&config, path, hidden, cancel)?;
            if path == &config.base_path {
                remote_root = Some((config.id, config.revision));
            }
            rows.into_iter()
                .map(|row| row.into_file_entry(&connection.0))
                .collect()
        }
    };
    cancel.check()?;
    Ok(Snapshot {
        entries: DirectoryEntries::from(entries),
        remote_root,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_core::{
        CollectionId, ConnectionId,
        secrets::{SecretId, SecretRead, SecretStore, SecretString},
    };
    use std::sync::Arc;

    struct NoSecrets;
    impl SecretStore for NoSecrets {
        fn get(&self, _: &SecretId) -> Result<SecretRead> {
            panic!("Unexpected secret read")
        }
        fn set(&self, _: &SecretId, _: &SecretString) -> Result<()> {
            panic!("Unexpected secret write")
        }
        fn delete(&self, _: &SecretId) -> Result<()> {
            panic!("Unexpected secret deletion")
        }
    }

    #[test]
    fn local_and_collection_share_identity_and_cancel_before_resolving_sources() {
        let store = Arc::new(Store::open_memory().unwrap());
        let remote = RemoteService::new(store.clone(), Arc::new(NoSecrets));
        let root = tempfile::tempdir().unwrap();
        let name = root.path().join("report.csv");
        std::fs::write(&name, "a,b").unwrap();
        store.set_favorite(&Location::Local(name), true).unwrap();
        let token = CancelToken::new();
        let read = |location| read_snapshot(&location, false, &token, &store, &remote);
        let local = read(Location::Local(root.path().into())).unwrap();
        let collection = read(Location::Collection(CollectionId::Favorites)).unwrap();
        assert_eq!(collection.entries.len(), 1);
        assert_eq!(local.entries[0].key, collection.entries[0].key);
        assert_eq!(local.entries[0].identity, collection.entries[0].identity);
        assert!(collection.remote_root.is_none());
        let absent = Location::Remote {
            connection: ConnectionId("absent".into()),
            path: "/".into(),
        };
        assert_eq!(
            read(absent.clone()).err().unwrap().kind,
            AppErrorKind::NotFound
        );
        token.cancel();
        assert_eq!(read(absent).err().unwrap().kind, AppErrorKind::Cancelled);
    }
}
