//! 纯计算服务共享启动、序号、截止和撤销逻辑。注册表只持有弱引用。
use crate::{PluginProcess, PluginProcessError, installation::PluginService};
use aether_core::{AppError, CancelToken, Result, plugins::CodePluginRegistry};
use aether_plugin_protocol::{
    ai_codec::{Buffer, CODEC_CHUNK_BYTES, MAX_CODEC_BYTES, Operation, Provider},
    ipc::{HostRequest, PluginEvent},
};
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
    pub(crate) fn codec(
        &self,
        provider: Provider,
        operation: Operation,
        input: &[u8],
        cancelled: impl Fn() -> bool,
    ) -> Result<Vec<u8>> {
        if input.len() > MAX_CODEC_BYTES {
            return Err(AppError::new(
                aether_core::AppErrorKind::ResourceLimit,
                "AI codec input exceeds 4 MiB",
            ));
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        let mut slot = self
            .process
            .try_lock()
            .map_err(|_| AppError::internal("Component busy"))?;
        let stopped = || self.revoked.is_cancelled() || cancelled() || Instant::now() >= deadline;
        if stopped() {
            return Err(AppError::internal("AI codec expired or revoked"));
        }
        let mut process = slot
            .take()
            .ok_or_else(|| AppError::internal("Component unavailable"))?;
        let id = process
            .outgoing_sequence
            .checked_add(1)
            .ok_or_else(|| AppError::internal("Component sequence exhausted"))?;
        let result = (|| {
            process
                .send_until(
                    HostRequest::AiCodecBegin {
                        request_id: id,
                        provider,
                        operation,
                    },
                    deadline,
                    stopped,
                )
                .map_err(|e| AppError::internal(e.to_string()))?;
            for (index, bytes) in input.chunks(CODEC_CHUNK_BYTES).enumerate() {
                if stopped() {
                    return Err(AppError::internal("AI codec expired or revoked"));
                }
                process
                    .send_until(
                        HostRequest::AiCodecChunk {
                            request_id: id,
                            offset: (index * CODEC_CHUNK_BYTES) as u32,
                            bytes: bytes.to_vec(),
                        },
                        deadline,
                        stopped,
                    )
                    .map_err(|e| AppError::internal(e.to_string()))?;
            }
            process
                .send_until(
                    HostRequest::AiCodecFinish { request_id: id },
                    deadline,
                    stopped,
                )
                .map_err(|e| AppError::internal(e.to_string()))?;
            let mut buffer = Buffer::default();
            loop {
                match receive(&mut process, deadline, stopped)? {
                    PluginEvent::AiCodecChunk {
                        request_id,
                        offset,
                        bytes,
                        complete,
                    } if request_id == id => {
                        buffer.append(offset, &bytes).map_err(AppError::internal)?;
                        if complete {
                            return Ok(buffer.finish());
                        }
                    }
                    PluginEvent::AiCodecError {
                        request_id,
                        message,
                    } if request_id == id => {
                        return Err(AppError::internal(format!("AI codec failed: {message}")));
                    }
                    _ => return Err(AppError::internal("Invalid AI codec response")),
                }
            }
        })();
        if result.is_ok() && !stopped() {
            *slot = Some(process);
            result
        } else {
            self.revoked.cancel();
            result.and_then(|_| Err(AppError::internal("AI codec expired or revoked")))
        }
    }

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
            .send_until(request(request_id), deadline, || {
                self.revoked.is_cancelled()
            })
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

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{os::unix::fs::PermissionsExt, process::Command, sync::mpsc, thread};

    #[test]
    fn codec_rejects_wrong_request_offsets_and_partial_output_and_revokes_session() {
        for event in [
            r#"{"kind":"ai_codec_chunk","requestId":3,"offset":0,"bytes":[97],"complete":true}"#,
            r#"{"kind":"ai_codec_chunk","requestId":2,"offset":1,"bytes":[97],"complete":true}"#,
            r#"{"kind":"ai_codec_chunk","requestId":2,"offset":0,"bytes":[97],"complete":false}"#,
            r#"{"kind":"ai_codec_error","requestId":2,"message":"fixture error"}"#,
        ] {
            let dir = tempfile::tempdir().unwrap();
            let helper = dir.path().join("helper.sh");
            std::fs::write(&helper, format!(r#"#!/bin/sh
IFS= read -r hello
prefix=${{hello%%,\"sequence\":*}}
printf '%s,"sequence":1,"message":{{"direction":"plugin","payload":{{"kind":"ready"}}}}}}\n' "$prefix"
while IFS= read -r request; do
case "$request" in *'"kind":"ai_codec_finish"'*) break;; esac
done
printf '%s,"sequence":2,"message":{{"direction":"plugin","payload":{event}}}}}\n' "$prefix"
"#)).unwrap();
            std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
            let process = PluginProcess::spawn_api(
                &helper,
                &dir.path().join("guest.wasm"),
                "example.codec",
                "codec-test",
                1,
                Duration::from_secs(1),
                aether_plugin_protocol::AI_CODEC_API_VERSION,
            )
            .unwrap();
            let session = Session {
                hash: "test".into(),
                revoked: CancelToken::new(),
                process: Mutex::new(Some(process)),
            };
            assert!(
                session
                    .codec(Provider::Openai, Operation::Request, b"{}", || false)
                    .is_err()
            );
            assert!(session.revoked());
            assert!(session.process.lock().unwrap().is_none());
        }
    }

    #[test]
    fn codec_upload_deadline_and_cancellation_reap_a_nonreading_helper() {
        for cancel in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let pid = dir.path().join("pid");
            let helper = dir.path().join("helper.sh");
            std::fs::write(&helper, format!(r#"#!/bin/sh
echo $$ > '{}'
IFS= read -r hello
prefix=${{hello%%,\"sequence\":*}}
printf '%s,"sequence":1,"message":{{"direction":"plugin","payload":{{"kind":"ready"}}}}}}\n' "$prefix"
exec /bin/sleep 10
"#, pid.display())).unwrap();
            std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
            let process = PluginProcess::spawn_api(
                &helper,
                &dir.path().join("guest.wasm"),
                "example.codec",
                "codec-test",
                1,
                Duration::from_secs(1),
                aether_plugin_protocol::AI_CODEC_API_VERSION,
            )
            .unwrap();
            let session = Session {
                hash: "test".into(),
                revoked: CancelToken::new(),
                process: Mutex::new(Some(process)),
            };
            let (sender, receiver) = mpsc::channel();
            let worker = thread::spawn(move || {
                let started = Instant::now();
                let result = session.codec(
                    Provider::Openai,
                    Operation::Request,
                    &vec![255; 128 * 1024],
                    || cancel && started.elapsed() > Duration::from_millis(50),
                );
                sender.send((result.is_err(), started.elapsed())).unwrap();
            });
            let result = receiver.recv_timeout(Duration::from_secs(3));
            if result.is_err() {
                // 只终止本测试创建的 helper，保证 RED 也不遗留阻塞线程。
                let id = std::fs::read_to_string(&pid).unwrap();
                Command::new("/bin/kill")
                    .args(["-KILL", id.trim()])
                    .status()
                    .unwrap();
            }
            worker.join().unwrap();
            let (failed, elapsed) =
                result.expect("codec upload ignored its deadline or cancellation");
            assert!(failed);
            assert!(
                elapsed
                    < if cancel {
                        Duration::from_millis(500)
                    } else {
                        Duration::from_secs(3)
                    }
            );
        }
    }
}
