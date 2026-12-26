//! Read-only remote browsing. Configurations contain secret references only.
mod address;
mod ftp;
mod sftp;
mod smb;
mod webdav;

use crate::{
    AppError, AppErrorKind, CancelToken, ConnectionId, EntryCapabilities, EntryKey, FileEntry,
    FileKind, Location, Result, Timestamp,
    secrets::{SecretChange, SecretId, SecretRead, SecretStore, SecretString},
    storage::{HostTrustRecord, Store, now_ms, save_remote_tx},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr, TcpStream},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RemoteProtocol {
    Sftp,
    Ftp,
    WebDavHttps,
    WebDavHttp,
    Smb,
}
impl RemoteProtocol {
    pub fn default_port(self) -> u16 {
        match self {
            Self::Sftp => 22,
            Self::Ftp => 21,
            Self::WebDavHttps => 443,
            Self::WebDavHttp => 80,
            Self::Smb => 445,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RemoteAuth {
    Password,
    PrivateKey,
    Agent,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteConnection {
    pub id: String,
    pub revision: u64,
    pub name: String,
    pub protocol: RemoteProtocol,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub base_path: String,
    pub auth_method: RemoteAuth,
    pub private_key_path: Option<PathBuf>,
    pub secret_id: Option<SecretId>,
    pub enabled: bool,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    /// 最近保存或打开的时间来自行元数据，不写入配置或导出文件。
    #[serde(skip)]
    pub activity_at_ms: i64,
}
impl RemoteConnection {
    pub fn new(name: impl Into<String>, protocol: RemoteProtocol, host: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            revision: 0,
            name: name.into(),
            protocol,
            host: host.into(),
            port: protocol.default_port(),
            username: if protocol == RemoteProtocol::Ftp {
                "anonymous".into()
            } else {
                String::new()
            },
            base_path: "/".into(),
            auth_method: RemoteAuth::Password,
            private_key_path: None,
            secret_id: None,
            enabled: true,
            created_at_ms: now_ms(),
            updated_at_ms: now_ms(),
            activity_at_ms: 0,
        }
    }
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty()
            || self.name.trim().is_empty()
            || self.port == 0
            || self.host.is_empty()
            || self
                .host
                .chars()
                .any(|c| c.is_whitespace() || "/@?#\\".contains(c))
        {
            return Err(invalid("Invalid connection name, host, or port"));
        }
        url::Host::parse(&self.host)
            .or_else(|_| {
                self.host
                    .parse::<std::net::Ipv6Addr>()
                    .map(url::Host::Ipv6)
                    .map_err(|_| url::ParseError::InvalidIpv6Address)
            })
            .map_err(|_| invalid("Invalid hostname or IP address"))?;
        if self.username.contains(['\r', '\n', '\0']) {
            return Err(invalid("Control characters in username"));
        }
        normalize_path(&self.base_path)?;
        if self.auth_method == RemoteAuth::PrivateKey
            && (self.protocol != RemoteProtocol::Sftp
                || !self
                    .private_key_path
                    .as_ref()
                    .is_some_and(|p| p.is_absolute()))
        {
            return Err(invalid(
                "Private-key authentication requires SFTP and an absolute key path",
            ));
        }
        if self.auth_method == RemoteAuth::Agent && self.protocol != RemoteProtocol::Sftp {
            return Err(invalid("SSH agent authentication requires SFTP"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct RemoteEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub size_bytes: Option<u64>,
    pub modified: Option<Timestamp>,
}
impl RemoteEntry {
    pub fn into_file_entry(self, connection: &str) -> FileEntry {
        FileEntry {
            key: EntryKey(Location::Remote {
                connection: ConnectionId(connection.into()),
                path: self.path.clone(),
            }),
            path: PathBuf::from(&self.path),
            name: self.name.clone().into(),
            display_name: self.name,
            kind: if self.is_dir {
                FileKind::Directory
            } else if self.is_symlink {
                FileKind::Symlink
            } else {
                FileKind::RemoteUnknown
            },
            is_dir: self.is_dir,
            is_symlink: self.is_symlink,
            size_bytes: self.size_bytes,
            size_is_approximate: false,
            allocated_bytes: None,
            modified: self.modified,
            created: None,
            added: None,
            last_opened: None,
            capabilities: EntryCapabilities {
                read_children: self.is_dir,
                ..Default::default()
            },
            identity: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HostKey {
    pub host: String,
    pub port: u16,
    pub algorithm: String,
    pub fingerprint: String,
    pub public_key: Vec<u8>,
}

pub(super) enum RequestCredential {
    Saved,
    Draft(SecretChange),
}
impl RequestCredential {
    fn resolve(
        self,
        service: &RemoteService,
        connection: &RemoteConnection,
    ) -> Result<Option<SecretString>> {
        if connection.auth_method == RemoteAuth::Agent {
            return Ok(None);
        }
        match self {
            Self::Saved | Self::Draft(SecretChange::Keep) => service.credential(connection),
            Self::Draft(SecretChange::Set(secret)) => Ok(Some(secret)),
            Self::Draft(SecretChange::Clear) => Ok(None),
        }
    }
}

/// 一次读取只传叶名。None 表示没有启用策略，错误不能解释为默认规则。
pub trait RemoteVisibility: Send + Sync {
    fn filter(
        &self,
        names: &[&str],
        deadline: Instant,
        cancel: &CancelToken,
    ) -> Result<Option<Vec<bool>>>;
}

pub fn default_visible(name: &str) -> bool {
    !name.starts_with('.')
}

pub struct RemoteService {
    visibility: Option<Arc<dyn RemoteVisibility>>,
    store: Arc<Store>,
    secrets: Arc<dyn SecretStore>,
    sessions: Mutex<HashMap<String, Arc<Mutex<Option<sftp::CachedSession>>>>>,
    active: Mutex<HashMap<String, HashMap<String, CancelToken>>>,
    pub timeout: Duration,
}
struct ActiveRequest<'a> {
    service: &'a RemoteService,
    connection: String,
    id: String,
}
impl Drop for ActiveRequest<'_> {
    fn drop(&mut self) {
        if let Ok(mut active) = self.service.active.lock()
            && let Some(requests) = active.get_mut(&self.connection)
        {
            requests.remove(&self.id);
            if requests.is_empty() {
                active.remove(&self.connection);
            }
        }
    }
}
impl RemoteService {
    pub fn new(store: Arc<Store>, secrets: Arc<dyn SecretStore>) -> Self {
        Self {
            visibility: None,
            store,
            secrets,
            sessions: Mutex::new(HashMap::new()),
            active: Mutex::new(HashMap::new()),
            timeout: Duration::from_secs(5),
        }
    }
    pub fn with_visibility(mut self, visibility: Arc<dyn RemoteVisibility>) -> Self {
        self.visibility = Some(visibility);
        self
    }

    pub fn connections(&self) -> Result<Vec<RemoteConnection>> {
        self.store
            .remote_rows(|revision, mut c: RemoteConnection, activity| {
                c.revision = revision;
                c.activity_at_ms = activity;
                c
            })
    }

    /// 成功打开起始目录后更新排序，不覆盖后来编辑或删除的连接。
    pub fn record_open(&self, id: &str, revision: u64) -> Result<Option<i64>> {
        let revision =
            i64::try_from(revision).map_err(|_| invalid("Invalid connection revision"))?;
        self.store.with_connection(|db| {
            let now = now_ms();
            let changed = db.execute(
                "UPDATE remote_connections SET updated_at_ms=?1 WHERE id=?2 AND revision=?3 AND updated_at_ms<?1",
                rusqlite::params![now, id, revision],
            )?;
            Ok((changed > 0).then_some(now))
        })
    }
    pub fn list(
        &self,
        connection: &RemoteConnection,
        path: &str,
        show_hidden: bool,
        cancel: &CancelToken,
    ) -> Result<Vec<RemoteEntry>> {
        connection.validate()?;
        if !connection.enabled {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Connection is disabled",
            ));
        }
        let path = normalize_path(path)?;
        let deadline = Deadline::new(self.timeout, cancel.clone());
        deadline.check()?;
        self.validate_credential_binding(connection)?;
        let id = uuid::Uuid::new_v4().to_string();
        self.active
            .lock()
            .map_err(|_| AppError::internal("Active request lock poisoned"))?
            .entry(connection.id.clone())
            .or_default()
            .insert(id.clone(), cancel.clone());
        let _active = ActiveRequest {
            service: self,
            connection: connection.id.clone(),
            id,
        };
        let slot = self.session_slot(&connection.id)?;
        let mut cached = loop {
            deadline.check()?;
            match slot.try_lock() {
                Ok(guard) => break guard,
                Err(std::sync::TryLockError::WouldBlock) => {
                    std::thread::sleep(Duration::from_millis(10))
                }
                Err(_) => return Err(AppError::internal("Connection lock poisoned")),
            }
        };
        if connection.revision > 0 {
            let saved = self
                .connections()?
                .into_iter()
                .find(|c| c.id == connection.id)
                .ok_or_else(|| AppError::new(AppErrorKind::NotFound, "Connection was removed"))?;
            if !saved.enabled || saved.revision != connection.revision {
                return Err(AppError::new(
                    AppErrorKind::SourceChanged,
                    "Connection configuration changed",
                ));
            }
        }
        let mut entries = match connection.protocol {
            RemoteProtocol::Smb => return Err(smb::system_mount_required()),
            RemoteProtocol::Sftp => sftp::list(
                self,
                connection,
                &path,
                &deadline,
                &mut cached,
                RequestCredential::Saved,
            )?,
            RemoteProtocol::Ftp => {
                ftp::list(self, connection, &path, &deadline, RequestCredential::Saved)?
            }
            RemoteProtocol::WebDavHttp | RemoteProtocol::WebDavHttps => {
                webdav::list(self, connection, &path, &deadline, RequestCredential::Saved)?
            }
        };
        drop(cached);
        entries.retain(|entry| !matches!(entry.name.as_str(), "" | "." | ".."));
        if show_hidden || entries.is_empty() {
            return Ok(entries);
        }
        if let Some(filter) = &self.visibility {
            let names: Vec<_> = entries.iter().map(|entry| entry.name.as_str()).collect();
            let decision = filter.filter(&names, deadline.end, cancel);
            deadline.check()?;
            if let Some(visible) = decision? {
                if visible.len() != entries.len() {
                    return Err(AppError::internal("Invalid remote visibility mask length"));
                }
                return Ok(entries
                    .into_iter()
                    .zip(visible)
                    .filter_map(|(row, keep)| keep.then_some(row))
                    .collect());
            }
        }
        entries.retain(|entry| default_visible(&entry.name));
        Ok(entries)
    }
    pub fn test(&self, connection: &RemoteConnection, cancel: &CancelToken) -> Result<()> {
        // 连接测试不把目录交给显示策略。
        self.list(connection, &connection.base_path, true, cancel)
            .map(|_| ())
    }
    /// Test the current draft without saving its configuration or credential.
    /// SFTP still verifies the actual host key before resolving a saved secret.
    pub fn test_draft(
        &self,
        connection: &RemoteConnection,
        change: SecretChange,
        cancel: &CancelToken,
    ) -> Result<()> {
        cancel.check()?;
        connection.validate()?;
        if !connection.enabled {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Connection is disabled",
            ));
        }
        if connection.auth_method == RemoteAuth::Agent && matches!(&change, SecretChange::Set(_)) {
            return Err(invalid(
                "SSH agent authentication does not use a saved password",
            ));
        }
        if matches!(&change, SecretChange::Keep) {
            self.validate_credential_binding(connection)?;
        }
        let path = normalize_path(&connection.base_path)?;
        let deadline = Deadline::new(self.timeout, cancel.clone());
        let credential = RequestCredential::Draft(change);
        // A draft must never reuse a session authenticated with another secret.
        match connection.protocol {
            RemoteProtocol::Smb => return Err(smb::system_mount_required()),
            RemoteProtocol::Sftp => {
                sftp::list(self, connection, &path, &deadline, &mut None, credential)
            }
            RemoteProtocol::Ftp => ftp::list(self, connection, &path, &deadline, credential),
            RemoteProtocol::WebDavHttp | RemoteProtocol::WebDavHttps => {
                webdav::list(self, connection, &path, &deadline, credential)
            }
        }
        .map(|_| ())
    }
    pub fn detect_host_key(
        &self,
        connection: &RemoteConnection,
        cancel: &CancelToken,
    ) -> Result<HostKey> {
        connection.validate()?;
        if connection.protocol != RemoteProtocol::Sftp {
            return Err(invalid("Host keys apply to SFTP"));
        }
        sftp::detect(connection, &Deadline::new(self.timeout, cancel.clone()))
    }
    /// Explicit trust of a displayed fingerprint. A changed existing host key
    /// requires removing the old trust through a separate user decision.
    pub fn accept_host_key(&self, key: &HostKey) -> Result<()> {
        let old = self.store.load_host_trust(&key.host, key.port)?;
        if old
            .iter()
            .any(|r| r.algorithm != key.algorithm || r.public_key != key.public_key)
        {
            return Err(AppError::new(
                AppErrorKind::HostKeyChanged,
                "Stored SSH host key differs",
            ));
        }
        if old.is_empty() {
            self.store.save_host_trust(&HostTrustRecord {
                host: key.host.clone(),
                port: key.port,
                algorithm: key.algorithm.clone(),
                public_key: key.public_key.clone(),
                revision: 0,
            })?;
        }
        Ok(())
    }
    pub fn save(
        &self,
        mut connection: RemoteConnection,
        change: SecretChange,
    ) -> Result<RemoteConnection> {
        let _credentials = self
            .store
            .credential_operations
            .lock()
            .map_err(|_| AppError::internal("Credential lifecycle lock poisoned"))?;
        connection.validate()?;
        if connection.auth_method == RemoteAuth::Agent && matches!(&change, SecretChange::Set(_)) {
            return Err(invalid(
                "SSH agent authentication does not use a saved password",
            ));
        }
        self.cancel_connection(&connection.id)?;
        // Serialize per connection with in-flight SFTP reads, and invalidate
        // cached authentication before changing or deleting credentials.
        let slot = self.session_slot(&connection.id)?;
        let mut cached = slot
            .lock()
            .map_err(|_| AppError::internal("Connection lock poisoned"))?;
        *cached = None;
        let old = self
            .connections()?
            .into_iter()
            .find(|c| c.id == connection.id);
        if old.as_ref().map(|c| c.revision)
            != if connection.revision == 0 {
                None
            } else {
                Some(connection.revision)
            }
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Connection changed; reload before saving",
            ));
        }
        if matches!(&change, SecretChange::Keep)
            && old.as_ref().is_some_and(|old| {
                old.secret_id.is_some() && !same_credential_identity(old, &connection)
            })
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Connection identity changed; enter a new credential or explicitly clear the saved one",
            ));
        }
        let previous = old.and_then(|c| c.secret_id);
        let mut prepared = None;
        match change {
            SecretChange::Keep => connection.secret_id = previous.clone(),
            SecretChange::Clear => connection.secret_id = None,
            SecretChange::Set(secret) => {
                let kind = if connection.auth_method == RemoteAuth::PrivateKey {
                    "passphrase"
                } else {
                    "password"
                };
                let id = SecretId(format!(
                    "remote:{}:{kind}:{}",
                    connection.id,
                    uuid::Uuid::new_v4()
                ));
                self.store.prepare_secret(&id)?;
                self.secrets.set(&id, &secret)?;
                match self.secrets.get(&id)? {
                    SecretRead::Available(value)
                        if value.expose_secret() == secret.expose_secret() => {}
                    _ => {
                        return Err(AppError::new(
                            AppErrorKind::Authentication,
                            "Credential read-back failed",
                        ));
                    }
                }
                connection.secret_id = Some(id.clone());
                prepared = Some(id);
            }
        }
        connection.updated_at_ms = now_ms();
        connection.activity_at_ms = connection.updated_at_ms;
        let expected = (connection.revision > 0).then_some(connection.revision);
        connection.revision += 1;
        let payload = serde_json::to_string(&connection)?;
        self.store.with_transaction(|tx|{
            save_remote_tx(tx,&connection.id,&payload,expected)?;
            if let Some(id)=&prepared{tx.execute("DELETE FROM credential_cleanup WHERE secret_id=?1",[&id.0])?;}
            if previous!=connection.secret_id && let Some(id)=&previous{tx.execute("INSERT OR IGNORE INTO credential_cleanup(secret_id,reason,created_at_ms) VALUES(?1,'superseded',?2)",rusqlite::params![id.0,now_ms()])?;}Ok(())
        })?;
        drop(cached);
        self.cleanup_credentials_locked()?;
        Ok(connection)
    }
    pub fn delete(&self, connection: &RemoteConnection) -> Result<()> {
        let _credentials = self
            .store
            .credential_operations
            .lock()
            .map_err(|_| AppError::internal("Credential lifecycle lock poisoned"))?;
        let revision = i64::try_from(connection.revision)
            .map_err(|_| invalid("Connection revision is out of range"))?;
        self.cancel_connection(&connection.id)?;
        let slot = self.session_slot(&connection.id)?;
        let mut cached = slot
            .lock()
            .map_err(|_| AppError::internal("Connection lock poisoned"))?;
        *cached = None;
        self.store.with_transaction(|tx|{
            if tx.execute("DELETE FROM remote_connections WHERE id=?1 AND revision=?2",rusqlite::params![connection.id,revision])?!=1{return Err(AppError::new(AppErrorKind::Conflict,"Connection changed"));}
            if let Some(id)=&connection.secret_id{tx.execute("INSERT OR IGNORE INTO credential_cleanup(secret_id,reason,created_at_ms) VALUES(?1,'deleted',?2)",rusqlite::params![id.0,now_ms()])?;}Ok(())
        })?;
        drop(cached);
        self.cleanup_credentials_locked()
    }
    pub fn cleanup_credentials(&self) -> Result<()> {
        let _credentials = self
            .store
            .credential_operations
            .lock()
            .map_err(|_| AppError::internal("Credential lifecycle lock poisoned"))?;
        self.cleanup_credentials_locked()
    }
    fn cleanup_credentials_locked(&self) -> Result<()> {
        let referenced: std::collections::HashSet<_> = self
            .connections()?
            .into_iter()
            .filter_map(|c| c.secret_id)
            .collect();
        for row in self.store.credential_cleanup()? {
            if !row.secret_id.0.starts_with("remote:") || referenced.contains(&row.secret_id) {
                continue;
            }
            self.secrets.delete(&row.secret_id)?;
            self.store.finish_secret_cleanup(&row.secret_id)?;
        }
        Ok(())
    }
    fn session_slot(&self, id: &str) -> Result<Arc<Mutex<Option<sftp::CachedSession>>>> {
        Ok(self
            .sessions
            .lock()
            .map_err(|_| AppError::internal("Session cache lock poisoned"))?
            .entry(id.into())
            .or_default()
            .clone())
    }
    pub fn cancel_connection(&self, id: &str) -> Result<()> {
        if let Some(active) = self
            .active
            .lock()
            .map_err(|_| AppError::internal("Active request lock poisoned"))?
            .get(id)
        {
            for cancel in active.values() {
                cancel.cancel();
            }
        }
        Ok(())
    }
    fn credential(&self, connection: &RemoteConnection) -> Result<Option<SecretString>> {
        let Some(id) = &connection.secret_id else {
            return Ok(None);
        };
        self.validate_credential_binding(connection)?;
        match self.secrets.get(id)? {
            SecretRead::Available(secret) => Ok(Some(secret)),
            SecretRead::Missing => Err(AppError::new(
                AppErrorKind::Authentication,
                "Credential is missing",
            )),
            SecretRead::LockedOrDenied => Err(AppError::new(
                AppErrorKind::PermissionDenied,
                "Keychain is locked or access was denied",
            )),
        }
    }
    fn validate_credential_binding(&self, connection: &RemoteConnection) -> Result<()> {
        let Some(id) = &connection.secret_id else {
            return Ok(());
        };
        let saved = self
            .connections()?
            .into_iter()
            .find(|c| c.id == connection.id)
            .ok_or_else(|| {
                AppError::new(
                    AppErrorKind::Authentication,
                    "Save the connection before using its credential",
                )
            })?;
        if saved.secret_id.as_ref() != Some(id) || !same_credential_identity(&saved, connection) {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Saved credential belongs to a different connection identity",
            ));
        }
        Ok(())
    }
}

fn same_credential_identity(a: &RemoteConnection, b: &RemoteConnection) -> bool {
    a.protocol == b.protocol
        && a.host.eq_ignore_ascii_case(&b.host)
        && a.port == b.port
        && a.username == b.username
        && a.auth_method == b.auth_method
        && a.private_key_path == b.private_key_path
}

pub fn normalize_path(path: &str) -> Result<String> {
    if path.contains(['\0', '\r', '\n']) {
        return Err(invalid("Control characters in remote path"));
    }
    let mut parts = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    Ok(format!("/{}", parts.join("/")))
}
fn join_path(parent: &str, name: &str) -> Result<String> {
    if name.contains('/') || name.contains(['\0', '\r', '\n']) {
        return Err(invalid("Server returned an invalid leaf name"));
    }
    Ok(if parent == "/" {
        format!("/{name}")
    } else {
        format!("{parent}/{name}")
    })
}
fn invalid(detail: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail)
}
fn network(detail: &str) -> AppError {
    AppError::new(AppErrorKind::Network, detail)
}
#[derive(Clone)]
struct Deadline {
    end: Instant,
    cancel: CancelToken,
}
impl Deadline {
    fn new(timeout: Duration, cancel: CancelToken) -> Self {
        Self {
            end: Instant::now() + timeout,
            cancel,
        }
    }
    fn check(&self) -> Result<()> {
        self.cancel.check()?;
        if Instant::now() >= self.end {
            Err(network("Remote operation timed out"))
        } else {
            Ok(())
        }
    }
    fn remaining(&self) -> Result<Duration> {
        self.check()?;
        Ok(self.end.saturating_duration_since(Instant::now()))
    }
    fn step(&self) -> Result<Duration> {
        Ok(self.remaining()?.min(Duration::from_secs(2)))
    }
}

fn connect(connection: &RemoteConnection, deadline: &Deadline) -> Result<TcpStream> {
    deadline.check()?;
    let addresses: Vec<IpAddr> = if let Ok(ip) = connection.host.trim_matches(['[', ']']).parse() {
        vec![ip]
    } else {
        // The UI owns the one application runtime. This synchronous service is
        // dispatched through its spawn_blocking pool, where the handle is set.
        let runtime = tokio::runtime::Handle::try_current().map_err(|_| {
            AppError::internal("Remote DNS requires the application's background runtime")
        })?;
        runtime.block_on(async {
            let mut builder = hickory_resolver::TokioResolver::builder_tokio()
                .map_err(|_| network("System DNS configuration is unavailable"))?;
            builder.options_mut().timeout = deadline.step()?;
            builder.options_mut().attempts = 1;
            let resolver = builder.build();
            tokio::time::timeout(
                deadline.remaining()?,
                resolver.lookup_ip(connection.host.clone()),
            )
            .await
            .map_err(|_| network("DNS lookup timed out"))?
            .map(|ips| ips.iter().collect())
            .map_err(|_| network("DNS lookup failed"))
        })?
    };
    for ip in addresses {
        deadline.check()?;
        if let Ok(stream) =
            TcpStream::connect_timeout(&SocketAddr::new(ip, connection.port), deadline.step()?)
        {
            stream
                .set_read_timeout(Some(deadline.step()?))
                .map_err(|_| network("Could not set socket timeout"))?;
            stream
                .set_write_timeout(Some(deadline.step()?))
                .map_err(|_| network("Could not set socket timeout"))?;
            return Ok(stream);
        }
    }
    Err(network("Could not connect to remote host"))
}
