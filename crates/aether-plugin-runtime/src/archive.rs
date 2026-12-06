//! 归档仍是 Core 文件事务；这里只把有界流桥接到受监督的 Wasm helper。
use crate::{
    PluginProcess, PluginProcessError,
    authorization::{ExecutionAuthorization, RunningTask},
    installation::{PluginService, Running},
    invocation::{error_code, process_error},
};
use aether_core::{
    AppError, AppErrorKind, OperationContext, Result,
    history::PluginProvenance,
    operations::{ArchiveEncoder, ArchiveIo},
    plugins::ContributionBinding,
};
use aether_plugin_protocol::{
    ZIP_ARCHIVE_SLOT,
    ipc::{ArchiveReply, HostRequest, PluginErrorCode, PluginEvent},
};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub struct RuntimeArchiveEncoder {
    service: Arc<PluginService>,
    authorization: ExecutionAuthorization,
    revision: u64,
    api_version: String,
    handler: String,
    provenance: PluginProvenance,
    session: Mutex<Option<aether_core::CancelToken>>,
}

impl PluginService {
    /// 在显示压缩确认时冻结身份；排队期间的 Registry 变化要求重新审阅。
    pub fn archive_encoder(self: &Arc<Self>) -> Result<RuntimeArchiveEncoder> {
        let registry = self.store.load_code_plugins()?;
        let actual = registry.resolve_zip_provider()?;
        if !self.helper_available() {
            return Err(AppError::new(
                AppErrorKind::NotFound,
                "Plugin helper is missing. Reinstall the complete application package",
            ));
        }
        let authorization =
            ExecutionAuthorization::capture(&registry, actual.contribution.clone())?;
        Ok(RuntimeArchiveEncoder {
            service: self.clone(),
            authorization,
            revision: registry.revision,
            api_version: actual.plugin.manifest.api_version.clone(),
            handler: actual.handler.into(),
            provenance: PluginProvenance {
                plugin_id: actual.plugin.manifest.id.clone(),
                contribution_id: actual.contribution.contribution_id,
                version: actual.plugin.manifest.version.clone(),
                package_hash: actual.package_hash.into(),
                slot: ZIP_ARCHIVE_SLOT.into(),
            },
            session: Mutex::new(None),
        })
    }
}

impl RuntimeArchiveEncoder {
    pub fn binding(&self) -> &ContributionBinding {
        &self.authorization.effective
    }
    pub fn provenance(&self) -> &PluginProvenance {
        &self.provenance
    }

    fn check(&self, context: &OperationContext) -> Result<()> {
        context.cancel.check()?;
        self.check_authorization()
    }

    fn reserve(&self, context: &OperationContext) -> Result<()> {
        let _update = self
            .service
            .updates
            .lock()
            .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
        context.cancel.check()?;
        let registry = self.service.store.load_code_plugins()?;
        if registry.revision != self.revision || !self.authorization.valid(&registry) {
            return Err(revoked());
        }
        let actual = registry.resolve_zip_provider()?;
        self.service
            .verify(actual.package_hash, &actual.plugin.manifest)?;
        let mut session = self
            .session
            .lock()
            .map_err(|_| AppError::internal("Archive session lock poisoned"))?;
        let mut running = self
            .service
            .running
            .lock()
            .map_err(|_| AppError::internal("Plugin running registry poisoned"))?;
        let id = &self.provenance.plugin_id;
        if running.contains_key(id) {
            return Err(AppError::new(
                AppErrorKind::Busy,
                "This plugin is already running a task",
            ));
        }
        running.insert(
            id.clone(),
            RunningTask {
                authorization: self.authorization.clone(),
                cancel: context.cancel.clone(),
            },
        );
        *session = Some(context.cancel.clone());
        Ok(())
    }
}

impl ArchiveEncoder for RuntimeArchiveEncoder {
    fn begin_execution(&self, context: &OperationContext) -> Result<()> {
        self.reserve(context)
    }

    fn encode(&self, io: &mut dyn ArchiveIo, context: &OperationContext) -> Result<()> {
        if self
            .session
            .lock()
            .map_err(|_| AppError::internal("Archive session lock poisoned"))?
            .is_none()
        {
            return Err(AppError::new(
                AppErrorKind::Conflict,
                "Archive execution has not started",
            ));
        }
        self.check(context)?;
        let instance = uuid::Uuid::new_v4().to_string();
        let mut process = PluginProcess::start_api(
            &self.service.helper,
            &self.service.component(&self.provenance.package_hash),
            &self.provenance.plugin_id,
            &instance,
            1,
            &self.api_version,
        )
        .map_err(process_error)?;
        let startup = Instant::now() + Duration::from_secs(30);
        loop {
            self.check(context)?;
            if Instant::now() >= startup {
                return Err(process_error(PluginProcessError::Timeout));
            }
            match process.receive_event(Duration::from_millis(50)) {
                Ok(PluginEvent::Ready) => break,
                Ok(event) => return Err(process_error(PluginProcessError::StartupEvent(event))),
                Err(PluginProcessError::Timeout) => continue,
                Err(error) => return Err(process_error(error)),
            }
        }
        self.check(context)?;
        process
            .send(HostRequest::InvokeArchive {
                request_id: 1,
                handler: self.handler.clone(),
                output_token: io.output_token().into(),
            })
            .map_err(process_error)?;
        let deadline = Instant::now() + Duration::from_secs(30 * 60);
        loop {
            self.check(context)?;
            if Instant::now() >= deadline {
                return Err(AppError::new(
                    AppErrorKind::ResourceLimit,
                    "Archive plugin exceeded 30 minutes",
                ));
            }
            let event = match process.receive_event(Duration::from_millis(50)) {
                Ok(event) => event,
                Err(PluginProcessError::Timeout) => continue,
                Err(error) => return Err(process_error(error)),
            };
            self.check(context)?;
            let reply = match event {
                PluginEvent::ArchiveNextEntry { request_id: 1 } => {
                    io.next_entry().map(|entry| ArchiveReply::Entry { entry })
                }
                PluginEvent::ArchiveReadEntry {
                    request_id: 1,
                    entry_token,
                    offset,
                    max_bytes,
                } => io
                    .read_entry(&entry_token, offset, max_bytes)
                    .map(|chunk| ArchiveReply::Read { chunk }),
                PluginEvent::ArchiveFinishEntry {
                    request_id: 1,
                    entry_token,
                } => io
                    .finish_entry(&entry_token)
                    .map(|()| ArchiveReply::Finished),
                PluginEvent::ArchiveAppend {
                    request_id: 1,
                    output_token,
                    offset,
                    bytes,
                } => io
                    .append_output(&output_token, offset, &bytes)
                    .map(|offset| ArchiveReply::OutputAck { offset }),
                PluginEvent::Progress {
                    request_id: 1,
                    phase,
                    completed,
                    total,
                } => {
                    context.report(aether_core::Progress {
                        phase,
                        bytes_completed: completed,
                        bytes_total: total,
                        ..Default::default()
                    });
                    continue;
                }
                PluginEvent::Completed { request_id: 1 } => {
                    process
                        .shutdown(Duration::from_secs(2))
                        .map_err(process_error)?;
                    return self.check(context);
                }
                PluginEvent::Failed {
                    request_id: 1,
                    code,
                    message,
                } => return Err(guest_error(code, message)),
                _ => {
                    return Err(AppError::new(
                        AppErrorKind::Conflict,
                        "Unexpected event in archive invocation",
                    ));
                }
            };
            self.check(context)?;
            let response = match reply {
                Ok(reply) => HostRequest::ArchiveReply {
                    request_id: 1,
                    reply,
                },
                Err(error) => {
                    process
                        .send(HostRequest::ArchiveError {
                            request_id: 1,
                            code: error_code(&error),
                            message: error.detail.clone(),
                        })
                        .map_err(process_error)?;
                    return Err(error);
                }
            };
            process.send(response).map_err(process_error)?;
        }
    }

    fn check_authorization(&self) -> Result<()> {
        if let Some(cancel) = self
            .session
            .lock()
            .map_err(|_| AppError::internal("Archive session lock poisoned"))?
            .as_ref()
        {
            cancel.check()?;
        }
        let registry = self.service.store.load_code_plugins()?;
        if self.authorization.valid(&registry) {
            Ok(())
        } else {
            Err(revoked())
        }
    }

    fn commit_authorized(&self, commit: &mut dyn FnMut() -> Result<()>) -> Result<()> {
        self.service
            .store
            .with_zip_provider_authorized(self.binding(), commit)
    }

    fn provenance(&self) -> Option<PluginProvenance> {
        Some(self.provenance.clone())
    }

    fn finish_execution(&self) {
        let active = self
            .session
            .lock()
            .ok()
            .and_then(|mut session| session.take())
            .is_some();
        if active {
            drop(Running(&self.service, self.provenance.plugin_id.clone()));
        }
    }
}

impl Drop for RuntimeArchiveEncoder {
    fn drop(&mut self) {
        self.finish_execution();
    }
}

fn revoked() -> AppError {
    AppError::new(
        AppErrorKind::PermissionDenied,
        "Archive provider changed or permission was revoked; review the archive operation again",
    )
    .with_code("archive.provider_revoked")
}

fn guest_error(code: PluginErrorCode, message: String) -> AppError {
    let kind = match code {
        PluginErrorCode::Cancelled => AppErrorKind::Cancelled,
        PluginErrorCode::PermissionDenied => AppErrorKind::PermissionDenied,
        PluginErrorCode::FileChanged => AppErrorKind::SourceChanged,
        PluginErrorCode::FileUnavailable => AppErrorKind::NotFound,
        PluginErrorCode::ResourceLimit => AppErrorKind::ResourceLimit,
        PluginErrorCode::Failed => AppErrorKind::Internal,
    };
    AppError::new(kind, message)
}
