//! 用有界的系统查询核实挂载身份，强制弹出时避免再次 stat 无响应的挂载目录。
use super::*;
use quick_xml::{Reader, events::Event};
use std::{
    collections::HashMap,
    io::{Read, Seek, SeekFrom},
    process::Stdio,
    time::{Duration, Instant},
};

pub fn force_eject_confirmed(expected: &VolumeInfo) -> Result<()> {
    if !can_force_eject(expected) {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "Only a verified external volume can be force-ejected",
        ));
    }
    #[cfg(feature = "test-support")]
    if let Some(result) = super::testing::capture_force(expected) {
        return result;
    }
    validate_info(expected, &disk_info(expected, Duration::from_secs(10))?)?;
    let mut eject = Command::new("/usr/sbin/diskutil");
    eject.args(["eject", "force"]).arg(&expected.mount_source);
    run_bounded(eject, Duration::from_secs(20)).map(|_| ())
}

/// 面板、确认框与执行路径共用已缓存的资格，不在绘制时访问磁盘。
pub fn can_force_eject(volume: &VolumeInfo) -> bool {
    volume.can_eject && volume.is_external && has_device_identity(volume)
}

pub(super) fn has_device_identity(volume: &VolumeInfo) -> bool {
    !volume.is_root
        && volume.path.parent() == Some(Path::new("/Volumes"))
        && volume.eject_uuid.as_ref().is_some_and(|id| !id.is_empty())
        && volume
            .mount_source
            .strip_prefix("/dev/disk")
            .is_some_and(|id| {
                id.split('s')
                    .all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            })
}

fn disk_info(volume: &VolumeInfo, timeout: Duration) -> Result<HashMap<String, String>> {
    let mut query = Command::new("/usr/sbin/diskutil");
    query.args(["info", "-plist"]).arg(&volume.mount_source);
    parse_info(&run_bounded(query, timeout)?)
}

pub(super) fn validate_image_mount(volume: &VolumeInfo) -> Result<()> {
    if has_device_identity(volume)
        && ejectable_mount_matches(volume, &disk_info(volume, Duration::from_secs(2))?)
    {
        Ok(())
    } else {
        Err(AppError::new(
            AppErrorKind::SourceChanged,
            "The mounted disk image changed",
        ))
    }
}

fn ejectable_mount_matches(volume: &VolumeInfo, info: &HashMap<String, String>) -> bool {
    info.get("Ejectable").map(String::as_str) == Some("true") && matches_mount(volume, info).is_ok()
}

fn validate_info(expected: &VolumeInfo, info: &HashMap<String, String>) -> Result<()> {
    if !can_force_eject(expected) {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "This is not a verified external disk",
        ));
    }
    matches_mount(expected, info)
}

fn matches_mount(expected: &VolumeInfo, info: &HashMap<String, String>) -> Result<()> {
    if info.get("Internal").map(String::as_str) != Some("false") {
        return Err(AppError::new(
            AppErrorKind::InvalidPath,
            "This is not a verified external disk",
        ));
    }
    if info
        .get("VolumeUUID")
        .zip(expected.eject_uuid.as_ref())
        .is_none_or(|(actual, expected)| !actual.eq_ignore_ascii_case(expected))
        || info.get("DeviceNode") != Some(&expected.mount_source)
        || info.get("MountPoint").map(Path::new) != Some(expected.path.as_path())
        // macOS 可只返回 MountPoint，卸载后它为空。始终核对完整挂载点，
        // 若系统还给出了 Mounted，则它也必须明确为真。
        || info.get("Mounted").is_some_and(|flag| flag != "true")
    {
        return Err(AppError::new(
            AppErrorKind::SourceChanged,
            "The mounted disk changed. Refresh Storage and select it again.",
        ));
    }
    Ok(())
}

fn parse_info(xml: &[u8]) -> Result<HashMap<String, String>> {
    let mut reader = Reader::from_reader(xml);
    let mut depth = 0usize;
    let mut key = None;
    let mut values = HashMap::new();
    loop {
        let event = reader
            .read_event()
            .map_err(|error| AppError::internal(error.to_string()))?;
        match event {
            Event::Start(tag) if depth == 2 && tag.name().as_ref() == b"key" => {
                key = Some(
                    reader
                        .read_text(tag.name())
                        .map_err(|error| AppError::internal(error.to_string()))?
                        .into_owned(),
                );
            }
            Event::Start(tag)
                if depth == 2 && matches!(tag.name().as_ref(), b"string" | b"integer") =>
            {
                let value = reader
                    .read_text(tag.name())
                    .map_err(|error| AppError::internal(error.to_string()))?;
                if let Some(key) = key.take() {
                    let value = quick_xml::escape::unescape(&value)
                        .map_err(|error| AppError::internal(error.to_string()))?
                        .into_owned();
                    if values.insert(key, value).is_some() {
                        return Err(AppError::internal("Duplicate disk metadata key"));
                    }
                }
            }
            Event::Empty(tag)
                if depth == 2 && matches!(tag.name().as_ref(), b"true" | b"false") =>
            {
                if let Some(key) = key.take()
                    && values
                        .insert(
                            key,
                            String::from_utf8_lossy(tag.name().as_ref()).into_owned(),
                        )
                        .is_some()
                {
                    return Err(AppError::internal("Duplicate disk metadata key"));
                }
            }
            Event::Start(_) => {
                if depth == 2 {
                    key = None;
                }
                depth += 1;
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(values)
}

fn run_bounded(mut command: Command, timeout: Duration) -> Result<Vec<u8>> {
    let mut output = tempfile::tempfile().map_err(|e| AppError::internal(e.to_string()))?;
    let mut errors = tempfile::tempfile().map_err(|e| AppError::internal(e.to_string()))?;
    let stdout = output
        .try_clone()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let stderr = errors
        .try_clone()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .spawn()
        .map_err(|e| AppError::internal(format!("Disk service could not start: {e}")))?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|e| AppError::internal(e.to_string()))?
        {
            break status;
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            // 回收进程不占据恢复调用；超时不代表磁盘仲裁请求已撤销。
            let _ = std::thread::Builder::new()
                .name("aether-disk-reaper".into())
                .spawn(move || {
                    let _ = child.wait();
                });
            return Err(AppError::new(AppErrorKind::Busy, "磁盘未在时限内响应，弹出结果尚未确认。请勿拔出磁盘，可稍后刷新存储状态。 / Disk response timed out; removal is not confirmed. Do not unplug it.").with_code("volume.eject_timeout"));
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    if !status.success() {
        errors
            .seek(SeekFrom::Start(0))
            .map_err(|e| AppError::internal(e.to_string()))?;
        let mut text = String::new();
        errors
            .take(4096)
            .read_to_string(&mut text)
            .map_err(|e| AppError::internal(e.to_string()))?;
        return Err(AppError::new(
            AppErrorKind::Busy,
            format!(
                "磁盘弹出未完成 / Disk ejection failed ({status}): {}",
                text.trim()
            ),
        ));
    }
    output
        .seek(SeekFrom::Start(0))
        .map_err(|e| AppError::internal(e.to_string()))?;
    let mut bytes = Vec::new();
    output
        .take(1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| AppError::internal(e.to_string()))?;
    if bytes.len() > 1024 * 1024 {
        return Err(AppError::internal("Disk metadata exceeds its limit"));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests;
