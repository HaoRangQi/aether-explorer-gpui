use std::{
    io::{BufWriter, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver, SyncSender, TrySendError},
    thread,
    time::{Duration, Instant},
};

use aether_plugin_protocol::ipc::{
    Envelope, HostRequest, IpcMessage, PluginEvent, ProtocolError, read_frame, write_frame,
};
use thiserror::Error;

pub mod ai_codec;
pub mod archive;
mod authorization;
pub mod behavior;
pub mod installation;
pub mod invocation;
mod remote_visibility;
pub mod reviewed;
mod session;
pub mod surface;

const EVENT_QUEUE_CAPACITY: usize = 8;
const STDERR_DRAIN_BUFFER_BYTES: usize = 8 * 1024;

#[derive(Debug, Error)]
pub enum PluginProcessError {
    #[error("failed to start plugin host: {0}")]
    Spawn(#[source] std::io::Error),
    #[error("plugin IPC failed: {0}")]
    Protocol(#[from] ProtocolError),
    #[error("plugin host closed its event stream")]
    Closed,
    #[error("plugin host failed to send events before the deadline")]
    Timeout,
    #[error("plugin host sent an invalid event: {0}")]
    InvalidEvent(&'static str),
    #[error("plugin IPC sequence number is exhausted")]
    SequenceExhausted,
    #[error("plugin host failed to shut down: {0}")]
    Shutdown(#[source] std::io::Error),
    #[error("plugin did not become ready: {0:?}")]
    StartupEvent(PluginEvent),
}

type Incoming = Result<Option<Envelope>, ProtocolError>;
type Outgoing = (Envelope, SyncSender<Result<(), ProtocolError>>);

/// Owns one supervised helper process and its versioned, bounded IPC stream.
/// The caller remains responsible for killing it if an invocation deadline expires.
pub struct PluginProcess {
    child: Child,
    input: SyncSender<Outgoing>,
    events: Receiver<Incoming>,
    instance_id: String,
    epoch: u64,
    outgoing_sequence: u64,
    incoming_sequence: u64,
    component_path: PathBuf,
}

impl PluginProcess {
    pub fn spawn(
        helper_path: &Path,
        component_path: &Path,
        plugin_id: &str,
        instance_id: &str,
        epoch: u64,
        startup_timeout: Duration,
    ) -> Result<Self, PluginProcessError> {
        let mut process = Self::start(helper_path, component_path, plugin_id, instance_id, epoch)?;
        match process.receive_event(startup_timeout)? {
            PluginEvent::Ready => Ok(process),
            event => Err(PluginProcessError::StartupEvent(event)),
        }
    }

    pub fn spawn_api(
        helper_path: &Path,
        component_path: &Path,
        plugin_id: &str,
        instance_id: &str,
        epoch: u64,
        startup_timeout: Duration,
        api_version: &str,
    ) -> Result<Self, PluginProcessError> {
        let mut process = Self::start_api(
            helper_path,
            component_path,
            plugin_id,
            instance_id,
            epoch,
            api_version,
        )?;
        match process.receive_event(startup_timeout)? {
            PluginEvent::Ready => Ok(process),
            event => Err(PluginProcessError::StartupEvent(event)),
        }
    }

    pub(crate) fn start(
        helper_path: &Path,
        component_path: &Path,
        plugin_id: &str,
        instance_id: &str,
        epoch: u64,
    ) -> Result<Self, PluginProcessError> {
        Self::start_api(
            helper_path,
            component_path,
            plugin_id,
            instance_id,
            epoch,
            "0.1.0",
        )
    }

    pub(crate) fn start_api(
        helper_path: &Path,
        component_path: &Path,
        plugin_id: &str,
        instance_id: &str,
        epoch: u64,
        api_version: &str,
    ) -> Result<Self, PluginProcessError> {
        validate_identity(instance_id, epoch)?;
        let mut command = Command::new(helper_path);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let mut child = command
            .arg(component_path)
            .arg(plugin_id)
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(PluginProcessError::Spawn)?;
        let input = child.stdin.take().ok_or(PluginProcessError::Closed)?;
        let output = child.stdout.take().ok_or(PluginProcessError::Closed)?;
        if let Some(mut error) = child.stderr.take() {
            thread::spawn(move || {
                let mut buffer = [0u8; STDERR_DRAIN_BUFFER_BYTES];
                while let Ok(read) = error.read(&mut buffer) {
                    if read == 0 {
                        break;
                    }
                }
            });
        }

        let (sender, events) = mpsc::sync_channel(EVENT_QUEUE_CAPACITY);
        thread::spawn(move || read_events(output, sender));
        // 写入同样由独立线程持有；调用者可在管道阻塞时按截止终止 helper。
        let (input_sender, input_receiver) = mpsc::sync_channel::<Outgoing>(1);
        thread::spawn(move || {
            let mut input = BufWriter::new(input);
            while let Ok((envelope, reply)) = input_receiver.recv() {
                let result = write_frame(&mut input, &envelope);
                if reply.send(result).is_err() {
                    break;
                }
            }
        });
        let mut process = Self {
            child,
            input: input_sender,
            events,
            instance_id: instance_id.to_owned(),
            epoch,
            outgoing_sequence: 0,
            incoming_sequence: 0,
            component_path: component_path.to_owned(),
        };
        process.send(if api_version == "0.1.0" {
            HostRequest::Hello {
                plugin_id: plugin_id.to_owned(),
            }
        } else {
            HostRequest::HelloApi {
                plugin_id: plugin_id.to_owned(),
                api_version: api_version.to_owned(),
            }
        })?;
        Ok(process)
    }

    pub fn component_path(&self) -> &Path {
        &self.component_path
    }

    pub fn send(&mut self, request: HostRequest) -> Result<(), PluginProcessError> {
        let reply = self.queue_request(request)?;
        reply.recv().map_err(|_| PluginProcessError::Closed)??;
        self.outgoing_sequence += 1;
        Ok(())
    }

    pub(crate) fn send_until(
        &mut self,
        request: HostRequest,
        deadline: Instant,
        cancelled: impl Fn() -> bool,
    ) -> Result<(), PluginProcessError> {
        if cancelled() || Instant::now() >= deadline {
            return Err(PluginProcessError::Timeout);
        }
        let reply = self.queue_request(request)?;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if cancelled() || remaining.is_zero() {
                return Err(PluginProcessError::Timeout);
            }
            match reply.recv_timeout(remaining.min(Duration::from_millis(10))) {
                Ok(result) => {
                    result?;
                    self.outgoing_sequence += 1;
                    return Ok(());
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Err(PluginProcessError::Closed);
                }
            }
        }
    }

    fn queue_request(
        &self,
        request: HostRequest,
    ) -> Result<Receiver<Result<(), ProtocolError>>, PluginProcessError> {
        let outgoing_sequence = self
            .outgoing_sequence
            .checked_add(1)
            .ok_or(PluginProcessError::SequenceExhausted)?;
        let (sender, reply) = mpsc::sync_channel(1);
        self.input
            .try_send((
                Envelope {
                    protocol_version: aether_plugin_protocol::ipc::IPC_PROTOCOL_VERSION,
                    instance_id: self.instance_id.clone(),
                    epoch: self.epoch,
                    sequence: outgoing_sequence,
                    message: IpcMessage::Host(request),
                },
                sender,
            ))
            .map_err(|error| match error {
                TrySendError::Full(_) => PluginProcessError::Timeout,
                TrySendError::Disconnected(_) => PluginProcessError::Closed,
            })?;
        Ok(reply)
    }

    pub fn receive_event(&mut self, timeout: Duration) -> Result<PluginEvent, PluginProcessError> {
        let incoming = self
            .events
            .recv_timeout(timeout)
            .map_err(|error| match error {
                mpsc::RecvTimeoutError::Timeout => PluginProcessError::Timeout,
                mpsc::RecvTimeoutError::Disconnected => PluginProcessError::Closed,
            })?;
        let envelope = incoming?.ok_or(PluginProcessError::Closed)?;
        let sequence = envelope.sequence;
        let expected_sequence = self
            .incoming_sequence
            .checked_add(1)
            .ok_or(PluginProcessError::SequenceExhausted)?;
        let event =
            decode_plugin_event(envelope, &self.instance_id, self.epoch, expected_sequence)?;
        self.incoming_sequence = sequence;
        Ok(event)
    }

    pub fn shutdown(&mut self, grace: Duration) -> Result<(), PluginProcessError> {
        self.send(HostRequest::Shutdown)?;
        let deadline = Instant::now() + grace;
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => return Ok(()),
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                Ok(None) => {
                    self.child.kill().map_err(PluginProcessError::Shutdown)?;
                    self.child.wait().map_err(PluginProcessError::Shutdown)?;
                    return Err(PluginProcessError::Timeout);
                }
                Err(error) => return Err(PluginProcessError::Shutdown(error)),
            }
        }
    }

    pub fn kill(&mut self) -> Result<(), PluginProcessError> {
        match self
            .child
            .try_wait()
            .map_err(PluginProcessError::Shutdown)?
        {
            Some(_) => Ok(()),
            None => {
                self.child.kill().map_err(PluginProcessError::Shutdown)?;
                self.child.wait().map_err(PluginProcessError::Shutdown)?;
                Ok(())
            }
        }
    }
}

impl Drop for PluginProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn validate_identity(instance_id: &str, epoch: u64) -> Result<(), PluginProcessError> {
    if instance_id.is_empty()
        || instance_id.len() > 64
        || !instance_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return Err(PluginProcessError::InvalidEvent("invalid instance ID"));
    }
    if epoch == 0 {
        return Err(PluginProcessError::InvalidEvent("epoch must be positive"));
    }
    Ok(())
}

fn decode_plugin_event(
    envelope: Envelope,
    instance_id: &str,
    epoch: u64,
    expected_sequence: u64,
) -> Result<PluginEvent, PluginProcessError> {
    if envelope.protocol_version != aether_plugin_protocol::ipc::IPC_PROTOCOL_VERSION {
        return Err(PluginProcessError::InvalidEvent(
            "protocol version mismatch",
        ));
    }
    if envelope.instance_id != instance_id || envelope.epoch != epoch {
        return Err(PluginProcessError::InvalidEvent(
            "stale plugin instance or epoch",
        ));
    }
    if envelope.sequence != expected_sequence {
        return Err(PluginProcessError::InvalidEvent(
            "out-of-order plugin event",
        ));
    }
    match envelope.message {
        IpcMessage::Plugin(event) => Ok(event),
        IpcMessage::Host(_) => Err(PluginProcessError::InvalidEvent(
            "plugin sent a host-directed message",
        )),
    }
}

fn read_events(mut output: impl Read, sender: SyncSender<Incoming>) {
    let mut buffered = std::io::BufReader::new(&mut output);
    loop {
        let event = read_frame(&mut buffered);
        let ended = matches!(&event, Ok(None) | Err(_));
        let stop = match sender.try_send(event) {
            Ok(()) => false,
            Err(TrySendError::Full(event)) => sender.send(event).is_err(),
            Err(TrySendError::Disconnected(_)) => true,
        };
        if stop {
            return;
        }
        if ended {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready(instance_id: &str, epoch: u64, sequence: u64) -> Envelope {
        Envelope {
            protocol_version: aether_plugin_protocol::ipc::IPC_PROTOCOL_VERSION,
            instance_id: instance_id.to_owned(),
            epoch,
            sequence,
            message: IpcMessage::Plugin(PluginEvent::Ready),
        }
    }

    #[test]
    fn rejects_empty_instances_and_zero_epochs_before_launch() {
        assert!(validate_identity("", 1).is_err());
        assert!(validate_identity("instance-01", 0).is_err());
    }

    #[test]
    fn only_current_plugin_instance_events_are_accepted_in_sequence() {
        assert_eq!(
            decode_plugin_event(ready("instance-01", 3, 1), "instance-01", 3, 1).unwrap(),
            PluginEvent::Ready
        );
        assert!(matches!(
            decode_plugin_event(ready("instance-old", 3, 1), "instance-01", 3, 1),
            Err(PluginProcessError::InvalidEvent(
                "stale plugin instance or epoch"
            ))
        ));
        assert!(matches!(
            decode_plugin_event(ready("instance-01", 2, 1), "instance-01", 3, 1),
            Err(PluginProcessError::InvalidEvent(
                "stale plugin instance or epoch"
            ))
        ));
        assert!(matches!(
            decode_plugin_event(ready("instance-01", 3, 2), "instance-01", 3, 1),
            Err(PluginProcessError::InvalidEvent(
                "out-of-order plugin event"
            ))
        ));
    }

    #[cfg(unix)]
    #[test]
    fn startup_timeout_reaps_the_unresponsive_helper() {
        use std::{os::unix::fs::PermissionsExt, process::Command};

        let temp = tempfile::tempdir().unwrap();
        let pid_file = temp.path().join("helper.pid");
        let script = temp.path().join("stalling-host.sh");
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\nprintf '%s' \"$$\" > '{}'\nIFS= read -r hello\nsleep 10\n",
                pid_file.display()
            ),
        )
        .unwrap();
        let mut permissions = std::fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&script, permissions).unwrap();

        let result = PluginProcess::spawn(
            Path::new("/bin/sh"),
            &script,
            "example.stall",
            "instance-01",
            1,
            Duration::from_secs(2),
        );
        assert!(matches!(result, Err(PluginProcessError::Timeout)));

        // Give the shell helper a bounded scheduling window before inspecting its PID.
        // The startup deadline intentionally remains short; this wait only makes the
        // assertion deterministic on a loaded test runner.
        let pid_deadline = Instant::now() + Duration::from_secs(2);
        while !pid_file.exists() && Instant::now() < pid_deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(
            pid_file.exists(),
            "helper did not write PID: {}",
            std::fs::read_to_string(&script).unwrap()
        );
        let pid = std::fs::read_to_string(pid_file).unwrap();
        let still_running = Command::new("kill")
            .args(["-0", pid.trim()])
            .status()
            .unwrap()
            .success();
        if still_running {
            let _ = Command::new("kill").args(["-KILL", pid.trim()]).status();
        }
        assert!(!still_running, "timed-out helper must be reaped");
    }

    #[cfg(unix)]
    #[test]
    fn helper_handshake_event_sequence_and_graceful_shutdown_work() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().unwrap();
        let script = temp.path().join("protocol-host.sh");
        std::fs::write(
            &script,
            "#!/bin/sh\nIFS= read -r hello\nprintf '%s\\n' '{\"protocolVersion\":1,\"instanceId\":\"instance-01\",\"epoch\":4,\"sequence\":1,\"message\":{\"direction\":\"plugin\",\"payload\":{\"kind\":\"ready\"}}}'\nIFS= read -r invoke\nprintf '%s\\n' '{\"protocolVersion\":1,\"instanceId\":\"instance-01\",\"epoch\":4,\"sequence\":2,\"message\":{\"direction\":\"plugin\",\"payload\":{\"kind\":\"completed\",\"requestId\":42}}}'\nIFS= read -r shutdown\n"
                .replace("\"protocolVersion\":1", &format!("\"protocolVersion\":{}", aether_plugin_protocol::ipc::IPC_PROTOCOL_VERSION)),
        )
        .unwrap();
        let mut permissions = std::fs::metadata(&script).unwrap().permissions();
        permissions.set_mode(0o700);
        std::fs::set_permissions(&script, permissions).unwrap();

        let mut process = PluginProcess::spawn(
            Path::new("/bin/sh"),
            &script,
            "example.checksum",
            "instance-01",
            4,
            Duration::from_secs(2),
        )
        .expect("fake host sends ready");
        assert!(matches!(
            process.send(HostRequest::FileReadResult {
                request_id: 42,
                result: aether_plugin_protocol::ipc::FileReadResult {
                    bytes: vec![0; aether_plugin_protocol::ipc::MAX_FILE_CHUNK_BYTES as usize + 1],
                    end_of_file: true,
                },
            }),
            Err(PluginProcessError::Protocol(
                ProtocolError::InvalidEnvelope(_)
            ))
        ));
        assert_eq!(
            process.outgoing_sequence, 1,
            "rejected request consumed a sequence"
        );
        assert!(matches!(
            process.send(HostRequest::InvokeCommand {
                request_id: 42,
                handler: "x".repeat(aether_plugin_protocol::ipc::MAX_IPC_FRAME_BYTES),
                input: aether_plugin_protocol::ipc::CommandInput {
                    pane_id: "pane-01".into(),
                    request_generation: 1,
                    selected_files: Vec::new(),
                },
            }),
            Err(PluginProcessError::Protocol(ProtocolError::TooLarge { .. }))
        ));
        assert_eq!(
            process.outgoing_sequence, 1,
            "oversized request consumed a sequence"
        );
        process
            .send(HostRequest::InvokeCommand {
                request_id: 42,
                handler: "calculate".into(),
                input: aether_plugin_protocol::ipc::CommandInput {
                    pane_id: "pane-01".into(),
                    request_generation: 1,
                    selected_files: Vec::new(),
                },
            })
            .unwrap();
        assert_eq!(
            process.receive_event(Duration::from_secs(1)).unwrap(),
            PluginEvent::Completed { request_id: 42 }
        );
        process.shutdown(Duration::from_secs(1)).unwrap();
    }
}
