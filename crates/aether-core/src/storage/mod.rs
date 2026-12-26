use crate::{
    AppError, AppErrorKind, CollectionId, Location, Result, Settings, TagId, secrets::SecretId,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

mod migrations;
mod plugin_platform;
mod recents;
mod settings_changes;
pub(crate) mod settings_io;
pub use recents::RecentLocation;
pub use settings_changes::SettingsChange;

/// 打开存储后完成迁移的目标版本，供本地诊断与迁移检查共用。
pub const DATABASE_SCHEMA_VERSION: u32 = 7;

pub struct Store {
    connection: Mutex<Connection>,
    pub(crate) undo_locks: Mutex<std::collections::HashSet<String>>,
    // A prepared Keychain account is live work until activation or failure.
    // Serialize its full lifecycle across services sharing this canonical Store.
    pub(crate) credential_operations: Mutex<()>,
}
#[derive(Clone, Debug, Serialize, serde::Deserialize)]
pub struct HostTrustRecord {
    pub host: String,
    pub port: u16,
    pub algorithm: String,
    pub public_key: Vec<u8>,
    pub revision: u64,
}
#[derive(Clone, Debug)]
pub struct CredentialCleanup {
    pub secret_id: SecretId,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, serde::Deserialize)]
pub struct ActiveOperation {
    pub id: String,
    pub kind: String,
    pub phase: String,
    pub updated_at_ms: i64,
    pub payload: serde_json::Value,
}
pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(i64::MAX as u128) as i64
}
fn conflict() -> AppError {
    AppError::new(
        AppErrorKind::Conflict,
        "Data changed in another window; reload before saving",
    )
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| AppError::from_io(&e, parent))?;
        }
        match crate::os::private_options()
            .write(true)
            .create_new(true)
            .open(path)
        {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(AppError::from_io(&e, path)),
        }
        // 独立锁文件避免与 SQLite 自身的数据库字节锁冲突，也不能在解锁后删除。
        let mut lock_path = path.as_os_str().to_os_string();
        lock_path.push(".migration.lock");
        let lock_path = std::path::PathBuf::from(lock_path);
        let migration_lock = crate::os::private_options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|error| AppError::from_io(&error, &lock_path))?;
        migration_lock
            .lock()
            .map_err(|error| AppError::from_io(&error, &lock_path))?;
        Self::from_connection(Connection::open(path)?, Some(path))
    }
    pub fn open_memory() -> Result<Self> {
        Self::from_connection(Connection::open_in_memory()?, None)
    }
    fn from_connection(mut connection: Connection, path: Option<&Path>) -> Result<Self> {
        migrations::initialize(&mut connection, path)?;
        connection.execute_batch(
            "PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;",
        )?;
        let mut default_settings = Settings::default().values;
        default_settings.remove("plugins");
        connection.execute(
            "INSERT OR IGNORE INTO settings(id,schema_version,revision,payload_json,updated_at_ms) VALUES(1,1,0,?1,?2)",
            params![serde_json::to_string(&default_settings)?, now_ms()],
        )?;
        connection.execute(
            "INSERT OR IGNORE INTO plugin_registry(id,payload_json,updated_at_ms) VALUES(1,?1,?2)",
            params![
                serde_json::to_string(&crate::plugins::PluginRegistry::default())?,
                now_ms()
            ],
        )?;
        Ok(Self {
            connection: Mutex::new(connection),
            undo_locks: Mutex::new(Default::default()),
            credential_operations: Mutex::new(()),
        })
    }
    pub(crate) fn with_connection<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| AppError::internal("Database lock poisoned"))?;
        f(&connection)
    }
    pub(crate) fn with_transaction<T>(
        &self,
        f: impl FnOnce(&Transaction<'_>) -> Result<T>,
    ) -> Result<T> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| AppError::internal("Database lock poisoned"))?;
        let tx = connection.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let result = f(&tx)?;
        tx.commit()?;
        Ok(result)
    }
    pub fn load_settings(&self) -> Result<Settings> {
        self.with_connection(settings_io::load)
    }
    pub fn save_settings(&self, settings: &Settings, expected_revision: u64) -> Result<Settings> {
        settings.validate()?;
        let _credentials = self
            .credential_operations
            .lock()
            .map_err(|_| AppError::internal("Credential lifecycle lock poisoned"))?;
        self.with_transaction(|tx| {
            let previous: String = tx.query_row("SELECT payload_json FROM settings WHERE id=1", [], |row| row.get(0))?;
            let previous: serde_json::Value = serde_json::from_str(&previous)?;
            settings_io::write(tx, settings, expected_revision)?;
            let current: std::collections::HashSet<_> = settings.values.get("aiProviders").and_then(|v|v.as_array()).into_iter().flatten()
                .filter_map(|provider|provider["secretId"].as_str()).collect();
            for old in previous["aiProviders"].as_array().into_iter().flatten().filter_map(|provider|provider["secretId"].as_str()) {
                if !current.contains(old) {
                    tx.execute("INSERT OR IGNORE INTO credential_cleanup(secret_id,reason,created_at_ms) VALUES(?1,'superseded',?2)", params![old,now_ms()])?;
                }
            }
            Ok(())
        })?;
        let mut saved = settings.clone();
        saved.revision = expected_revision + 1;
        Ok(saved)
    }
    pub fn list_collection(&self, collection: &CollectionId) -> Result<Vec<Location>> {
        let (kind, key) = collection_columns(collection);
        self.with_connection(|c| { let mut query=c.prepare("SELECT location_json FROM collection_items WHERE collection_kind=?1 AND collection_key=?2 ORDER BY position,location_key")?;
            let rows=query.query_map(params![kind,key],|r|r.get::<_,String>(0))?;
            rows.map(|row|Ok(serde_json::from_str(&row?)?)).collect() })
    }
    pub fn favorites(&self) -> Result<Vec<Location>> {
        self.list_collection(&CollectionId::Favorites)
    }
    pub fn recents(&self) -> Result<Vec<Location>> {
        self.list_collection(&CollectionId::Recent)
    }
    pub fn set_favorite(&self, location: &Location, enabled: bool) -> Result<()> {
        ensure_real_location(location)?;
        self.with_transaction(|tx| { if enabled { insert_collection(tx,"favorites","",location,None)?; } else { tx.execute("DELETE FROM collection_items WHERE collection_kind='favorites' AND location_key=?1",[location.stable_key()])?; } Ok(()) })
    }
    pub fn assign_tags(&self, location: &Location, tags: &[String]) -> Result<()> {
        ensure_real_location(location)?;
        let tags: std::collections::BTreeSet<_> = tags
            .iter()
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
            .collect();
        if tags.len() > 32 {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "An item can have at most 32 tags",
            ));
        }
        if tags.iter().any(|t| t.len() > 256 || t.contains('\0')) {
            return Err(AppError::new(AppErrorKind::InvalidPath, "Invalid tag"));
        }
        self.with_transaction(|tx| {
            tx.execute(
                "DELETE FROM collection_items WHERE collection_kind='tag' AND location_key=?1",
                [location.stable_key()],
            )?;
            for tag in tags {
                insert_collection(tx, "tag", tag, location, None)?;
            }
            Ok(())
        })
    }
    pub fn tags_for(&self, location: &Location) -> Result<Vec<String>> {
        self.with_connection(|c| { let mut q=c.prepare("SELECT collection_key FROM collection_items WHERE collection_kind='tag' AND location_key=?1 ORDER BY collection_key")?;
            Ok(q.query_map([location.stable_key()],|r|r.get(0))?.collect::<std::result::Result<_,_>>()?) })
    }
    pub fn tag_assignments(&self) -> Result<std::collections::HashMap<Location, Vec<String>>> {
        self.with_connection(|c| {let mut q=c.prepare("SELECT location_json,collection_key FROM collection_items WHERE collection_kind='tag' ORDER BY location_key,collection_key")?;let mut assignments=std::collections::HashMap::new();for row in q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))?{let(location,tag)=row?;assignments.entry(serde_json::from_str(&location)?).or_insert_with(Vec::new).push(tag);}Ok(assignments)})
    }
    pub fn all_tags(&self) -> Result<Vec<String>> {
        self.with_connection(|c| { let mut q=c.prepare("SELECT DISTINCT collection_key FROM collection_items WHERE collection_kind='tag' ORDER BY collection_key")?; Ok(q.query_map([],|r|r.get(0))?.collect::<std::result::Result<_,_>>()?) })
    }
    pub fn record_recent(&self, location: &Location) -> Result<()> {
        ensure_real_location(location)?;
        self.with_transaction(|tx| {
            tx.execute("DELETE FROM collection_items WHERE collection_kind='recent' AND location_key=?1",[location.stable_key()])?;
            tx.execute("UPDATE collection_items SET position=position+1 WHERE collection_kind='recent'",[])?;
            tx.execute("INSERT INTO collection_items(collection_kind,collection_key,location_key,location_json,position,opened_at_ms) VALUES('recent','',?1,?2,0,?3)",params![location.stable_key(),serde_json::to_string(location)?,now_ms()])?;
            tx.execute("DELETE FROM collection_items WHERE collection_kind='recent' AND location_key NOT IN (SELECT location_key FROM collection_items WHERE collection_kind='recent' ORDER BY position,location_key LIMIT 500)",[])?; Ok(())
        })
    }
    pub fn clear_recents(&self) -> Result<()> {
        self.with_connection(|c| {
            c.execute(
                "DELETE FROM collection_items WHERE collection_kind='recent'",
                [],
            )?;
            Ok(())
        })
    }
    pub fn delete_tag(&self, tag: &str) -> Result<()> {
        self.with_connection(|c| {
            c.execute(
                "DELETE FROM collection_items WHERE collection_kind='tag' AND collection_key=?1",
                [tag],
            )?;
            Ok(())
        })
    }
    pub fn move_collection_location(
        &self,
        source: &Location,
        destination: &Location,
    ) -> Result<()> {
        self.with_transaction(|tx| {
            let mut q=tx.prepare("SELECT collection_kind,collection_key,opened_at_ms FROM collection_items WHERE location_key=?1")?;
            let rows=q.query_map([source.stable_key()],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,Option<i64>>(2)?)))?.collect::<std::result::Result<Vec<_>,_>>()?;
            for (kind,key,opened) in rows { insert_collection(tx,&kind,&key,destination,opened)?; }
            tx.execute("DELETE FROM collection_items WHERE location_key=?1",[source.stable_key()])?; Ok(())
        })
    }
    pub fn load_remotes<T: DeserializeOwned>(&self) -> Result<Vec<(u64, T)>> {
        self.remote_rows(|revision, value, _| (revision, value))
    }
    pub(crate) fn remote_rows<T: DeserializeOwned, R>(
        &self,
        map: impl Fn(u64, T, i64) -> R,
    ) -> Result<Vec<R>> {
        self.with_connection(|c| {
            let mut q = c.prepare(
                "SELECT revision,payload_json,updated_at_ms FROM remote_connections ORDER BY id",
            )?;
            let rows = q.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)? as u64,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            })?;
            rows.map(|row| {
                let (revision, text, activity) = row?;
                Ok(map(revision, serde_json::from_str(&text)?, activity))
            })
            .collect()
        })
    }
    pub fn save_remote<T: Serialize>(
        &self,
        id: &str,
        value: &T,
        expected_revision: Option<u64>,
    ) -> Result<u64> {
        let value = serde_json::to_value(value)?;
        crate::settings::reject_secrets(&value)?;
        let payload = serde_json::to_string(&value)?;
        self.with_transaction(|tx| save_remote_tx(tx, id, &payload, expected_revision))
    }
    pub fn delete_remote(&self, id: &str, expected_revision: u64) -> Result<()> {
        self.with_transaction(|tx| {
            if tx.execute(
                "DELETE FROM remote_connections WHERE id=?1 AND revision=?2",
                params![id, expected_revision as i64],
            )? != 1
            {
                return Err(conflict());
            }
            Ok(())
        })
    }
    pub fn load_host_trust(&self, host: &str, port: u16) -> Result<Vec<HostTrustRecord>> {
        self.with_connection(|c| { let mut q=c.prepare("SELECT algorithm,public_key_bytes,revision FROM host_trust WHERE host=?1 AND port=?2")?;
            Ok(q.query_map(params![host,port],|r|Ok(HostTrustRecord {host:host.into(),port,algorithm:r.get(0)?,public_key:r.get(1)?,revision:r.get::<_,i64>(2)? as u64}))?.collect::<std::result::Result<_,_>>()?) })
    }
    pub fn save_host_trust(&self, record: &HostTrustRecord) -> Result<u64> {
        self.with_transaction(|tx| {
            let current:Option<i64>=tx.query_row("SELECT revision FROM host_trust WHERE host=?1 AND port=?2 AND algorithm=?3",params![record.host,record.port,record.algorithm],|r|r.get(0)).optional()?;
            if current.is_some_and(|r|r!=record.revision as i64) {return Err(conflict());}
            let next=current.unwrap_or(0)+1;
            tx.execute("INSERT INTO host_trust(host,port,algorithm,public_key_bytes,revision,accepted_at_ms) VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(host,port,algorithm) DO UPDATE SET public_key_bytes=excluded.public_key_bytes,revision=excluded.revision,accepted_at_ms=excluded.accepted_at_ms",params![record.host,record.port,record.algorithm,record.public_key,next,now_ms()])?; Ok(next as u64)
        })
    }
    pub fn prepare_secret(&self, id: &SecretId) -> Result<()> {
        self.with_connection(|c| { c.execute("INSERT OR IGNORE INTO credential_cleanup(secret_id,reason,created_at_ms) VALUES(?1,'prepared-set',?2)",params![id.0,now_ms()])?;Ok(()) })
    }
    pub fn credential_cleanup(&self) -> Result<Vec<CredentialCleanup>> {
        self.with_connection(|c| {
            let mut q = c.prepare(
                "SELECT secret_id,reason FROM credential_cleanup ORDER BY created_at_ms",
            )?;
            Ok(q.query_map([], |r| {
                Ok(CredentialCleanup {
                    secret_id: SecretId(r.get(0)?),
                    reason: r.get(1)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?)
        })
    }
    pub fn finish_secret_cleanup(&self, id: &SecretId) -> Result<()> {
        self.with_connection(|c| {
            c.execute("DELETE FROM credential_cleanup WHERE secret_id=?1", [&id.0])?;
            Ok(())
        })
    }
    pub fn export_public(&self) -> Result<serde_json::Value> {
        self.with_transaction(|tx| {
            let settings:String=tx.query_row("SELECT payload_json FROM settings WHERE id=1",[],|r|r.get(0))?;
            let mut settings:serde_json::Value=serde_json::from_str(&settings)?;clear_secret_references(&mut settings);
            let plugin_registry: String = tx.query_row("SELECT payload_json FROM plugin_registry WHERE id=1", [], |row| row.get(0))?;
            settings["plugins"] = serde_json::from_str(&plugin_registry)?;
            let mut favorites=Vec::new();let mut recent=Vec::new();let mut tags=Vec::new();
            let mut q=tx.prepare("SELECT collection_kind,collection_key,location_json FROM collection_items ORDER BY collection_kind,collection_key,position,location_key")?;
            for row in q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?)))? {
                let (kind,key,location)=row?;let location:serde_json::Value=serde_json::from_str(&location)?;
                match kind.as_str(){"favorites"=>favorites.push(location),"recent"=>recent.push(location),"tag"=>tags.push(serde_json::json!({"location":location,"tag":key})),_=>{}}
            }
            let mut q=tx.prepare("SELECT payload_json FROM remote_connections ORDER BY id")?;
            let mut remotes=Vec::new();for row in q.query_map([],|r|r.get::<_,String>(0))? {let mut value:serde_json::Value=serde_json::from_str(&row?)?;clear_secret_references(&mut value);remotes.push(value);}
            Ok(serde_json::json!({"format":"aether-gpui","schemaVersion":1,"appVersion":env!("CARGO_PKG_VERSION"),"exportedAtMs":now_ms(),"settings":settings,"favorites":favorites,"recentItems":recent,"tagAssignments":tags,"connections":remotes}))
        })
    }
    pub fn begin_active_operation(
        &self,
        id: &str,
        kind: &str,
        payload: &serde_json::Value,
    ) -> Result<()> {
        crate::settings::reject_secrets(payload)?;
        self.with_transaction(|tx|{let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM active_operations WHERE id=?1 UNION ALL SELECT 1 FROM operation_sessions WHERE id=?1)",[id],|r|r.get(0))?;if exists{return Err(AppError::new(AppErrorKind::Conflict,"Operation ID has already been used"));}tx.execute("INSERT INTO active_operations(id,kind,phase,updated_at_ms,payload_json) VALUES(?1,?2,'prepared',?3,?4)",params![id,kind,now_ms(),serde_json::to_string(payload)?])?;Ok(())})
    }
    pub(crate) fn update_active_operation(
        &self,
        id: &str,
        phase: &str,
        payload: &serde_json::Value,
    ) -> Result<()> {
        self.with_connection(|c|{if c.execute("UPDATE active_operations SET phase=?1,updated_at_ms=?2,payload_json=?3 WHERE id=?4",params![phase,now_ms(),serde_json::to_string(payload)?,id])?!=1{return Err(AppError::new(AppErrorKind::NotFound,"Operation journal is missing"));}Ok(())})
    }
    pub fn active_operations(&self) -> Result<Vec<ActiveOperation>> {
        self.with_connection(|c|{let mut q=c.prepare("SELECT id,kind,phase,updated_at_ms,payload_json FROM active_operations ORDER BY updated_at_ms,id")?;q.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,i64>(3)?,r.get::<_,String>(4)?)))?.map(|row|{let(id,kind,phase,updated_at_ms,text)=row?;Ok(ActiveOperation{id,kind,phase,updated_at_ms,payload:serde_json::from_str(&text)?})}).collect()})
    }
    /// Invoke once during application startup. Interrupted writes are facts to inspect, never commands to replay.
    pub fn recover_interrupted_operations(&self) -> Result<Vec<ActiveOperation>> {
        self.with_connection(|c| {
            c.execute(
                "UPDATE active_operations SET phase='interrupted' WHERE phase!='interrupted'",
                [],
            )?;
            Ok(())
        })?;
        self.active_operations()
    }
}
pub(crate) fn clear_secret_references(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map {
                if matches!(
                    key.as_str(),
                    "secretId" | "secret_id" | "passwordSecretId" | "passphraseSecretId"
                ) {
                    *value = serde_json::Value::Null;
                } else {
                    clear_secret_references(value);
                }
            }
        }
        serde_json::Value::Array(values) => {
            for value in values {
                clear_secret_references(value);
            }
        }
        _ => {}
    }
}
pub(crate) fn save_remote_tx(
    tx: &Transaction<'_>,
    id: &str,
    payload: &str,
    expected_revision: Option<u64>,
) -> Result<u64> {
    if id.is_empty() {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Connection ID is empty",
        ));
    }
    match expected_revision {
        Some(revision) => {
            if tx.execute("UPDATE remote_connections SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=?3 AND revision=?4",params![payload,now_ms(),id,revision as i64])?!=1 {return Err(conflict());}
            Ok(revision + 1)
        }
        None => {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM remote_connections WHERE id=?1)",
                [id],
                |r| r.get(0),
            )?;
            if exists {
                return Err(conflict());
            }
            tx.execute("INSERT INTO remote_connections(id,revision,payload_json,updated_at_ms) VALUES(?1,1,?2,?3)",params![id,payload,now_ms()])?;
            Ok(1)
        }
    }
}
pub(crate) fn insert_collection(
    tx: &Transaction<'_>,
    kind: &str,
    key: &str,
    location: &Location,
    opened: Option<i64>,
) -> Result<()> {
    ensure_real_location(location)?;
    tx.execute("INSERT OR IGNORE INTO collection_items(collection_kind,collection_key,location_key,location_json,position,opened_at_ms) VALUES(?1,?2,?3,?4,(SELECT COALESCE(MAX(position)+1,0) FROM collection_items WHERE collection_kind=?1 AND collection_key=?2),?5)",params![kind,key,location.stable_key(),serde_json::to_string(location)?,opened])?;
    Ok(())
}
fn collection_columns(collection: &CollectionId) -> (&str, &str) {
    match collection {
        CollectionId::Favorites => ("favorites", ""),
        CollectionId::Recent => ("recent", ""),
        CollectionId::Tag(TagId(tag)) => ("tag", tag),
    }
}
fn ensure_real_location(location: &Location) -> Result<()> {
    if matches!(location, Location::Collection(_)) {
        Err(AppError::new(
            AppErrorKind::InvalidPath,
            "A collection cannot contain another collection",
        ))
    } else {
        Ok(())
    }
}
