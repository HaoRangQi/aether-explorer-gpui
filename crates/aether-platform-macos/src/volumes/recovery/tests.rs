use super::*;

fn fixture() -> (VolumeInfo, HashMap<String, String>) {
    let volume = VolumeInfo {
        name: "Archive".into(),
        path: "/Volumes/Archive & Work".into(),
        filesystem: "apfs".into(),
        total_bytes: 1024,
        available_bytes: 512,
        read_only: false,
        is_root: false,
        is_external: true,
        can_eject: true,
        mount_source: "/dev/disk99s1".into(),
        mount_identity: None,
        eject_uuid: Some("ABC-123".into()),
    };
    let xml = br#"<?xml version="1.0"?><plist><dict><key>VolumeUUID</key><string>abc-123</string><key>DeviceNode</key><string>/dev/disk99s1</string><key>MountPoint</key><string>/Volumes/Archive &amp; Work</string><key>Internal</key><false/><key>Mounted</key><true/><key>Nested</key><dict><key>Internal</key><true/></dict></dict></plist>"#;
    (volume, parse_info(xml).unwrap())
}

#[test]
fn forced_eject_requires_same_uuid_device_and_external_mount() {
    let (volume, info) = fixture();
    validate_info(&volume, &info).unwrap();
    for (key, value) in [
        ("VolumeUUID", "replacement"),
        ("DeviceNode", "/dev/disk2s1"),
        ("MountPoint", "/"),
        ("Mounted", "false"),
        ("Internal", "true"),
    ] {
        let mut changed = info.clone();
        changed.insert(key.into(), value.into());
        assert!(validate_info(&volume, &changed).is_err(), "{key}");
    }
    let mut root = volume.clone();
    root.is_root = true;
    assert!(validate_info(&root, &info).is_err());
    let mut internal = volume.clone();
    internal.is_external = false;
    assert!(validate_info(&internal, &info).is_err());
    let mut unknown = volume;
    unknown.eject_uuid = None;
    assert!(validate_info(&unknown, &info).is_err());
}

#[test]
fn invalid_or_duplicate_disk_metadata_is_rejected() {
    assert!(
        parse_info(
            b"<plist><dict><key>Internal</key><false/><key>Internal</key><true/></dict></plist>"
        )
        .is_err()
    );
    assert!(parse_info(b"<plist><dict><key>VolumeUUID</key><string>broken</dict>").is_err());
    let (volume, _) = fixture();
    assert!(validate_info(&volume, &HashMap::new()).is_err());
}

#[test]
fn system_command_returns_success_failure_and_timeout_without_ejecting_a_disk() {
    let mut success = Command::new("/usr/bin/printf");
    success.arg("result");
    assert_eq!(
        run_bounded(success, Duration::from_secs(1)).unwrap(),
        b"result"
    );
    assert!(run_bounded(Command::new("/usr/bin/false"), Duration::from_secs(1)).is_err());
    let mut sleeping = Command::new("/bin/sleep");
    sleeping.arg("10");
    let start = Instant::now();
    let error = run_bounded(sleeping, Duration::from_millis(75)).unwrap_err();
    assert_eq!(error.code, "volume.eject_timeout");
    assert!(start.elapsed() < Duration::from_secs(1));
}
