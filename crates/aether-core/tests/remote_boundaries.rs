use aether_core::{
    AppErrorKind, CancelToken,
    remote::{RemoteConnection, RemoteProtocol, RemoteService},
    secrets::{SecretId, SecretRead, SecretStore, SecretString},
    storage::Store,
};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
struct NoSecrets;
impl SecretStore for NoSecrets {
    fn get(&self, _: &SecretId) -> aether_core::Result<SecretRead> {
        Ok(SecretRead::Missing)
    }
    fn set(&self, _: &SecretId, _: &SecretString) -> aether_core::Result<()> {
        panic!("No secret writes expected")
    }
    fn delete(&self, _: &SecretId) -> aether_core::Result<()> {
        panic!("No secret deletes expected")
    }
}
fn service() -> RemoteService {
    RemoteService::new(Arc::new(Store::open_memory().unwrap()), Arc::new(NoSecrets))
}

struct NameMask(Vec<bool>);
impl aether_core::remote::RemoteVisibility for NameMask {
    fn filter(
        &self,
        names: &[&str],
        _: Instant,
        _: &CancelToken,
    ) -> aether_core::Result<Option<Vec<bool>>> {
        assert_eq!(names, [".hidden", "Thumbs.db", "文档"]);
        Ok(Some(self.0.clone()))
    }
}

fn listed(mask: Option<Vec<bool>>, show_hidden: bool) -> aether_core::Result<Vec<String>> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut connection = RemoteConnection::new("fixture", RemoteProtocol::WebDavHttp, "127.0.0.1");
    connection.port = listener.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        assert!(stream.read(&mut [0; 4096]).unwrap() > 0);
        let items = [".hidden", "Thumbs.db", "文档"].map(|leaf| format!("<response><href>/private/{leaf}</href><propstat><status>HTTP/1.1 200 OK</status></propstat></response>")).join("");
        let body = format!("<multistatus>{items}</multistatus>");
        write!(
            stream,
            "HTTP/1.1 207 Multi-Status\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    let mut remote = service();
    if let Some(mask) = mask {
        remote = remote.with_visibility(Arc::new(NameMask(mask)));
    }
    let result = remote.list(&connection, "/private", show_hidden, &CancelToken::new());
    server.join().unwrap();
    result.map(|rows| rows.into_iter().map(|row| row.path).collect())
}

#[test]
fn visibility_only_selects_existing_rows_and_show_hidden_bypasses_it() {
    assert_eq!(
        listed(None, false).unwrap(),
        ["/private/Thumbs.db", "/private/文档"]
    );
    assert_eq!(
        listed(Some(vec![true, false, true]), false).unwrap(),
        ["/private/.hidden", "/private/文档"]
    );
    assert_eq!(listed(Some(vec![]), true).unwrap().len(), 3);
    for mask in [vec![], vec![true; 2], vec![true; 4]] {
        assert!(listed(Some(mask), false).is_err());
    }
}

#[test]
fn ftp_eof_during_multiline_banner_exits_worker() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.write_all(b"220-welcome\r\nunfinished\r\n").unwrap();
    });
    let mut connection = RemoteConnection::new("fixture", RemoteProtocol::Ftp, "127.0.0.1");
    connection.port = port;
    let start = Instant::now();
    assert!(
        service()
            .list(&connection, "/", true, &CancelToken::new())
            .is_err()
    );
    assert!(start.elapsed() < Duration::from_secs(3));
    server.join().unwrap();
}

#[test]
fn webdav_does_not_follow_cross_origin_redirect() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let forbidden = TcpListener::bind("127.0.0.1:0").unwrap();
    forbidden.set_nonblocking(true).unwrap();
    let other = forbidden.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut b = [0; 4096];
        assert!(stream.read(&mut b).unwrap() > 0, "client sent no request");
        write!(stream,"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{other}/other\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
    });
    let mut connection = RemoteConnection::new("fixture", RemoteProtocol::WebDavHttp, "127.0.0.1");
    connection.port = port;
    let error = service()
        .list(&connection, "/", true, &CancelToken::new())
        .unwrap_err();
    assert_eq!(error.kind, AppErrorKind::Network);
    assert!(forbidden.accept().is_err());
    server.join().unwrap();
}

#[test]
fn ftp_login_classifies_the_status_not_the_server_message() {
    use std::io::{BufRead, BufReader};
    for (reply, expected) in [
        (
            "530 Authorization: fixture-only",
            AppErrorKind::Authentication,
        ),
        ("421 Access denied: fixture-only", AppErrorKind::Network),
        ("", AppErrorKind::Network),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut connection = RemoteConnection::new("fixture", RemoteProtocol::Ftp, "127.0.0.1");
        connection.port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            stream.write_all(b"220 fixture\r\n").unwrap();
            let mut command = String::new();
            BufReader::new(&stream).read_line(&mut command).unwrap();
            assert!(command.starts_with("USER "));
            if !reply.is_empty() {
                write!(stream, "{reply}\r\n").unwrap();
            }
        });
        let error = service()
            .list(&connection, "/", true, &CancelToken::new())
            .unwrap_err();
        server.join().unwrap();
        assert_eq!(error.kind, expected, "{reply}");
        assert!(!error.detail.contains("fixture-only"));
    }
}

#[test]
fn ftp_control_injection_rejected_before_connection() {
    let mut connection = RemoteConnection::new("fixture", RemoteProtocol::Ftp, "127.0.0.1");
    connection.username = "guest\r\nDELE file".into();
    let error = service()
        .list(&connection, "/", true, &CancelToken::new())
        .unwrap_err();
    assert_eq!(error.kind, AppErrorKind::InvalidPath);
}

#[test]
fn webdav_lists_entities_unicode_and_encoded_leaf_exactly_once() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut b = [0; 4096];
        let n = stream.read(&mut b).unwrap();
        assert!(n > 0, "client sent no request");
        let request = String::from_utf8_lossy(&b[..n]);
        assert!(request.starts_with("PROPFIND /base/"));
        let body = r#"<?xml version="1.0"?><D:multistatus xmlns:D="DAV:"><D:response><D:href>/base/</D:href><D:propstat><D:prop><D:resourcetype><D:collection/></D:resourcetype></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response><D:response><D:href>/base/a%20%26%20%E4%B8%AD.txt</D:href><D:propstat><D:prop><D:getcontentlength>42</D:getcontentlength><D:resourcetype/></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response></D:multistatus>"#;
        write!(
            stream,
            "HTTP/1.1 207 Multi-Status\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    let mut connection = RemoteConnection::new("fixture", RemoteProtocol::WebDavHttp, "127.0.0.1");
    connection.port = port;
    connection.base_path = "/base".into();
    let result = service()
        .list(&connection, "/base", true, &CancelToken::new())
        .unwrap();
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].name, "a & 中.txt");
    assert_eq!(result[0].path, "/base/a & 中.txt");
    assert_eq!(result[0].size_bytes, Some(42));
    server.join().unwrap();
}

#[test]
fn cancelling_a_slow_ftp_banner_closes_the_socket_and_joins_worker() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.write_all(b"220-not finished\r\n").unwrap();
        ready_tx.send(()).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut byte = [0];
        // 取消可能在横幅读完前关闭连接，EOF 和 reset 都证明套接字已释放。
        match stream.read(&mut byte) {
            Ok(0) => {}
            Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => {}
            result => panic!("socket did not close after cancellation: {result:?}"),
        }
    });
    let mut connection = RemoteConnection::new("fixture", RemoteProtocol::Ftp, "127.0.0.1");
    connection.port = port;
    let cancel = CancelToken::new();
    let worker_cancel = cancel.clone();
    let worker = thread::spawn(move || service().list(&connection, "/", true, &worker_cancel));
    ready_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let start = Instant::now();
    cancel.cancel();
    assert_eq!(
        worker.join().unwrap().unwrap_err().kind,
        AppErrorKind::Cancelled
    );
    assert!(start.elapsed() < Duration::from_secs(1));
    server.join().unwrap();
}

#[test]
fn ftp_uses_control_peer_for_pasv_and_parses_mlsd() {
    use std::io::{BufRead, BufReader};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let data = TcpListener::bind("127.0.0.1:0").unwrap();
    let data_port = data.local_addr().unwrap().port();
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream.write_all(b"220 fixture\r\n").unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut data_connection = None;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap() == 0 {
                break;
            }
            if line.starts_with("USER ") {
                stream.write_all(b"331 password\r\n").unwrap();
            } else if line.starts_with("PASS ") {
                stream.write_all(b"230 accepted\r\n").unwrap();
            } else if line.starts_with("CWD ") {
                stream.write_all(b"250 okay\r\n").unwrap();
            } else if line.starts_with("PASV") {
                write!(
                    stream,
                    "227 Entering Passive Mode (192,0,2,123,{},{})\r\n",
                    data_port / 256,
                    data_port % 256
                )
                .unwrap();
                let (socket, _) = data.accept().unwrap();
                data_connection = Some(socket);
            } else if line.starts_with("MLSD") {
                stream.write_all(b"150 listing\r\n").unwrap();
                let mut socket = data_connection.take().unwrap();
                socket.write_all(b"type=file;size=12;modify=20260101010203; sample.txt\r\ntype=dir;modify=20260101010203; folder\r\n").unwrap();
                drop(socket);
                stream.write_all(b"226 complete\r\n").unwrap();
            } else {
                panic!("Unexpected command {line:?}");
            }
        }
    });
    let mut connection = RemoteConnection::new("fixture", RemoteProtocol::Ftp, "127.0.0.1");
    connection.port = port;
    let entries = service()
        .list(&connection, "/", true, &CancelToken::new())
        .unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].size_bytes, Some(12));
    assert_eq!(entries[1].name, "folder");
    assert!(entries[1].is_dir);
    server.join().unwrap();
}
