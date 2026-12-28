//! 选区能力和结果流的边界；插件永远拿不到路径或文件句柄。
use std::{
    collections::HashSet,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use aether_core::{
    AppError, AppErrorKind, FileEntry, FileKind, Location, ObjectIdentity, OperationContext,
    Result,
    history::PluginProvenance,
    plans::{RenameInputs, RenameReview},
};
use aether_plugin_protocol::ipc::{
    CommandInput, FileReadResult, HostRequest, MAX_FILE_CHUNK_BYTES, PluginErrorCode, PluginEvent,
    SelectedFile, TableColumn, TableRow, TableUpdate,
};

use crate::{PluginProcess, PluginProcessError};

pub const MAX_RESULT_ROWS: usize = 10_000;
pub const MAX_RESULT_BYTES: usize = 16 * 1024 * 1024;
pub use aether_plugin_protocol::selection::MAX_SELECTED_FILES;

pub struct FileGrant {
    path: PathBuf,
    pub(crate) can_rename: bool,
    identity: ObjectIdentity,
    selected: SelectedFile,
    file: Option<File>,
}

impl FileGrant {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// 仅检查当前选区快照，不生成令牌、打开文件或授予读取权限。
    pub fn check_entry<'a>(
        entry: &'a FileEntry,
        location: &Location,
    ) -> Result<&'a ObjectIdentity> {
        if !matches!(location, Location::Local(_))
            || entry.kind != FileKind::File
            || entry.is_symlink
        {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Plugins can read selected local regular files only; folders, links and remote files are not supported",
            ));
        }
        entry.identity.as_ref().ok_or_else(|| {
            AppError::new(
                AppErrorKind::SourceChanged,
                "Selected file has no stable identity; refresh the folder",
            )
        })
    }

    pub fn from_entry(entry: &FileEntry, location: &Location) -> Result<Self> {
        let identity = Self::check_entry(entry, location)?.clone();
        Ok(Self {
            path: entry.path.clone(),
            can_rename: entry.capabilities.rename
                && entry.path.file_name().and_then(|n| n.to_str()) == Some(&entry.display_name),
            identity,
            selected: SelectedFile {
                file_token: uuid::Uuid::new_v4().to_string(),
                display_name: entry.display_name.clone(),
                size: entry.size_bytes,
            },
            file: None,
        })
    }

    pub fn selected(&self) -> SelectedFile {
        self.selected.clone()
    }

    pub fn read(&mut self, offset: u64, max_bytes: u32) -> Result<FileReadResult> {
        if max_bytes == 0 || max_bytes > MAX_FILE_CHUNK_BYTES || offset > self.identity.size_bytes {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "Invalid selected-file read range",
            ));
        }
        aether_core::fs::verify_identity(&self.path, &self.identity)?;
        if self.file.is_none() {
            let file =
                File::open(&self.path).map_err(|error| AppError::from_io(&error, &self.path))?;
            if ObjectIdentity::from_file(&file)? != self.identity {
                return Err(AppError::new(
                    AppErrorKind::SourceChanged,
                    "Selected file was replaced before opening",
                ));
            }
            self.file = Some(file);
        }
        let Some(file) = self.file.as_mut() else {
            return Err(AppError::internal(
                "Selected-file grant was not opened after identity verification",
            ));
        };
        if ObjectIdentity::from_file(file)? != self.identity {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Selected file changed while reading",
            ));
        }
        file.seek(SeekFrom::Start(offset))
            .map_err(|error| AppError::from_io(&error, &self.path))?;
        let mut bytes = vec![0; max_bytes as usize];
        let count = file
            .read(&mut bytes)
            .map_err(|error| AppError::from_io(&error, &self.path))?;
        bytes.truncate(count);
        if ObjectIdentity::from_file(file)? != self.identity {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Selected file changed while reading",
            ));
        }
        aether_core::fs::verify_identity(&self.path, &self.identity)?;
        let end_of_file = offset + count as u64 >= self.identity.size_bytes;
        if end_of_file {
            self.file = None;
        }
        Ok(FileReadResult { bytes, end_of_file })
    }
}

#[derive(Default)]
pub struct ResultTable {
    pub title: String,
    pub columns: Vec<TableColumn>,
    pub rows: Vec<TableRow>,
    pub complete: bool,
    bytes: usize,
    ids: HashSet<String>,
}

impl ResultTable {
    pub fn push(&mut self, update: TableUpdate) -> Result<()> {
        if self.complete
            || update.offset != self.rows.len() as u64
            || (!self.columns.is_empty()
                && (self.columns != update.columns || self.title != update.title))
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Invalid table stream offset or columns",
            ));
        }
        let bytes = update
            .rows
            .iter()
            .map(|row| row.id.len() + row.cells.iter().map(String::len).sum::<usize>())
            .sum::<usize>();
        if self.rows.len() + update.rows.len() > MAX_RESULT_ROWS
            || self.bytes + bytes > MAX_RESULT_BYTES
        {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "Plugin result exceeds 10000 rows or 16 MiB",
            ));
        }
        if update
            .rows
            .iter()
            .any(|row| row.cells.len() != update.columns.len() || !self.ids.insert(row.id.clone()))
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Plugin table contains duplicate rows or invalid cells",
            ));
        }
        self.bytes += bytes;
        self.title = update.title;
        self.columns = update.columns;
        self.rows.extend(update.rows);
        self.complete = update.complete;
        Ok(())
    }

    pub fn finish(self) -> Result<TableUpdate> {
        if !self.complete || self.columns.is_empty() {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Plugin completed without a complete result table",
            ));
        }
        let table = TableUpdate {
            title: self.title,
            columns: self.columns,
            rows: self.rows,
            offset: 0,
            complete: true,
        };
        let result = aether_core::transfer::PluginTaskResult {
            state: aether_core::TaskState::Succeeded,
            table: Some(table),
            error: None,
        };
        result.validate()?;
        Ok(result.table.expect("complete table"))
    }
}

pub enum CommandOutput {
    Table(TableUpdate),
    Rename(Box<RenameReview>),
}

impl CommandOutput {
    pub(crate) fn into_table(self) -> Result<TableUpdate> {
        match self {
            Self::Table(table) => Ok(table),
            Self::Rename(_) => Err(AppError::new(
                AppErrorKind::Unsupported,
                "Rename proposals require native review",
            )),
        }
    }
}

pub struct Invocation {
    pub helper: PathBuf,
    pub component: PathBuf,
    pub plugin_id: String,
    pub api_version: String,
    pub handler: String,
    pub pane_id: String,
    pub generation: u64,
    pub files: Vec<FileGrant>,
    pub read_allowed: bool,
    pub(crate) registry_revision: u64,
    pub(crate) rename: Option<(PluginProvenance, u64)>,
    pub(crate) authorization: crate::authorization::ExecutionAuthorization,
}

impl Invocation {
    /// 核对界面展示时的注册表与本次解析所用的快照，避免把旧点击交给新提供方。
    pub fn require_revision(&self, displayed: u64) -> Result<()> {
        if self.registry_revision != displayed {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Plugin configuration changed. Reopen the command and try again.",
            ));
        }
        Ok(())
    }

    pub fn require_workbench_revision(&self, displayed: u64) -> Result<()> {
        if self
            .rename
            .as_ref()
            .is_some_and(|(_, revision)| *revision != displayed)
        {
            return Err(AppError::new(
                AppErrorKind::SourceChanged,
                "Workbench changed before rename",
            )
            .with_code("plugins.rename_review_expired"));
        }
        Ok(())
    }

    pub fn run(
        self,
        context: &OperationContext,
        authorized: impl Fn() -> Result<bool>,
    ) -> Result<TableUpdate> {
        self.execute(context, authorized)?.into_table()
    }

    /// 在任务专属工作线程上运行；返回前所有 broker 句柄和 helper 均已回收。
    pub(crate) fn execute(
        mut self,
        context: &OperationContext,
        authorized: impl Fn() -> Result<bool>,
    ) -> Result<CommandOutput> {
        if self.files.is_empty() || self.files.len() > MAX_SELECTED_FILES {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "Select between 1 and 1024 local regular files",
            ));
        }
        let check = || {
            context.cancel.check()?;
            if !authorized()? {
                return Err(permission_denied());
            }
            Ok(())
        };
        check()?;
        let approved = if self.rename.is_some() {
            Some(RenameInputs::capture(
                &self
                    .files
                    .iter()
                    .map(|f| (f.path.clone(), f.identity.clone()))
                    .collect::<Vec<_>>(),
            )?)
        } else {
            None
        };
        let instance = uuid::Uuid::new_v4().to_string();
        let mut process = PluginProcess::start_api(
            &self.helper,
            &self.component,
            &self.plugin_id,
            &instance,
            1,
            &self.api_version,
        )
        .map_err(process_error)?;
        let startup_deadline = Instant::now() + Duration::from_secs(30);
        loop {
            check()?;
            if Instant::now() >= startup_deadline {
                return Err(process_error(PluginProcessError::Timeout));
            }
            match process.receive_event(Duration::from_millis(50)) {
                Ok(PluginEvent::Ready) => break,
                Ok(event) => return Err(process_error(PluginProcessError::StartupEvent(event))),
                Err(PluginProcessError::Timeout) => continue,
                Err(error) => return Err(process_error(error)),
            }
        }
        check()?;
        process
            .send(HostRequest::InvokeCommand {
                request_id: 1,
                handler: self.handler,
                input: CommandInput {
                    pane_id: self.pane_id,
                    request_generation: self.generation,
                    selected_files: self.files.iter().map(FileGrant::selected).collect(),
                },
            })
            .map_err(process_error)?;
        let deadline = Instant::now() + Duration::from_secs(120);
        let mut table = ResultTable::default();
        let mut pending = None;
        loop {
            check()?;
            if Instant::now() > deadline {
                return Err(AppError::new(
                    AppErrorKind::ResourceLimit,
                    "Plugin invocation exceeded 120 seconds",
                ));
            }
            let event = match process.receive_event(Duration::from_millis(50)) {
                Ok(event) => event,
                Err(PluginProcessError::Timeout) => continue,
                Err(error) => return Err(process_error(error)),
            };
            check()?;
            match event {
                PluginEvent::ReadSelectedFile {
                    request_id: 1,
                    file_token,
                    offset,
                    max_bytes,
                } => {
                    if !self.read_allowed || approved.is_some() {
                        return Err(permission_denied());
                    }
                    let result = self
                        .files
                        .iter_mut()
                        .find(|file| file.selected.file_token == file_token)
                        .ok_or_else(permission_denied)
                        .and_then(|file| file.read(offset, max_bytes));
                    check()?;
                    let response = match result {
                        Ok(result) => HostRequest::FileReadResult {
                            request_id: 1,
                            result,
                        },
                        Err(error) => HostRequest::FileReadError {
                            request_id: 1,
                            code: error_code(&error),
                            message: error.detail,
                        },
                    };
                    process.send(response).map_err(process_error)?;
                }
                PluginEvent::Progress {
                    request_id: 1,
                    phase,
                    completed,
                    total,
                } => context.report(aether_core::Progress {
                    bytes_completed: completed,
                    bytes_total: total,
                    phase,
                    ..Default::default()
                }),
                PluginEvent::TableUpdate(update) if approved.is_none() => table.push(update)?,
                PluginEvent::RenameProposals {
                    request_id: 1,
                    changes,
                } if approved.is_some() && pending.is_none() => {
                    pending = Some(changes);
                }
                PluginEvent::Completed { request_id: 1 } => {
                    let shutdown = process.shutdown(Duration::from_secs(2));
                    check()?;
                    shutdown.map_err(process_error)?;
                    if let (Some(inputs), Some((provider, workbench_revision))) =
                        (approved, self.rename)
                    {
                        let changes = pending.ok_or_else(|| {
                            AppError::new(AppErrorKind::Conflict, "Missing rename candidates")
                        })?;
                        let changes = changes
                            .into_iter()
                            .map(|change| {
                                let index = self
                                    .files
                                    .iter()
                                    .position(|f| f.selected.file_token == change.file_token)
                                    .ok_or_else(permission_denied)?;
                                Ok((index, change.new_name))
                            })
                            .collect::<Result<Vec<_>>>()?;
                        let plan = inputs.propose(changes, provider)?;
                        check()?;
                        return Ok(CommandOutput::Rename(Box::new(RenameReview {
                            plan,
                            requested: self.authorization.requested,
                            registry_revision: self.registry_revision,
                            workbench_revision,
                        })));
                    }
                    return table.finish().map(CommandOutput::Table);
                }
                PluginEvent::Failed {
                    request_id: 1,
                    code,
                    message,
                } => {
                    if approved.is_some() && code == PluginErrorCode::Failed {
                        return Err(AppError::new(AppErrorKind::InvalidPath, message)
                            .with_code("plugins.rename_no_suggestion"));
                    }
                    return Err(AppError::new(
                        match code {
                            PluginErrorCode::Cancelled => AppErrorKind::Cancelled,
                            PluginErrorCode::PermissionDenied => AppErrorKind::PermissionDenied,
                            PluginErrorCode::FileChanged => AppErrorKind::SourceChanged,
                            PluginErrorCode::FileUnavailable => AppErrorKind::NotFound,
                            PluginErrorCode::ResourceLimit => AppErrorKind::ResourceLimit,
                            PluginErrorCode::Failed => AppErrorKind::Internal,
                        },
                        message,
                    ));
                }
                _ => {
                    return Err(AppError::new(
                        AppErrorKind::Conflict,
                        "Plugin sent an event outside its invocation",
                    ));
                }
            }
        }
    }
}

fn permission_denied() -> AppError {
    AppError::new(
        AppErrorKind::PermissionDenied,
        "Plugin permission was denied or revoked",
    )
}
pub(crate) fn process_error(error: PluginProcessError) -> AppError {
    AppError::new(AppErrorKind::Internal, format!("Plugin host: {error}"))
}
pub(crate) fn error_code(error: &AppError) -> PluginErrorCode {
    match error.kind {
        AppErrorKind::SourceChanged => PluginErrorCode::FileChanged,
        AppErrorKind::PermissionDenied => PluginErrorCode::PermissionDenied,
        AppErrorKind::ResourceLimit => PluginErrorCode::ResourceLimit,
        AppErrorKind::Cancelled => PluginErrorCode::Cancelled,
        _ => PluginErrorCode::FileUnavailable,
    }
}

pub fn helper_next_to(executable: &Path) -> PathBuf {
    executable.with_file_name(if cfg!(windows) {
        "aether-plugin-host.exe"
    } else {
        "aether-plugin-host"
    })
}
