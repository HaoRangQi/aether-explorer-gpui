//! Requests written by the Finder service into the application's inbox.
use anyhow::{Context, Result, bail};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const MAX_REQUEST_BYTES: u64 = 1024 * 1024;
const MAX_PATHS: usize = 32;
const MAX_REQUESTS_PER_POLL: usize = 8;

pub(crate) fn pending_requests(inbox: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(inbox) else {
        return Vec::new();
    };
    let mut requests = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file() && path.extension().and_then(|value| value.to_str()) == Some("json")
        })
        .collect::<Vec<_>>();
    requests.sort();
    requests.truncate(MAX_REQUESTS_PER_POLL);
    requests
}

pub(crate) fn parse_request(path: &Path) -> Result<Vec<PathBuf>> {
    let metadata = std::fs::metadata(path)
        .with_context(|| format!("Finder request cannot be read: {}", path.display()))?;
    if metadata.len() > MAX_REQUEST_BYTES {
        let _ = std::fs::remove_file(path);
        bail!("Finder request is too large");
    }
    let bytes = std::fs::read(path)?;
    let _ = std::fs::remove_file(path);
    let payload: serde_json::Value =
        serde_json::from_slice(&bytes).context("Finder request is not valid JSON")?;
    let entries = payload["paths"]
        .as_array()
        .context("Finder request has no paths")?;
    if entries.len() > MAX_PATHS {
        bail!("Finder request has too many paths");
    }
    let mut seen = BTreeSet::new();
    let mut paths = Vec::new();
    for entry in entries {
        let path = PathBuf::from(entry.as_str().context("Finder request path is not text")?);
        if !path.is_absolute() {
            bail!("Finder request path is not absolute");
        }
        let path = path.canonicalize().unwrap_or(path);
        if seen.insert(path.clone()) {
            paths.push(path);
        }
    }
    if paths.is_empty() {
        bail!("Finder request has no paths");
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_and_removes_a_request_and_deduplicates_paths() {
        let root = tempfile::tempdir().unwrap();
        let request = root.path().join("request.json");
        let file = root.path().join("selected file.txt");
        std::fs::write(&file, b"x").unwrap();
        std::fs::write(
            &request,
            serde_json::to_vec(&json!({
                "paths": [file.to_str().unwrap(), file.to_str().unwrap()]
            }))
            .unwrap(),
        )
        .unwrap();
        let paths = parse_request(&request).unwrap();
        assert_eq!(paths, vec![file.canonicalize().unwrap()]);
        assert!(!request.exists());
    }

    #[test]
    fn rejects_relative_and_excessive_paths_and_removes_the_request() {
        let root = tempfile::tempdir().unwrap();
        let request = root.path().join("relative.json");
        std::fs::write(&request, br#"{"paths":["relative.txt"]}"#).unwrap();
        assert!(parse_request(&request).is_err());
        assert!(!request.exists());

        let request = root.path().join("many.json");
        let paths = (0..33).map(|_| "/tmp".to_string()).collect::<Vec<_>>();
        std::fs::write(
            &request,
            serde_json::to_vec(&json!({"paths": paths})).unwrap(),
        )
        .unwrap();
        assert!(parse_request(&request).is_err());
        assert!(!request.exists());
    }

    #[test]
    fn pending_requests_only_lists_json_files() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("a.json"), b"{}").unwrap();
        std::fs::write(root.path().join("b.txt"), b"{}").unwrap();
        std::fs::create_dir(root.path().join("c.json")).unwrap();
        assert_eq!(
            pending_requests(root.path()),
            vec![root.path().join("a.json")]
        );
    }
}
