use crate::{
    history::{HistorySession, insert_history},
    remote::{RemoteAuth, RemoteConnection, RemoteProtocol},
    storage::{insert_collection, now_ms},
    *,
};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ImportReport {
    pub settings_changed: bool,
    pub favorites: usize,
    pub tags: usize,
    pub recents: usize,
    pub remote_connections: usize,
    pub history_sessions: usize,
    pub invalid_items: usize,
    pub already_imported: bool,
    pub warnings: Vec<String>,
    /// 运行时界面使用结构化原因；已持久化报告的诊断字符串格式保持不变。
    #[serde(skip)]
    pub warning_details: Vec<AppError>,
}
#[derive(Clone, Debug)]
struct Source {
    path: PathBuf,
    identity: ObjectIdentity,
}
#[derive(Clone, Debug)]
pub struct ImportPlan {
    pub id: String,
    pub report: ImportReport,
    sources: Vec<Source>,
    settings: Settings,
    expected_settings_revision: u64,
    settings_changed: bool,
    plugin_registry_imported: bool,
    favorites: Vec<Location>,
    recents: Vec<Location>,
    tags: Vec<(Location, Vec<String>)>,
    connections: Vec<RemoteConnection>,
    history: Vec<HistorySession>,
    descriptor: String,
    source_revision: String,
}
pub struct ConfirmedImport(ImportPlan);
impl ImportPlan {
    /// The displayed report includes skipped invalid rows and inactive imported commands.
    pub fn confirm(self) -> ConfirmedImport {
        ConfirmedImport(self)
    }
    pub fn settings_preview(&self) -> &Settings {
        &self.settings
    }
    pub fn exclude_settings(&mut self) {
        self.settings_changed = false;
        self.report.settings_changed = false;
    }
}

pub fn inspect_import(store: &Store, paths: &[PathBuf]) -> Result<ImportPlan> {
    let current = store.load_settings()?;
    let mut files = Vec::new();
    for path in paths {
        if path.is_dir() {
            for name in [
                "settings.json",
                "remote-connections.json",
                "operation-history.json",
                "ai-ops.json",
            ] {
                let child = path.join(name);
                if child.is_file() {
                    files.push(child);
                }
            }
        } else {
            files.push(path.clone());
        }
    }
    let mut seen = HashSet::new();
    files.retain(|p| seen.insert(p.clone()));
    if files.is_empty() {
        return Err(AppError::new(
            AppErrorKind::NotFound,
            "No supported legacy files were selected",
        ));
    }
    let mut plan = ImportPlan {
        id: uuid::Uuid::new_v4().to_string(),
        report: ImportReport::default(),
        sources: Vec::new(),
        settings: current.clone(),
        expected_settings_revision: current.revision,
        settings_changed: false,
        plugin_registry_imported: false,
        favorites: Vec::new(),
        recents: Vec::new(),
        tags: Vec::new(),
        connections: Vec::new(),
        history: Vec::new(),
        descriptor: String::new(),
        source_revision: String::new(),
    };
    let mut documents = Vec::new();
    for path in files {
        let file = std::fs::File::open(&path).map_err(|e| AppError::from_io(&e, &path))?;
        let identity = ObjectIdentity::from_file(&file)?;
        if identity.size_bytes > 16 * 1024 * 1024 {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "Import files must be at most 16 MiB",
            )
            .at(&path));
        }
        let mut bytes = Vec::new();
        file.take(16 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| AppError::from_io(&e, &path))?;
        if bytes.len() > 16 * 1024 * 1024 {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "Import file grew beyond 16 MiB",
            )
            .at(&path));
        }
        let mut value: Value = serde_json::from_slice(&bytes)?;
        drop(bytes);
        if let Some(version) = value
            .get("schemaVersion")
            .or_else(|| value.get("version"))
            .and_then(Value::as_u64)
            && version != 1
        {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                format!("Unsupported import schema {version}"),
            )
            .at(&path));
        }
        crate::settings::strip_secrets(&mut value, &mut plan.report.warning_details);
        crate::fs::verify_identity(&path, &identity)?;
        plan.sources.push(Source {
            path: path.clone(),
            identity,
        });
        documents.push((path, value));
    }
    let mut connection_ids = HashMap::new();
    for (_, value) in &documents {
        let connections = if value.is_array() {
            value.as_array()
        } else {
            value.get("connections").and_then(|v| {
                v.as_array()
                    .or_else(|| v.get("connections").and_then(Value::as_array))
            })
        };
        if let Some(connections) = connections {
            for connection in connections {
                let parsed = if value.get("format").and_then(Value::as_str) == Some("aether-gpui") {
                    native_connection(connection)
                } else {
                    legacy_connection(connection)
                };
                match parsed {
                    Ok((old, connection)) => {
                        connection_ids.insert(old, connection.id.clone());
                        if !plan.connections.iter().any(|c| c.id == connection.id) {
                            plan.connections.push(connection);
                        }
                    }
                    Err(error) => {
                        plan.report.invalid_items += 1;
                        plan.report.warning_details.push(error);
                    }
                }
            }
        }
    }
    let mut histories = BTreeMap::<String, (u8, HistorySession)>::new();
    for (path, value) in &documents {
        let native = value.get("format").and_then(Value::as_str) == Some("aether-gpui");
        if let Some(theme) = value
            .get("theme")
            .or_else(|| value.get("theme-settings"))
            .or_else(|| native.then(|| value.get("settings")).flatten())
        {
            let (settings, warnings) = Settings::from_legacy_with_warnings(theme)?;
            plan.report.warning_details.extend(warnings);
            if let Some(object) = theme.as_object() {
                plan.plugin_registry_imported |= object.contains_key("plugins");
                // 先切换再合并，避免部分导入将本机其他终端的启动项带到目标应用。
                if object.contains_key("terminalApp") {
                    plan.settings
                        .set("terminalApp", settings.values["terminalApp"].clone())?;
                }
                for key in object.keys() {
                    if key == "terminalApp" {
                        continue;
                    }
                    if let Some(clean) = settings.values.get(key) {
                        plan.settings.values.insert(key.clone(), clean.clone());
                    }
                }
                if crate::settings::terminals::imports_startup(object) {
                    plan.settings
                        .values
                        .insert("terminalCommandsEnabled".into(), json!(false));
                }
                if object.contains_key("accentColor") && !object.contains_key("surfaceSeed") {
                    plan.settings.values.remove("surfaceSeed");
                }
                if object.contains_key("accentColor") && !object.contains_key("exactPaletteColors")
                {
                    plan.settings.values.remove("exactPaletteColors");
                }
            }
            if theme.get("gridSize").is_some() {
                for key in ["gridWidth", "gridHeight"] {
                    if theme.get(key).is_none() {
                        plan.settings
                            .values
                            .insert(key.into(), settings.values[key].clone());
                    }
                }
            }
            if theme.get("aiProvider").is_some() && theme.get("aiProviders").is_none() {
                for key in ["aiProviders", "aiActiveProvider"] {
                    plan.settings
                        .values
                        .insert(key.into(), settings.values[key].clone());
                }
            }
            plan.settings.validate()?;
            plan.settings_changed = true;
        }
        for (key, recent) in [
            ("favorites", false),
            ("recentItems", true),
            ("aether-recent-items", true),
        ] {
            if let Some(values) = value.get(key).and_then(Value::as_array) {
                for value in values {
                    let parsed = if native {
                        native_location(value, &connection_ids)
                    } else {
                        value
                            .as_str()
                            .ok_or_else(|| invalid("Collection item must be a string"))
                            .and_then(|p| legacy_location(p, &connection_ids))
                    };
                    match parsed {
                        Ok(location) => {
                            let target = if recent {
                                &mut plan.recents
                            } else {
                                &mut plan.favorites
                            };
                            if !target.contains(&location) {
                                target.push(location);
                            }
                        }
                        Err(error) => {
                            plan.report.invalid_items += 1;
                            plan.report.warning_details.push(error);
                        }
                    }
                }
            }
        }
        if native && let Some(assignments) = value.get("tagAssignments").and_then(Value::as_array) {
            for assignment in assignments {
                let location = native_location(
                    assignment
                        .get("location")
                        .ok_or_else(|| invalid("Tag location is missing"))?,
                    &connection_ids,
                )?;
                let tag = assignment
                    .get("tag")
                    .and_then(Value::as_str)
                    .ok_or_else(|| invalid("Tag must be a string"))?
                    .to_owned();
                if let Some((_, tags)) = plan
                    .tags
                    .iter_mut()
                    .find(|(existing, _)| existing == &location)
                {
                    if !tags.contains(&tag) {
                        tags.push(tag);
                    }
                } else {
                    plan.tags.push((location, vec![tag]));
                }
            }
        }
        if let Some(tags) = value
            .get("fileTags")
            .or_else(|| value.get("aether-file-tags"))
            .and_then(Value::as_object)
        {
            for (path, tags) in tags {
                match legacy_location(path, &connection_ids) {
                    Ok(location) => {
                        let mut tags = tags
                            .as_array()
                            .ok_or_else(|| invalid("Tag values must be an array"))?
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect::<Vec<_>>();
                        tags.sort();
                        tags.dedup();
                        if tags.len() > 32 {
                            plan.report.warning_details.push(
                                AppError::new(
                                    AppErrorKind::ResourceLimit,
                                    "Only the first 32 distinct tags can be imported for an item",
                                )
                                .with_code("import.tags_limit"),
                            );
                            tags.truncate(32);
                        }
                        plan.tags.push((location, tags));
                    }
                    Err(error) => {
                        plan.report.invalid_items += 1;
                        plan.report.warning_details.push(error);
                    }
                }
            }
        }
        let modern = value.get("sessions:index:v1").is_some();
        let priority = if modern { 2 } else { 1 };
        let index = value
            .get(if modern {
                "sessions:index:v1"
            } else {
                "sessions:index:v2"
            })
            .and_then(|v| v.get("items"))
            .and_then(Value::as_array);
        let mut rows = Vec::new();
        if let Some(index) = index {
            for row in index {
                if let Some(id) = row.get("id").and_then(Value::as_str) {
                    if let Some(body) = value.get(format!("session:{id}")) {
                        rows.push(body);
                    } else {
                        plan.report.invalid_items += 1;
                        plan.report
                            .warnings
                            .push(format!("Missing history body for {id}"));
                    }
                }
            }
        } else if let Some(sessions) = value.get("sessions").and_then(Value::as_array) {
            rows.extend(sessions);
        }
        for row in rows {
            match legacy_history(row, modern) {
                Ok(session) => {
                    let replace = histories
                        .get(&session.id)
                        .is_none_or(|(old, _)| priority > *old);
                    if replace {
                        histories.insert(session.id.clone(), (priority, session));
                    }
                }
                Err(error) => {
                    plan.report.invalid_items += 1;
                    plan.report
                        .warnings
                        .push(format!("{}: {}", path.display(), error.detail));
                }
            }
        }
    }
    plan.history = histories.into_values().map(|(_, s)| s).collect();
    plan.report.settings_changed = plan.settings_changed;
    plan.report.favorites = plan.favorites.len();
    plan.report.recents = plan.recents.len();
    plan.report.tags = plan.tags.iter().map(|(_, tags)| tags.len()).sum();
    plan.report.remote_connections = plan.connections.len();
    plan.report.history_sessions = plan.history.len();
    plan.descriptor = serde_json::to_string(
        &plan
            .sources
            .iter()
            .map(|s| Location::Local(s.path.clone()).stable_key())
            .collect::<Vec<_>>(),
    )?;
    plan.source_revision = serde_json::to_string(
        &plan
            .sources
            .iter()
            .map(|s| (&s.identity, "legacy-v1"))
            .collect::<Vec<_>>(),
    )?;
    plan.report.warnings = plan
        .report
        .warning_details
        .iter()
        .map(|warning| warning.detail.clone())
        .collect();
    Ok(plan)
}

pub fn commit_import(store: &Store, confirmed: ConfirmedImport) -> Result<ImportReport> {
    let plan = confirmed.0;
    for source in &plan.sources {
        crate::fs::verify_identity(&source.path, &source.identity)?;
    }
    store.with_transaction(|tx| {
        let duplicate:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM import_runs WHERE source_descriptor=?1 AND source_revision=?2)",params![plan.descriptor,plan.source_revision],|r|r.get(0))?;
        if duplicate{return Ok(ImportReport{already_imported:true,warnings:vec!["This source revision has already been imported".into()],..Default::default()});}
        if plan.settings_changed {
            plan.settings.validate()?;
            let mut registry_value = plan.settings.values.get("plugins").cloned().unwrap_or_else(|| {
                serde_json::to_value(crate::plugins::PluginRegistry::default())
                    .expect("default plugin registry serializes")
            });
            let mut registry: crate::plugins::PluginRegistry = serde_json::from_value(registry_value.clone())
                .map_err(|error| AppError::new(AppErrorKind::InvalidPath, format!("Invalid plugin registry: {error}")))?;
            if plan.plugin_registry_imported {
                // Keep bundled provenance only for byte-for-byte unchanged packages already
                // installed through the trusted host entry point.
                let trusted_json: String = tx.query_row(
                    "SELECT payload_json FROM plugin_registry WHERE id=1",
                    [],
                    |row| row.get(0),
                )?;
                let trusted: crate::plugins::PluginRegistry = serde_json::from_str(&trusted_json)?;
                registry.bundled.retain(|id| {
                    trusted.bundled.contains(id)
                        && trusted.packages.iter().find(|package| &package.id == id)
                            == registry.packages.iter().find(|package| &package.id == id)
                });
                let object = registry_value.as_object_mut().ok_or_else(|| {
                    AppError::new(AppErrorKind::InvalidPath, "Plugin registry must be an object")
                })?;
                if registry.bundled.is_empty() {
                    object.remove("bundled");
                } else {
                    object.insert("bundled".into(), serde_json::to_value(&registry.bundled)?);
                }
            }
            registry.validate()?;
            let registry_json = serde_json::to_string(&registry_value)?;
            let mut values = plan.settings.values.clone();
            values.remove("plugins");
            if tx.execute("UPDATE settings SET revision=revision+1,payload_json=?1,updated_at_ms=?2 WHERE id=1 AND revision=?3",params![serde_json::to_string(&values)?,now_ms(),plan.expected_settings_revision as i64])?!=1{return Err(AppError::new(AppErrorKind::Conflict,"Settings changed after import preview"));}
            if tx.execute("UPDATE plugin_registry SET payload_json=?1,updated_at_ms=?2 WHERE id=1",params![registry_json,now_ms()])?!=1{return Err(AppError::internal("Plugin registry row is missing"));}
        }
        for location in &plan.favorites{insert_collection(tx,"favorites","",location,None)?;}
        for location in &plan.recents{insert_collection(tx,"recent","",location,None)?;}
        for (location,tags) in &plan.tags {let count:i64=tx.query_row("SELECT count(*) FROM collection_items WHERE collection_kind='tag' AND location_key=?1",[location.stable_key()],|r|r.get(0))?;let mut count=count as usize;for tag in tags {let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM collection_items WHERE collection_kind='tag' AND collection_key=?1 AND location_key=?2)",params![tag,location.stable_key()],|r|r.get(0))?;if !exists && count>=32{return Err(AppError::new(AppErrorKind::ResourceLimit,"Merging these tags would exceed 32 tags; adjust the import"));}insert_collection(tx,"tag",tag,location,None)?;if !exists{count+=1;}}}
        tx.execute("DELETE FROM collection_items WHERE collection_kind='recent' AND location_key NOT IN (SELECT location_key FROM collection_items WHERE collection_kind='recent' ORDER BY position,location_key LIMIT 500)",[])?;
        for connection in &plan.connections {tx.execute("INSERT OR IGNORE INTO remote_connections(id,revision,payload_json,updated_at_ms) VALUES(?1,1,?2,?3)",params![connection.id,serde_json::to_string(connection)?,now_ms()])?;}
        for session in &plan.history{insert_history(tx,session)?;}
        tx.execute("INSERT INTO import_runs(id,source_descriptor,source_revision,completed_at_ms,report_json) VALUES(?1,?2,?3,?4,?5)",params![plan.id,plan.descriptor,plan.source_revision,now_ms(),serde_json::to_string(&plan.report)?])?;Ok(plan.report)
    })
}
fn legacy_location(value: &str, ids: &HashMap<String, String>) -> Result<Location> {
    if let Some(remote) = value.strip_prefix("aether-remote://") {
        let (id, path) = remote.split_once('/').unwrap_or((remote, ""));
        let path = percent_encoding::percent_decode_str(path)
            .decode_utf8()
            .map_err(|_| invalid("Remote path is not UTF-8"))?;
        return Ok(Location::Remote {
            connection: ConnectionId(
                ids.get(id)
                    .cloned()
                    .unwrap_or_else(|| format!("legacy-{id}")),
            ),
            path: format!("/{path}"),
        });
    }
    if value.starts_with("aether://") || value.contains('\0') || !Path::new(value).is_absolute() {
        return Err(invalid(
            "Collection item must refer to a real local or remote item",
        ));
    }
    Ok(Location::Local(value.into()))
}
fn legacy_connection(value: &Value) -> Result<(String, RemoteConnection)> {
    let id = value
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("Connection ID is missing"))?;
    let protocol = match value.get("protocol").and_then(Value::as_str) {
        Some("sftp") => RemoteProtocol::Sftp,
        Some("smb") => RemoteProtocol::Smb,
        Some("ftp") => RemoteProtocol::Ftp,
        Some("webdav-https") => RemoteProtocol::WebDavHttps,
        Some("webdav-http") => RemoteProtocol::WebDavHttp,
        _ => return Err(invalid("Unknown remote protocol")),
    };
    let mut connection = RemoteConnection::new(
        value.get("name").and_then(Value::as_str).unwrap_or(id),
        protocol,
        value.get("host").and_then(Value::as_str).unwrap_or(""),
    );
    connection.id = format!("legacy-{id}");
    connection.port = value
        .get("port")
        .and_then(Value::as_u64)
        .and_then(|port| u16::try_from(port).ok())
        .unwrap_or_else(|| protocol.default_port());
    connection.username = value
        .get("username")
        .and_then(Value::as_str)
        .unwrap_or("")
        .into();
    connection.base_path = value
        .get("basePath")
        .and_then(Value::as_str)
        .unwrap_or("/")
        .into();
    connection.auth_method =
        if value.get("authMethod").and_then(Value::as_str) == Some("private-key") {
            RemoteAuth::PrivateKey
        } else {
            RemoteAuth::Password
        };
    connection.private_key_path = value
        .get("privateKeyPath")
        .and_then(Value::as_str)
        .map(PathBuf::from);
    connection.created_at_ms = value
        .get("createdAt")
        .and_then(Value::as_i64)
        .unwrap_or_else(now_ms)
        .max(0);
    connection.updated_at_ms = now_ms();
    connection.secret_id = None;
    connection.validate()?;
    Ok((id.into(), connection))
}
fn native_connection(value: &Value) -> Result<(String, RemoteConnection)> {
    let mut value = value.clone();
    crate::storage::clear_secret_references(&mut value);
    let mut connection: RemoteConnection = serde_json::from_value(value)?;
    let old = connection.id.clone();
    connection.id = format!("legacy-{old}");
    connection.revision = 0;
    connection.secret_id = None;
    connection.validate()?;
    Ok((old, connection))
}
fn native_location(value: &Value, ids: &HashMap<String, String>) -> Result<Location> {
    let mut location: Location = serde_json::from_value(value.clone())?;
    match &mut location {
        Location::Snapshot(_) => return Err(invalid("Cannot import temporary snapshots")),
        Location::Collection(_) => {
            return Err(invalid("A collection cannot contain another collection"));
        }
        Location::Remote { connection, .. } => {
            connection.0 = ids
                .get(&connection.0)
                .cloned()
                .unwrap_or_else(|| format!("legacy-{}", connection.0));
        }
        Location::Local(path) => {
            if !path.is_absolute() {
                return Err(invalid("Imported local paths must be absolute"));
            }
        }
    }
    Ok(location)
}
fn legacy_history(row: &Value, modern: bool) -> Result<HistorySession> {
    let old_id = row
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("History ID is missing"))?;
    let id = format!("legacy:{old_id}");
    let source = if modern {
        row.get("source")
            .and_then(Value::as_str)
            .filter(|s| matches!(*s, "manual" | "ai"))
            .unwrap_or("manual")
    } else {
        "ai"
    };
    let category = row
        .get("category")
        .and_then(Value::as_str)
        .filter(|s| {
            [
                "rename",
                "create-file",
                "create-folder",
                "copy",
                "move",
                "trash",
                "compress",
                "decompress",
                "batch",
                "other",
            ]
            .contains(s)
        })
        .unwrap_or("other");
    let mut effects = Vec::new();
    if let Some(rows) = row
        .get(if modern { "effects" } else { "ops" })
        .and_then(Value::as_array)
    {
        for (ordinal, legacy) in rows.iter().enumerate() {
            let operation = legacy.get("op").unwrap_or(legacy);
            let action = match operation.get("type").and_then(Value::as_str) {
                Some("rename") => ActionKind::Rename,
                Some("mkdir") => ActionKind::CreateDirectory,
                Some("create_file") => ActionKind::CreateFile,
                Some("move") => ActionKind::Move,
                Some("copy") => ActionKind::Copy,
                Some("trash") => ActionKind::Trash,
                Some("compress") => ActionKind::Compress,
                _ => continue,
            };
            let source = operation
                .get("path")
                .and_then(Value::as_str)
                .map(PathBuf::from);
            let destination = match action {
                ActionKind::Rename => source
                    .as_ref()
                    .and_then(|p| p.parent())
                    .zip(operation.get("newName").and_then(Value::as_str))
                    .map(|(p, n)| p.join(n)),
                ActionKind::CreateDirectory | ActionKind::CreateFile => operation
                    .get("parentDir")
                    .and_then(Value::as_str)
                    .zip(operation.get("name").and_then(Value::as_str))
                    .map(|(p, n)| Path::new(p).join(n)),
                ActionKind::Move | ActionKind::Copy => operation
                    .get("targetDir")
                    .and_then(Value::as_str)
                    .zip(source.as_ref().and_then(|p| p.file_name()))
                    .map(|(p, n)| Path::new(p).join(n)),
                _ => None,
            };
            let outcome = match legacy.get("status").and_then(Value::as_str) {
                Some("ok") => match action {
                    ActionKind::Rename => ItemOutcome::Renamed,
                    ActionKind::Move => ItemOutcome::Moved,
                    ActionKind::Copy => ItemOutcome::Copied,
                    ActionKind::Trash => ItemOutcome::Trashed,
                    _ => ItemOutcome::Created,
                },
                Some("skipped") => ItemOutcome::SkippedConflict,
                _ => ItemOutcome::Failed,
            };
            effects.push(OperationEffect {
                operation_id: id.clone(),
                item_id: ordinal.to_string(),
                action,
                source,
                requested_destination: destination,
                actual_destination: None,
                source_before: None,
                source_after: None,
                destination_before: None,
                destination_after: None,
                source_parent_identity: None,
                destination_parent_identity: None,
                outcome,
                source_retained: false,
                overwritten: false,
                error: None,
                undo: UndoEligibility::Unavailable(
                    "Legacy history has no verified object identities or actual destinations"
                        .into(),
                ),
                undo_state: UndoState::Unavailable,
                outputs: Vec::new(),
                warnings: Vec::new(),
                undo_completed: Vec::new(),
                undo_pending: None,
            });
        }
    }
    let mut details = row.clone();
    crate::settings::strip_secrets(&mut details, &mut Vec::new());
    if let Some(map) = details.as_object_mut() {
        map.insert("canUndo".into(), json!(false));
        map.insert("canRollback".into(), json!(false));
    }
    Ok(HistorySession {
        id,
        title: row
            .get("title")
            .or_else(|| row.get("summary"))
            .and_then(Value::as_str)
            .unwrap_or("Imported operation")
            .into(),
        summary: row
            .get("summary")
            .or_else(|| row.get("instruction"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .into(),
        source: source.into(),
        category: category.into(),
        status: row
            .get("status")
            .and_then(Value::as_str)
            .filter(|s| {
                [
                    "success",
                    "partial",
                    "failed",
                    "cancelled",
                    "undone",
                    "undo_partial",
                    "undo_failed",
                ]
                .contains(s)
            })
            .unwrap_or("success")
            .into(),
        origin: "LegacyImport".into(),
        timestamp_ms: row
            .get("timestamp")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(0),
        revision: 1,
        can_undo: false,
        effects,
        legacy_details: Some(details),
        plugin_provenance: None,
    })
}
fn invalid(detail: &str) -> AppError {
    AppError::new(AppErrorKind::InvalidPath, detail)
}

/// The caller obtains this path from a user-confirmed Save dialog, including replacement consent.
pub fn write_export<A: crate::platform::AtomicFs>(
    store: &Store,
    path: &Path,
    atomic: &A,
    trash: &dyn crate::platform::TrashService,
    context: &OperationContext,
) -> Result<OperationResult> {
    let parent = path
        .parent()
        .ok_or_else(|| invalid("Export needs a parent directory"))?;
    let name = path
        .file_name()
        .ok_or_else(|| invalid("Export needs a filename"))?;
    let contents = serde_json::to_vec_pretty(&store.export_public()?)?;
    let plan = crate::operations::prepare_operation(
        crate::operations::FileOperation::CreateFile {
            parent: parent.into(),
            name: name.into(),
            contents,
        },
        ConflictStrategy::Replace,
    )?
    .confirm();
    Ok(crate::operations::execute_operation(
        &plan, atomic, trash, context,
    ))
}
