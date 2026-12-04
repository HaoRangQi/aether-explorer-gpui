//! Magpie 本机网关发现；只读取公开端口，不读取网关私钥。
use crate::{AppError, AppErrorKind, CancelToken, Result};
use serde::Deserialize;
use std::{io::Read, path::Path, time::Duration};

pub const APP_LABEL: &str = "magpie-aether-explorer";
pub const DEFAULT_PORT: u16 = 3425;

pub fn discover(config_dir: &Path, cancel: &CancelToken) -> Result<String> {
    let port = port(config_dir)?;
    probe(port, cancel)
}

fn port(config_dir: &Path) -> Result<u16> {
    #[derive(Deserialize)]
    struct Settings {
        port: Option<u16>,
    }
    let path = config_dir.join("magpie/settings.json");
    let file = match std::fs::File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(DEFAULT_PORT),
        Err(error) => return Err(AppError::from_io(&error, &path)),
    };
    let settings: Settings = serde_json::from_reader(file.take(1024 * 1024)).map_err(|_| {
        AppError::new(AppErrorKind::InvalidPath, "Invalid Magpie settings")
            .with_code("ai.magpie_config")
    })?;
    match settings.port.unwrap_or(DEFAULT_PORT) {
        0 => Err(
            AppError::new(AppErrorKind::InvalidPath, "Invalid Magpie port")
                .with_code("ai.magpie_config"),
        ),
        port => Ok(port),
    }
}

fn probe(port: u16, cancel: &CancelToken) -> Result<String> {
    cancel.check()?;
    let base = format!("http://127.0.0.1:{port}");
    let unavailable = || {
        AppError::new(AppErrorKind::Network, "Magpie gateway is unavailable")
            .with_code("ai.magpie_unavailable")
    };
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(3))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| unavailable())?;
    let response = client
        .get(format!("{base}/api/hello"))
        .send()
        .map_err(|_| unavailable())?;
    cancel.check()?;
    if !response.status().is_success() {
        return Err(unavailable());
    }
    let value: serde_json::Value =
        serde_json::from_reader(response.take(64 * 1024)).map_err(|_| unavailable())?;
    if value.get("name").and_then(|value| value.as_str()) != Some("magpie") {
        return Err(unavailable());
    }
    Ok(format!("{base}/v1"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_only_port_and_uses_documented_default() {
        let temp = tempfile::tempdir().unwrap();
        assert_eq!(port(temp.path()).unwrap(), DEFAULT_PORT);
        std::fs::create_dir(temp.path().join("magpie")).unwrap();
        let path = temp.path().join("magpie/settings.json");
        for (text, expected) in [
            ("{}", DEFAULT_PORT),
            (r#"{"port":12345,"privateKey":"ignored"}"#, 12345),
        ] {
            std::fs::write(&path, text).unwrap();
            assert_eq!(port(temp.path()).unwrap(), expected);
        }
        for text in [r#"{"port":0}"#, r#"{"port":70000}"#, "invalid"] {
            std::fs::write(&path, text).unwrap();
            assert!(port(temp.path()).is_err());
        }
    }
}
