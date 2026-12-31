use super::*;
use std::{
    io::{BufRead, BufReader, Read},
    net::Shutdown,
    str::FromStr,
    sync::mpsc,
    thread,
};
use suppaftp::{
    FtpError, FtpStream, Mode, Status,
    list::{File as ListedFile, ListParser},
};

const MAX_LINE: usize = 64 * 1024;
const MAX_LISTING: usize = 16 * 1024 * 1024;

/// Cancelling closes the actual sockets, interrupting a slow banner, command
/// reply or data read. This guard joins its watchdog before the worker returns.
struct SocketGuard {
    sockets: Arc<Mutex<Vec<TcpStream>>>,
    stop: mpsc::Sender<()>,
    worker: Option<thread::JoinHandle<()>>,
}
impl SocketGuard {
    fn new(stream: &TcpStream, deadline: Deadline) -> Result<Self> {
        let sockets =
            Arc::new(Mutex::new(vec![stream.try_clone().map_err(|_| {
                network("Could not retain socket cancellation handle")
            })?]));
        let watched = sockets.clone();
        let (stop, receiver) = mpsc::channel();
        let worker = thread::spawn(move || {
            loop {
                if deadline.check().is_err() {
                    if let Ok(sockets) = watched.lock() {
                        for socket in &*sockets {
                            let _ = socket.shutdown(Shutdown::Both);
                        }
                    }
                    break;
                }
                if receiver.recv_timeout(Duration::from_millis(20)).is_ok() {
                    break;
                }
            }
        });
        Ok(Self {
            sockets,
            stop,
            worker: Some(worker),
        })
    }
}
impl Drop for SocketGuard {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub(super) fn list(
    service: &RemoteService,
    connection: &RemoteConnection,
    path: &str,
    deadline: &Deadline,
    credential: RequestCredential,
) -> Result<Vec<RemoteEntry>> {
    let secret = credential.resolve(service, connection)?;
    let password = secret.as_ref().map_or(
        if connection.username == "anonymous" {
            "anonymous@"
        } else {
            ""
        },
        |s| s.expose_secret(),
    );
    if password.contains(['\r', '\n', '\0']) {
        return Err(invalid("Control characters in FTP password"));
    }
    let stream = connect(connection, deadline)?;
    let peer = stream
        .peer_addr()
        .map_err(|_| network("Could not identify FTP control peer"))?
        .ip();
    let guard = SocketGuard::new(&stream, deadline.clone())?;
    let sockets = guard.sockets.clone();
    let data_deadline = deadline.clone();
    let result = (|| {
        let mut ftp = FtpStream::connect_with_stream(stream)
            .map_err(map_error)?
            .passive_stream_builder(move |address| {
                // PASV's advertised IP never changes the trusted control peer.
                let address = SocketAddr::new(peer, address.port());
                let timeout = data_deadline.step().map_err(|_| {
                    FtpError::ConnectionError(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        "FTP deadline",
                    ))
                })?;
                let stream = TcpStream::connect_timeout(&address, timeout)
                    .map_err(FtpError::ConnectionError)?;
                stream
                    .set_read_timeout(Some(timeout))
                    .map_err(FtpError::ConnectionError)?;
                stream
                    .set_write_timeout(Some(timeout))
                    .map_err(FtpError::ConnectionError)?;
                sockets
                    .lock()
                    .map_err(|_| {
                        FtpError::ConnectionError(std::io::Error::other("Socket lock poisoned"))
                    })?
                    .push(stream.try_clone().map_err(FtpError::ConnectionError)?);
                Ok(stream)
            });
        ftp.set_passive_nat_workaround(true);
        if peer.is_ipv6() {
            ftp.set_mode(Mode::ExtendedPassive);
        }
        deadline.check()?;
        ftp.login(connection.username.as_str(), password)
            .map_err(map_error)?;
        deadline.check()?;
        ftp.cwd(path).map_err(map_error)?;
        deadline.check()?;
        let (machine, stream) =
            match ftp.custom_data_command("MLSD", &[Status::AboutToSend, Status::AlreadyOpen]) {
                Ok((_, stream)) => (true, stream),
                Err(FtpError::UnexpectedResponse(response))
                    if matches!(response.status as u32, 500 | 501 | 502 | 504) =>
                {
                    deadline.check()?;
                    let (_, stream) = ftp
                        .custom_data_command("LIST", &[Status::AboutToSend, Status::AlreadyOpen])
                        .map_err(map_error)?;
                    (false, stream)
                }
                Err(error) => return Err(map_error(error)),
            };
        let mut reader = BufReader::new(stream);
        let mut entries = Vec::new();
        let mut total = 0usize;
        loop {
            deadline.check()?;
            let mut line = Vec::new();
            let count = (&mut reader)
                .take((MAX_LINE + 1) as u64)
                .read_until(b'\n', &mut line)
                .map_err(|_| network("FTP listing read failed"))?;
            if count == 0 {
                break;
            }
            total += count;
            if count > MAX_LINE || total > MAX_LISTING || entries.len() >= 100_000 {
                return Err(AppError::new(
                    AppErrorKind::ResourceLimit,
                    "FTP listing exceeded its resource budget",
                ));
            }
            let line = std::str::from_utf8(&line)
                .map_err(|_| invalid("Remote filename is not valid UTF-8"))?
                .trim_end_matches(['\r', '\n']);
            if line.is_empty() || (!machine && line.starts_with("total ")) {
                continue;
            }
            let file = if machine {
                ListParser::parse_mlsd(line)
            } else {
                ListedFile::from_str(line)
            }
            .map_err(|_| invalid("FTP returned an unrecognized listing entry"))?;
            let name = file.name();
            if name == "." || name == ".." {
                continue;
            }
            entries.push(RemoteEntry {
                name: name.into(),
                path: join_path(path, name)?,
                is_dir: file.is_directory(),
                is_symlink: file.is_symlink(),
                size_bytes: Some(file.size() as u64),
                modified: Some(Timestamp::from_system_time(file.modified())),
            });
        }
        let transfer = reader.into_inner();
        // The watchdog retains a cancellation clone, so explicitly shut down
        // data I/O before waiting for the server's final completion response.
        let _ = transfer.get_ref().get_ref().shutdown(Shutdown::Both);
        transfer.finish().map_err(map_error)?;
        deadline.check()?;
        Ok(entries)
    })();
    // Cancellation/deadline is the definitive cause, even when shutdown made
    // a library call return UnexpectedEof or an authentication-shaped error.
    deadline.check()?;
    result
}

fn map_error(error: FtpError) -> AppError {
    match error {
        FtpError::UnexpectedResponse(response)
            if matches!(
                response.status,
                Status::NotLoggedIn | Status::LoginNeedAccount
            ) =>
        {
            AppError::new(AppErrorKind::Authentication, "FTP authentication failed")
        }
        FtpError::ConnectionError(error) if error.to_string().contains("reply larger") => {
            AppError::new(
                AppErrorKind::ResourceLimit,
                "FTP control response exceeded the library's 256 KiB limit",
            )
        }
        FtpError::ConnectionError(error) if error.kind() == std::io::ErrorKind::InvalidInput => {
            invalid("FTP command contains invalid characters")
        }
        _ => network("FTP server closed, timed out, or rejected the request"),
    }
}
