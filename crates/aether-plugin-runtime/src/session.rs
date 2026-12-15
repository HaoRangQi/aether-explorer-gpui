//! 纯计算服务共享启动、序号、截止和撤销逻辑。注册表只持有弱引用。
use crate::{PluginProcess, PluginProcessError, installation::PluginService};
use aether_core::{AppError, CancelToken, Result, plugins::CodePluginRegistry};
use aether_plugin_protocol::ipc::{HostRequest, PluginEvent};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub(crate) struct Session {
    hash: String,
    revoked: CancelToken,
    process: Mutex<Option<PluginProcess>>,
}

fn receive(
    process: &mut PluginProcess,
    deadline: Instant,
    cancelled: impl Fn() -> bool,
) -> Result<PluginEvent> {
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() || cancelled() {
            return Err(AppError::internal("Component request expired or cancelled"));
        }
        match process.receive_event(remaining.min(Duration::from_millis(10))) {
            Err(PluginProcessError::Timeout) => continue,
            Err(error) => return Err(AppError::internal(error.to_string())),
            Ok(event) => return Ok(event),
        }
    }
}

impl PluginService {
    pub(crate) fn open_session(
        &self,
        hash: &str,
        api: &str,
        deadline: Instant,
        cancelled: impl Fn() -> bool,
    ) -> Result<Arc<Session>> {
        let session = Arc::new(Session {
            hash: hash.into(),
            revoked: CancelToken::new(),
            process: Mutex::default(),
        });
        let manifest = {
            let _update = self
                .updates
                .lock()
                .map_err(|_| AppError::internal("Plugin update lock poisoned"))?;
            let manifest = self
                .store
                .load_code_plugins()?
                .installed
                .into_iter()
                .find(|p| p.enabled && p.package_hash == hash && p.manifest.api_version == api)
                .ok_or_else(|| AppError::internal("Component service is not enabled"))?
                .manifest;
            let mut sessions = self
                .sessions
                .lock()
                .map_err(|_| AppError::internal("Component registry unavailable"))?;
            sessions.retain(|s| s.strong_count() > 0);
            sessions.push(Arc::downgrade(&session));
            manifest
        };
        let stopped =
            || cancelled() || session.revoked.is_cancelled() || Instant::now() >= deadline;
        self.verify(hash, &manifest)?;
        if stopped() {
            return Err(AppError::internal("Component startup cancelled"));
        }
        let mut process = PluginProcess::start_api(
            &self.helper,
            &self.component(hash),
            &manifest.id,
            &uuid::Uuid::new_v4().to_string(),
            1,
            &manifest.api_version,
        )
        .map_err(|e| AppError::internal(e.to_string()))?;
        if receive(&mut process, deadline, stopped)? != PluginEvent::Ready {
            return Err(AppError::internal("Component failed to activate"));
        }
        let mut slot = session
            .process
            .lock()
            .map_err(|_| AppError::internal("Component unavailable"))?;
        if stopped() {
            return Err(AppError::internal("Component startup cancelled"));
        }
        *slot = Some(process);
        drop(slot);
        Ok(session)
    }

    pub(crate) fn revoke_sessions(&self, registry: &CodePluginRegistry) {
        self.sessions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|s| {
                let Some(session) = s.upgrade() else {
                    return false;
                };
                if registry
                    .installed
                    .iter()
                    .any(|p| p.enabled && p.package_hash == session.hash)
                {
                    return true;
                }
                session.revoked.cancel();
                if let Ok(mut slot) = session.process.try_lock() {
                    slot.take();
                }
                false
            });
    }
}

impl Session {
    pub(crate) fn revoked(&self) -> bool {
        self.revoked.is_cancelled()
    }

    pub(crate) fn request<T>(
        &self,
        request: impl FnOnce(u64) -> HostRequest,
        decode: impl FnOnce(u64, PluginEvent) -> Option<T>,
        deadline: Instant,
        cancelled: impl Fn() -> bool,
    ) -> Result<T> {
        let mut slot = self
            .process
            .try_lock()
            .map_err(|_| AppError::internal("Component busy"))?;
        if self.revoked.is_cancelled() || cancelled() || Instant::now() >= deadline {
            return Err(AppError::internal("Component request invalid or expired"));
        }
        let mut process = slot
            .take()
            .ok_or_else(|| AppError::internal("Component unavailable"))?;
        let request_id = process.outgoing_sequence;
        // 窗口布局变化时排空已发送的单次响应，保持下一代序号连续。撤销权限立即终止。
        let event = process
            .send(request(request_id))
            .map_err(|e| AppError::internal(e.to_string()))
            .and_then(|_| receive(&mut process, deadline, || self.revoked.is_cancelled()));
        if let Some(values) = event.ok().and_then(|e| decode(request_id, e))
            && !self.revoked.is_cancelled()
        {
            *slot = Some(process);
            if !cancelled() && Instant::now() < deadline {
                return Ok(values);
            }
        } else {
            self.revoked.cancel();
        }
        Err(AppError::internal("Stale or invalid component response"))
    }
}
