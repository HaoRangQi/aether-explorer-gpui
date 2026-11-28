use aether_platform_macos::{
    AppPaths,
    diagnostics::{
        acknowledge_crash, install_panic_hook, latest_crash, read_latest_crash, take_previous_crash,
    },
    metadata::media_metadata,
};
use std::{
    ffi::OsStr,
    fs,
    io::Write,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::Path,
    process::Command,
};

const SENTINEL: &str = "SYNTHETIC_API_TOKEN_DO_NOT_RECORD_3971";

fn paths(profile: &Path) -> AppPaths {
    AppPaths::from_profile(Path::new("/Users/synthetic-fixture"), profile).unwrap()
}

fn crash(profile: &Path) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "panic_fixture_child", "--nocapture"])
        .env("AETHER_TEST_CRASH_PROFILE", profile)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(101));
    assert!(!String::from_utf8_lossy(&output.stdout).contains(SENTINEL));
    assert!(!String::from_utf8_lossy(&output.stderr).contains(SENTINEL));
}

#[test]
fn panic_fixture_child() {
    if let Some(profile) = std::env::var_os("AETHER_TEST_CRASH_PROFILE") {
        std::panic::set_hook(Box::new(|_| eprintln!("{SENTINEL}")));
        let app_paths = paths(Path::new(&profile));
        let result = install_panic_hook(&app_paths);
        if std::env::var_os("AETHER_TEST_EXPECT_INSTALL_FAILURE").is_some() {
            assert!(result.is_err());
            return;
        }
        result.unwrap();
        if std::env::var_os("AETHER_TEST_CRASH_WRITE_FAILURE").is_some() {
            fs::remove_dir(&app_paths.logs).unwrap();
            fs::write(&app_paths.logs, b"directory replaced by a fixture file").unwrap();
        }
        panic!("{SENTINEL} /Users/private-person/private-document.txt");
    }
}

#[test]
fn png_metadata_uses_native_properties_for_unicode_and_non_utf8_paths() {
    let temp = tempfile::tempdir().unwrap();
    for name in [
        OsStr::new("预览 空格.png"),
        OsStr::from_bytes(b"image-\xff.png"),
    ] {
        let path = temp.path().join(name);
        let image = image::RgbaImage::from_pixel(13, 7, image::Rgba([10, 20, 30, 255]));
        let mut png = std::io::Cursor::new(Vec::new());
        image.write_to(&mut png, image::ImageFormat::Png).unwrap();
        if let Err(error) = fs::write(&path, png.into_inner()) {
            // APFS rejects byte-invalid names. Other filesystems exercise the native URL path.
            assert_eq!(error.raw_os_error(), Some(libc::EILSEQ));
            assert!(media_metadata(&path).is_err());
            continue;
        }
        let metadata = media_metadata(&path).unwrap();
        assert_eq!((metadata.width, metadata.height), (Some(13), Some(7)));
        assert_eq!(metadata.duration_seconds, None);
    }
}

#[test]
fn metadata_reports_bad_missing_and_relative_sources() {
    let temp = tempfile::tempdir().unwrap();
    let broken = temp.path().join("broken.mov");
    fs::write(&broken, b"not a media file").unwrap();
    assert!(media_metadata(&broken).is_err());
    assert!(media_metadata(&temp.path().join("absent.png")).is_err());
    assert!(media_metadata(Path::new("relative.png")).is_err());
    assert!(media_metadata(temp.path()).is_err());
}

#[test]
fn local_video_metadata_includes_duration_and_rotated_display_dimensions() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("合成 视频.mp4");
    fs::write(&path, include_bytes!("fixtures/tiny-rotated.mp4")).unwrap();
    let metadata = media_metadata(&path).unwrap();
    assert_eq!((metadata.width, metadata.height), (Some(18), Some(32)));
    assert!((metadata.duration_seconds.unwrap() - 1.0).abs() < 0.01);
}

#[test]
fn audio_metadata_keeps_missing_video_dimensions_absent() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("silence.wav");
    let mut wav = Vec::from(&b"RIFF"[..]);
    wav.extend_from_slice(&8036u32.to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&8000u32.to_le_bytes());
    wav.extend_from_slice(&8000u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&8u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&8000u32.to_le_bytes());
    wav.resize(8044, 128);
    fs::write(&path, wav).unwrap();
    let metadata = media_metadata(&path).unwrap();
    assert_eq!((metadata.width, metadata.height), (None, None));
    assert!((metadata.duration_seconds.unwrap() - 1.0).abs() < 0.01);
}

#[test]
fn crash_notice_requires_acknowledgement_and_a_new_crash_reappears() {
    let temp = tempfile::tempdir().unwrap();
    let app_paths = paths(temp.path());
    assert_eq!(take_previous_crash(&app_paths).unwrap(), None);
    assert_eq!(latest_crash(&app_paths).unwrap(), None);
    crash(temp.path());
    let first = take_previous_crash(&app_paths).unwrap().unwrap();
    assert_eq!(
        take_previous_crash(&app_paths).unwrap(),
        Some(first.clone())
    );
    assert_eq!(latest_crash(&app_paths).unwrap(), Some(first.path.clone()));
    assert!(!first.message.contains(SENTINEL));
    assert!(!first.message.contains("private-person"));
    let body = fs::read_to_string(&first.path).unwrap();
    assert!(!body.contains(SENTINEL));
    assert!(!body.contains("/Users/"));
    assert_eq!(
        fs::metadata(&first.path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        fs::metadata(&app_paths.logs).unwrap().permissions().mode() & 0o777,
        0o700
    );
    acknowledge_crash(&app_paths, &first.record_id).unwrap();
    assert_eq!(
        fs::metadata(app_paths.logs.join("panic.seen"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    assert_eq!(take_previous_crash(&app_paths).unwrap(), None);
    assert_eq!(read_latest_crash(&app_paths).unwrap(), Some(first.clone()));
    crash(temp.path());
    let second = take_previous_crash(&app_paths).unwrap().unwrap();
    assert_ne!(first.record_id, second.record_id);
    acknowledge_crash(&app_paths, &first.record_id).unwrap();
    assert!(take_previous_crash(&app_paths).unwrap().is_some());
}

#[test]
fn crash_rotation_and_tail_reads_are_bounded() {
    let temp = tempfile::tempdir().unwrap();
    let app_paths = paths(temp.path());
    for _ in 0..7 {
        crash(temp.path());
    }
    let notice = read_latest_crash(&app_paths).unwrap().unwrap();
    let files: Vec<_> = fs::read_dir(&app_paths.logs)
        .unwrap()
        .map(|entry| entry.unwrap())
        .collect();
    assert_eq!(
        files
            .iter()
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".log"))
            .count(),
        4
    );
    assert!(
        files
            .iter()
            .all(|entry| entry.metadata().unwrap().len() <= 4096)
    );
    let record = fs::read(&notice.path).unwrap();
    let mut file = fs::File::create(&notice.path).unwrap();
    file.write_all(&vec![b'x'; 2 * 1024 * 1024]).unwrap();
    file.write_all(b"\n").unwrap();
    file.write_all(&record).unwrap();
    drop(file);
    assert_eq!(
        read_latest_crash(&app_paths).unwrap().unwrap().record_id,
        notice.record_id
    );
    fs::write(&notice.path, vec![b'x'; 2 * 1024 * 1024]).unwrap();
    assert!(read_latest_crash(&app_paths).is_err());
}

#[test]
fn diagnostics_reject_symlinked_logs_and_surface_read_errors() {
    let temp = tempfile::tempdir().unwrap();
    let app_paths = paths(temp.path());
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), &app_paths.logs).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "panic_fixture_child", "--nocapture"])
        .env("AETHER_TEST_CRASH_PROFILE", temp.path())
        .env("AETHER_TEST_EXPECT_INSTALL_FAILURE", "1")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(read_latest_crash(&app_paths).is_err());
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn failed_hook_write_exits_normally_without_payload_or_recursive_panic() {
    let temp = tempfile::tempdir().unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "panic_fixture_child", "--nocapture"])
        .env("AETHER_TEST_CRASH_PROFILE", temp.path())
        .env("AETHER_TEST_CRASH_WRITE_FAILURE", "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(101));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("could not write its private crash record"));
    assert!(!stderr.contains(SENTINEL));
    assert!(!String::from_utf8_lossy(&output.stdout).contains(SENTINEL));
}

#[test]
fn empty_unreadable_or_untrusted_crash_records_have_distinct_results() {
    let temp = tempfile::tempdir().unwrap();
    let app_paths = paths(temp.path());
    fs::create_dir(&app_paths.logs).unwrap();
    let log = app_paths.logs.join("panic.log");
    fs::write(&log, b"").unwrap();
    assert_eq!(read_latest_crash(&app_paths).unwrap(), None);
    crash(temp.path());
    fs::set_permissions(&log, fs::Permissions::from_mode(0o0)).unwrap();
    let unreadable = read_latest_crash(&app_paths);
    fs::set_permissions(&log, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(
        matches!(unreadable, Err(error) if error.kind == aether_core::AppErrorKind::PermissionDenied)
    );
    let mut record: serde_json::Value = serde_json::from_slice(&fs::read(&log).unwrap()).unwrap();
    record["payload"] = serde_json::Value::String(SENTINEL.into());
    fs::write(&log, serde_json::to_vec(&record).unwrap()).unwrap();
    let error = read_latest_crash(&app_paths).unwrap_err();
    assert!(!error.to_string().contains(SENTINEL));
    assert!(acknowledge_crash(&app_paths, "../../outside").is_err());
}

#[test]
fn symlinked_and_oversized_acknowledgements_are_never_consumed() {
    let temp = tempfile::tempdir().unwrap();
    let app_paths = paths(temp.path());
    crash(temp.path());
    let outside = temp.path().join("private-source");
    fs::write(&outside, SENTINEL).unwrap();
    let seen = app_paths.logs.join("panic.seen");
    std::os::unix::fs::symlink(&outside, &seen).unwrap();
    assert!(take_previous_crash(&app_paths).is_err());
    fs::remove_file(&seen).unwrap();
    fs::write(&seen, vec![b'x'; 1024]).unwrap();
    assert!(
        matches!(take_previous_crash(&app_paths), Err(error) if error.kind == aether_core::AppErrorKind::ResourceLimit)
    );
    assert_eq!(fs::read_to_string(&outside).unwrap(), SENTINEL);
}

#[test]
fn interrupted_rotation_keeps_the_last_completed_crash_visible() {
    let temp = tempfile::tempdir().unwrap();
    let app_paths = paths(temp.path());
    crash(temp.path());
    let original = read_latest_crash(&app_paths).unwrap().unwrap();
    let rotated = app_paths.logs.join("panic.1.log");
    fs::rename(&original.path, &rotated).unwrap();
    let recovered = take_previous_crash(&app_paths).unwrap().unwrap();
    assert_eq!(recovered.record_id, original.record_id);
    assert_eq!(recovered.path, rotated);
    acknowledge_crash(&app_paths, &recovered.record_id).unwrap();
    assert_eq!(take_previous_crash(&app_paths).unwrap(), None);
}
