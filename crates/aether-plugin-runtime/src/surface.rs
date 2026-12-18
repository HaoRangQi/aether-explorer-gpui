use crate::{installation::PluginService, session::Session};
use aether_core::{AppError, Result};
use aether_plugin_protocol::{
    SURFACE_PLUGIN_API_VERSION,
    ipc::{HostRequest, PluginEvent, SurfaceSpec},
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

pub struct SurfaceSession(Arc<Session>);

impl PluginService {
    pub fn open_surface(
        &self,
        hash: &str,
        cancelled: impl Fn() -> bool,
    ) -> Result<Arc<SurfaceSession>> {
        let session = self.open_session(
            hash,
            SURFACE_PLUGIN_API_VERSION,
            Instant::now() + Duration::from_secs(30),
            cancelled,
        )?;
        Ok(Arc::new(SurfaceSession(session)))
    }
}

impl SurfaceSession {
    pub fn unavailable(&self) -> bool {
        self.0.revoked()
    }

    pub fn field(
        &self,
        spec: SurfaceSpec,
        deadline: Instant,
        cancelled: impl Fn() -> bool,
    ) -> Result<Vec<i16>> {
        if !spec.valid() {
            return Err(AppError::internal("Invalid surface geometry"));
        }
        self.0.request(
            |request_id| HostRequest::InvokeSurface { request_id, spec },
            |id, event| match event {
                PluginEvent::Surface { request_id, values } if request_id == id => Some(values),
                _ => None,
            },
            deadline,
            cancelled,
        )
    }
}
