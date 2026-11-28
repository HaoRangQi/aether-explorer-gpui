use super::*;
use quick_xml::{Reader, events::Event};
use reqwest::{
    Method,
    blocking::Client,
    header::{CONTENT_TYPE, LOCATION},
};
use std::io::Read;
use url::Url;

const MAX_BYTES: usize = 16 * 1024 * 1024;
const MAX_ENTRIES: usize = 100_000;

pub(super) fn endpoint(connection: &RemoteConnection, path: &str) -> Result<Url> {
    let scheme = if connection.protocol == RemoteProtocol::WebDavHttps {
        "https"
    } else {
        "http"
    };
    let host = if connection.host.contains(':') && !connection.host.starts_with('[') {
        format!("[{}]", connection.host)
    } else {
        connection.host.clone()
    };
    let mut url = Url::parse(&format!("{scheme}://{host}:{}", connection.port))
        .map_err(|_| invalid("Invalid WebDAV origin"))?;
    {
        let mut segments = url
            .path_segments_mut()
            .map_err(|_| invalid("Invalid WebDAV path"))?;
        segments.clear();
        for segment in path.split('/').filter(|s| !s.is_empty()) {
            segments.push(segment);
        }
        segments.push("");
    }
    Ok(url)
}

pub(super) fn list(
    service: &RemoteService,
    connection: &RemoteConnection,
    path: &str,
    deadline: &Deadline,
    credential: RequestCredential,
) -> Result<Vec<RemoteEntry>> {
    let mut url = endpoint(connection, path)?;
    let origin = url.origin();
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(deadline.step()?)
        .timeout(deadline.remaining()?)
        .build()
        .map_err(|_| network("Could not initialize WebDAV client"))?;
    let secret = credential.resolve(service, connection)?;
    let mut response = None;
    for redirect in 0..=5 {
        deadline.check()?;
        let mut request=client.request(Method::from_bytes(b"PROPFIND").expect("fixed HTTP method"),url.clone()).timeout(deadline.remaining()?).header("Depth","1").header(CONTENT_TYPE,"application/xml; charset=utf-8").body(r#"<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getcontentlength/><d:getlastmodified/></d:prop></d:propfind>"#);
        if !connection.username.is_empty() || secret.is_some() {
            request = request.basic_auth(
                &connection.username,
                secret.as_ref().map(|s| s.expose_secret()),
            );
        }
        let result = request
            .send()
            .map_err(|_| network("WebDAV request failed or timed out"))?;
        if result.status().is_redirection() {
            if redirect == 5 {
                return Err(network("Too many WebDAV redirects"));
            }
            let location = result
                .headers()
                .get(LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| network("WebDAV redirect has no valid Location"))?;
            let next = url
                .join(location)
                .map_err(|_| network("Invalid WebDAV redirect URL"))?;
            if next.origin() != origin || next.username() != "" || next.password().is_some() {
                return Err(network("WebDAV redirect to another origin was refused"));
            }
            url = next;
            continue;
        }
        if result.status().as_u16() == 401 || result.status().as_u16() == 403 {
            return Err(AppError::new(
                AppErrorKind::Authentication,
                "WebDAV authentication was refused",
            ));
        }
        if !result.status().is_success() {
            return Err(network(&format!(
                "WebDAV returned HTTP {}",
                result.status().as_u16()
            )));
        }
        response = Some(result);
        break;
    }
    let mut response = response.ok_or_else(|| network("WebDAV returned no response"))?;
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        deadline.check()?;
        let count = response
            .read(&mut buffer)
            .map_err(|_| network("WebDAV body read failed or timed out"))?;
        if count == 0 {
            break;
        }
        if bytes.len() + count > MAX_BYTES {
            return Err(AppError::new(
                AppErrorKind::ResourceLimit,
                "WebDAV response exceeds 16 MiB",
            ));
        }
        bytes.extend_from_slice(&buffer[..count]);
    }
    parse(&bytes, &url, path, deadline)
}

#[derive(Default)]
struct Properties {
    is_dir: bool,
    size: Option<u64>,
    modified: Option<Timestamp>,
    status: String,
}
#[derive(Default)]
struct Response {
    href: String,
    properties: Properties,
}

fn parse(bytes: &[u8], url: &Url, path: &str, deadline: &Deadline) -> Result<Vec<RemoteEntry>> {
    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(true);
    let mut current: Option<Response> = None;
    let mut props: Option<Properties> = None;
    let mut field = Vec::new();
    let mut output = Vec::new();
    let mut count = 0;
    let mut seen = std::collections::HashSet::new();
    loop {
        deadline.check()?;
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let name = event.local_name();
                field = name.as_ref().to_vec();
                match name.as_ref() {
                    b"response" => {
                        count += 1;
                        if count > MAX_ENTRIES {
                            return Err(AppError::new(
                                AppErrorKind::ResourceLimit,
                                "WebDAV response exceeds 100,000 entries",
                            ));
                        }
                        current = Some(Response::default());
                    }
                    b"propstat" => props = Some(Properties::default()),
                    b"collection" => {
                        if let Some(p) = &mut props {
                            p.is_dir = true;
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(event)) => {
                if event.local_name().as_ref() == b"collection"
                    && let Some(p) = &mut props
                {
                    p.is_dir = true;
                }
            }
            Ok(Event::Text(text)) => {
                let decoded = text
                    .decode()
                    .map_err(|_| invalid("WebDAV XML contains invalid text"))?;
                let text = quick_xml::escape::unescape(&decoded)
                    .map_err(|_| invalid("WebDAV XML contains an invalid entity"))?;
                match field.as_slice() {
                    b"href" => {
                        if let Some(r) = &mut current {
                            r.href.push_str(&text);
                        }
                    }
                    b"status" => {
                        if let Some(p) = &mut props {
                            p.status.push_str(&text);
                        }
                    }
                    b"getcontentlength" => {
                        if let Some(p) = &mut props {
                            p.size = Some(
                                text.parse()
                                    .map_err(|_| invalid("Invalid WebDAV content length"))?,
                            );
                        }
                    }
                    b"getlastmodified" => {
                        if let Some(p) = &mut props {
                            p.modified = chrono::DateTime::parse_from_rfc2822(&text)
                                .ok()
                                .map(|d| Timestamp(d.timestamp() as i128 * 1_000_000_000));
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::GeneralRef(reference)) => {
                if field == b"href" {
                    let name = reference
                        .decode()
                        .map_err(|_| invalid("Invalid XML reference"))?;
                    let value = match reference
                        .resolve_char_ref()
                        .map_err(|_| invalid("Invalid XML character reference"))?
                    {
                        Some(character) => character.to_string(),
                        None => quick_xml::escape::resolve_xml_entity(&name)
                            .ok_or_else(|| invalid("Unknown XML entity"))?
                            .to_owned(),
                    };
                    if let Some(response) = &mut current {
                        response.href.push_str(&value);
                    }
                }
            }
            Ok(Event::End(event)) => {
                match event.local_name().as_ref() {
                    b"propstat" => {
                        if let (Some(p), Some(r)) = (props.take(), current.as_mut())
                            && p.status
                                .split_whitespace()
                                .nth(1)
                                .is_some_and(|s| s.starts_with('2'))
                        {
                            r.properties.is_dir |= p.is_dir;
                            r.properties.size = p.size.or(r.properties.size);
                            r.properties.modified = p.modified.or(r.properties.modified);
                            r.properties.status = p.status;
                        }
                    }
                    b"response" => {
                        if let Some(r) = current.take()
                            && !r.properties.status.is_empty()
                            && let Some(entry) = entry(r, url, path)?
                            && seen.insert(entry.path.clone())
                        {
                            output.push(entry);
                        }
                    }
                    _ => {}
                }
                field.clear();
            }
            Ok(Event::DocType(_)) => {
                return Err(invalid("WebDAV XML document types are not supported"));
            }
            Ok(Event::Eof) => break,
            Err(_) => return Err(invalid("Malformed WebDAV XML")),
            _ => {}
        }
    }
    Ok(output)
}

fn entry(response: Response, base: &Url, parent: &str) -> Result<Option<RemoteEntry>> {
    let url = base
        .join(&response.href)
        .map_err(|_| invalid("Invalid WebDAV href"))?;
    if url.origin() != base.origin() {
        return Err(invalid("WebDAV href points to another origin"));
    }
    let decoded = decode_path(url.path())?;
    let path = normalize_path(&decoded)?;
    if path == parent {
        return Ok(None);
    }
    let Some((prefix, name)) = path.rsplit_once('/') else {
        return Ok(None);
    };
    let prefix = if prefix.is_empty() { "/" } else { prefix };
    if prefix != parent || name.is_empty() {
        return Ok(None);
    }
    Ok(Some(RemoteEntry {
        name: name.into(),
        path,
        is_dir: response.properties.is_dir,
        is_symlink: false,
        size_bytes: response.properties.size,
        modified: response.properties.modified,
    }))
}

fn decode_path(value: &str) -> Result<String> {
    let mut output = Vec::new();
    let mut bytes = value.as_bytes().iter().copied();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let a = bytes
                .next()
                .and_then(|b| (b as char).to_digit(16))
                .ok_or_else(|| invalid("Invalid percent encoding"))?;
            let b = bytes
                .next()
                .and_then(|b| (b as char).to_digit(16))
                .ok_or_else(|| invalid("Invalid percent encoding"))?;
            output.push((a * 16 + b) as u8);
        } else {
            output.push(byte);
        }
    }
    String::from_utf8(output).map_err(|_| invalid("Remote filename is not valid UTF-8"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base_path_is_encoded_once() {
        let mut c = RemoteConnection::new("dav", RemoteProtocol::WebDavHttps, "::1");
        c.base_path = "/dav/root".into();
        let url = endpoint(&c, "/dav/root/a %20中").unwrap();
        assert_eq!(url.path(), "/dav/root/a%20%2520%E4%B8%AD/");
    }
    #[test]
    fn href_xml_entities_are_preserved_in_the_filename() {
        let bytes=br#"<D:multistatus xmlns:D="DAV:"><D:response><D:href>/a&amp;b.txt</D:href><D:propstat><D:prop><D:getcontentlength>1</D:getcontentlength></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response></D:multistatus>"#;
        let entries = parse(
            bytes,
            &Url::parse("https://fixture.invalid/").unwrap(),
            "/",
            &Deadline::new(Duration::from_secs(1), CancelToken::new()),
        )
        .unwrap();
        assert_eq!(entries[0].name, "a&b.txt");
    }
}
