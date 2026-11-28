use super::*;
use base64::Engine;
use sha2::{Digest, Sha256};
use ssh2::{ErrorCode, HostKeyType, Session, Sftp};
use std::path::Path;

pub(super) struct CachedSession {
    signature: String,
    session: Session,
    sftp: Sftp,
    last_used: Instant,
}

fn handshake(connection: &RemoteConnection, deadline: &Deadline) -> Result<Session> {
    let stream = connect(connection, deadline)?;
    let mut session = Session::new().map_err(|_| network("Could not initialize SSH"))?;
    session.set_tcp_stream(stream);
    session.set_timeout(deadline.step()?.as_millis() as u32);
    // libssh2's maintained defaults negotiate modern algorithms. Do not add
    // legacy CBC/3DES/SHA-1 algorithms to make an unknown host connect.
    session
        .handshake()
        .map_err(|_| network("SSH handshake failed"))?;
    deadline.check()?;
    Ok(session)
}

fn key(connection: &RemoteConnection, session: &Session) -> Result<HostKey> {
    let (bytes, kind) = session
        .host_key()
        .ok_or_else(|| network("SSH server supplied no host key"))?;
    let algorithm = match kind {
        HostKeyType::Rsa => "ssh-rsa",
        HostKeyType::Dss => "ssh-dss",
        HostKeyType::Ecdsa256 => "ecdsa-sha2-nistp256",
        HostKeyType::Ecdsa384 => "ecdsa-sha2-nistp384",
        HostKeyType::Ecdsa521 => "ecdsa-sha2-nistp521",
        HostKeyType::Ed25519 => "ssh-ed25519",
        _ => {
            return Err(AppError::new(
                AppErrorKind::Unsupported,
                "Unknown SSH host-key algorithm",
            ));
        }
    };
    let fingerprint = format!(
        "SHA256:{}",
        base64::engine::general_purpose::STANDARD_NO_PAD.encode(Sha256::digest(bytes))
    );
    Ok(HostKey {
        host: connection.host.clone(),
        port: connection.port,
        algorithm: algorithm.into(),
        fingerprint,
        public_key: bytes.to_vec(),
    })
}
pub(super) fn detect(connection: &RemoteConnection, deadline: &Deadline) -> Result<HostKey> {
    let session = handshake(connection, deadline)?;
    key(connection, &session)
}

fn authenticate(
    service: &RemoteService,
    connection: &RemoteConnection,
    trust: &[HostTrustRecord],
    signature: String,
    deadline: &Deadline,
    credential: RequestCredential,
) -> Result<CachedSession> {
    let session = handshake(connection, deadline)?;
    let host_key = key(connection, &session)?;
    if trust.is_empty() {
        return Err(AppError::new(
            AppErrorKind::HostKeyUnknown,
            serde_json::to_string(&host_key)?,
        ));
    }
    if !trust
        .iter()
        .any(|r| r.algorithm == host_key.algorithm && r.public_key == host_key.public_key)
    {
        return Err(AppError::new(
            AppErrorKind::HostKeyChanged,
            serde_json::to_string(&host_key)?,
        ));
    }
    // This is deliberately after host identity verification.
    let credential = credential.resolve(service, connection)?;
    session.set_timeout(deadline.step()?.as_millis() as u32);
    match connection.auth_method {
        RemoteAuth::Password => session.userauth_password(
            &connection.username,
            credential.as_ref().map_or("", |s| s.expose_secret()),
        ),
        RemoteAuth::PrivateKey => session.userauth_pubkey_file(
            &connection.username,
            None,
            connection
                .private_key_path
                .as_ref()
                .ok_or_else(|| invalid("No private key selected"))?,
            credential.as_ref().map(|s| s.expose_secret()),
        ),
        RemoteAuth::Agent => session.userauth_agent(&connection.username),
    }
    .map_err(|_| AppError::new(AppErrorKind::Authentication, "SSH authentication failed"))?;
    if !session.authenticated() {
        return Err(AppError::new(
            AppErrorKind::Authentication,
            "SSH authentication did not complete",
        ));
    }
    session.set_timeout(deadline.step()?.as_millis() as u32);
    let sftp = session
        .sftp()
        .map_err(|_| network("Could not open SFTP subsystem"))?;
    Ok(CachedSession {
        signature,
        session,
        sftp,
        last_used: Instant::now(),
    })
}

pub(super) fn list(
    service: &RemoteService,
    connection: &RemoteConnection,
    path: &str,
    deadline: &Deadline,
    cached: &mut Option<CachedSession>,
    credential: RequestCredential,
) -> Result<Vec<RemoteEntry>> {
    let trust = service
        .store
        .load_host_trust(&connection.host, connection.port)?;
    // Public revisions and IDs invalidate the cache; no credential digest is
    // calculated or retained for cache keys.
    let key_identity = if connection.auth_method == RemoteAuth::PrivateKey {
        connection
            .private_key_path
            .as_ref()
            .map(|path| crate::ObjectIdentity::read(path))
            .transpose()?
    } else {
        None
    };
    let signature = serde_json::to_string(&(connection, &trust, key_identity))?;
    if cached.as_ref().is_some_and(|c| {
        c.signature != signature || c.last_used.elapsed() > Duration::from_secs(600)
    }) {
        *cached = None;
    }
    if cached.is_none() {
        *cached = Some(authenticate(
            service, connection, &trust, signature, deadline, credential,
        )?);
    }
    let client = cached.as_mut().expect("authenticated session");
    let result = read_directory(client, path, deadline);
    if result.is_err() {
        *cached = None;
    } else {
        client.last_used = Instant::now();
    }
    result
}

fn read_directory(
    client: &mut CachedSession,
    path: &str,
    deadline: &Deadline,
) -> Result<Vec<RemoteEntry>> {
    client
        .session
        .set_timeout(deadline.step()?.as_millis() as u32);
    let mut directory = client
        .sftp
        .opendir(Path::new(path))
        .map_err(|_| network("Could not open remote directory"))?;
    let mut entries = Vec::new();
    loop {
        client
            .session
            .set_timeout(deadline.step()?.as_millis() as u32);
        match directory.readdir() {
            Ok((name, stat)) => {
                if entries.len() >= 100_000 {
                    return Err(AppError::new(
                        AppErrorKind::ResourceLimit,
                        "Remote directory exceeds 100,000 entries",
                    ));
                }
                let name = name
                    .to_str()
                    .ok_or_else(|| invalid("Remote filename is not valid UTF-8"))?;
                if name == "." || name == ".." {
                    continue;
                }
                entries.push(RemoteEntry {
                    name: name.into(),
                    path: join_path(path, name)?,
                    is_dir: stat.is_dir(),
                    is_symlink: stat.file_type().is_symlink(),
                    size_bytes: stat.size,
                    modified: stat.mtime.map(|v| Timestamp(v as i128 * 1_000_000_000)),
                });
            }
            // ssh2 documents this sentinel for an actual readdir EOF.
            Err(error)
                if error.code() == ErrorCode::Session(-16)
                    && error.message() == "no more files" =>
            {
                break;
            }
            Err(_) => return Err(network("SFTP directory read failed")),
        }
    }
    deadline.check()?;
    Ok(entries)
}
