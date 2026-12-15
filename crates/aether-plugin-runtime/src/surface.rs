//! 一个窗口持有一个几何会话。注册表只持有弱引用，更新包时撤销旧实例。
use crate::{PluginProcess, PluginProcessError, installation::PluginService};
use aether_core::{AppError, CancelToken, Result, plugins::CodePluginRegistry};
use aether_plugin_protocol::ipc::{HostRequest, PluginEvent, SurfaceSpec};
use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub struct SurfaceSession {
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
            return Err(AppError::internal("Surface request expired or cancelled"));
        }
        match process.receive_event(remaining.min(Duration::from_millis(10))) {
            Err(PluginProcessError::Timeout) => continue,
            Err(error) => return Err(AppError::internal(error.to_string())),
            Ok(event) => return Ok(event),
        }
    }
}

impl PluginService {
    pub fn open_surface(
        &self,
        hash: &str,
        cancelled: impl Fn() -> bool,
    ) -> Result<Arc<SurfaceSession>> {
        let deadline = Instant::now() + Duration::from_secs(30);
        let session = Arc::new(SurfaceSession {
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
                .find(|p| {
                    p.enabled
                        && p.package_hash == hash
                        && p.manifest.contributes.surface_field.is_some()
                })
                .ok_or_else(|| AppError::internal("Surface service is not enabled"))?
                .manifest;
            let mut sessions = self
                .surfaces
                .lock()
                .map_err(|_| AppError::internal("Surface registry unavailable"))?;
            sessions.retain(|s| s.strong_count() > 0);
            sessions.push(Arc::downgrade(&session));
            manifest
        };
        let stopped = || cancelled() || session.revoked.is_cancelled();
        self.verify(hash, &manifest)?;
        if stopped() {
            return Err(AppError::internal("Surface startup cancelled"));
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
        if receive(&mut process, deadline, stopped)? != PluginEvent::Ready || stopped() {
            return Err(AppError::internal("Surface service failed to activate"));
        }
        *session.process.lock().unwrap() = Some(process);
        Ok(session)
    }

    pub(crate) fn revoke_surfaces(&self, registry: &CodePluginRegistry) {
        self.surfaces.lock().unwrap().retain(|s| {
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

impl SurfaceSession {
    pub fn field(
        &self,
        spec: SurfaceSpec,
        deadline: Instant,
        cancelled: impl Fn() -> bool,
    ) -> Result<Vec<i16>> {
        let mut slot = self
            .process
            .try_lock()
            .map_err(|_| AppError::internal("Surface service busy"))?;
        if self.revoked.is_cancelled() || cancelled() || Instant::now() >= deadline || !spec.valid()
        {
            return Err(AppError::internal("Surface request invalid or expired"));
        }
        let mut process = slot
            .take()
            .ok_or_else(|| AppError::internal("Surface service unavailable"))?;
        let request_id = process.outgoing_sequence;
        process
            .send(HostRequest::InvokeSurface { request_id, spec })
            .map_err(|e| AppError::internal(e.to_string()))?;
        // 窗口布局变化时排空已发送的单次响应，保持下一代序号连续。撤销权限立即终止。
        let event = receive(&mut process, deadline, || self.revoked.is_cancelled())?;
        if let PluginEvent::Surface {
            request_id: id,
            values,
        } = event
            && id == request_id
            && !self.revoked.is_cancelled()
        {
            *slot = Some(process);
            if !cancelled() && Instant::now() < deadline {
                return Ok(values);
            }
        }
        Err(AppError::internal("Stale or invalid surface response"))
    }
}
