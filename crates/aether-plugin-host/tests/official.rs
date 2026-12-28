use std::{
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

use aether_core::{
    AppErrorKind, FileEntry, Location, OperationContext, Store, plugins::PluginSource,
};
use aether_plugin_protocol::{Capability, ipc::TableUpdate, package::PluginBundle};
use aether_plugin_runtime::{installation::PluginService, invocation::FileGrant};

struct Installed {
    profile: tempfile::TempDir,
    service: PluginService,
    bundle: PluginBundle,
}

impl Installed {
    fn new(name: &str) -> Self {
        let directory = PathBuf::from(
            std::env::var_os("AETHER_OFFICIAL_PLUGIN_DIR")
                .expect("set AETHER_OFFICIAL_PLUGIN_DIR to the absolute built package directory"),
        );
        assert!(directory.is_absolute());
        let external = (name == "image-info")
            .then(|| std::env::var_os("AETHER_IMAGE_INFO_PACKAGE"))
            .flatten();
        let source = if external.is_some() {
            PluginSource::Local
        } else {
            PluginSource::Official
        };
        let package = external
            .map(PathBuf::from)
            .unwrap_or_else(|| directory.join(format!("{name}.aether-plugin")));
        let bytes = std::fs::read(package)
            .expect("build the official packages with scripts/build-plugins.py first");
        let bundle = PluginBundle::parse(&bytes).unwrap();
        assert_eq!(bundle.manifest.id, format!("example.{name}"));
        let expected = if name == "selection-report" {
            Vec::new()
        } else {
            vec![Capability::SelectedFilesRead]
        };
        assert_eq!(bundle.manifest.capabilities, expected);
        let profile = tempfile::tempdir().unwrap();
        let store = Arc::new(Store::open(profile.path().join("profile.sqlite3")).unwrap());
        let helper = std::env::var_os("AETHER_PLUGIN_HOST")
            .map(PathBuf::from)
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_aether-plugin-host").into());
        let service = PluginService::new(store, profile.path().join("plugins"), helper.clone());
        let registry = service.install(&bytes, source).unwrap();
        let installed = &registry.installed[0];
        assert!(!installed.enabled);
        assert!(installed.granted.is_empty());
        assert_eq!(installed.source, source);
        assert!(service.component(&bundle.sha256).is_file());
        let id = &bundle.manifest.id;
        if !expected.is_empty() {
            let error = service
                .change(|registry| registry.set_enabled(id, true))
                .unwrap_err();
            assert_eq!(error.kind, AppErrorKind::PermissionDenied);
            service
                .change(|registry| registry.grant(id, expected.clone()))
                .unwrap();
        }
        let registry = service
            .change(|registry| registry.set_enabled(id, true))
            .unwrap();
        assert_eq!(registry.installed[0].granted, expected);
        assert!(registry.installed[0].enabled);
        println!(
            "official {} uses helper {}",
            bundle.manifest.id,
            helper.display()
        );
        Self {
            profile,
            service,
            bundle,
        }
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.profile.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    // bool 为 true 时模拟宿主快照中的未知大小，底层文件身份仍来自真实文件。
    fn run(&self, handler: &str, paths: &[(&Path, bool)]) -> aether_core::Result<TableUpdate> {
        let files = paths
            .iter()
            .map(|(path, unknown_size)| {
                let mut entry = FileEntry::from_path(path).unwrap();
                if *unknown_size {
                    entry.size_bytes = None;
                }
                FileGrant::from_entry(&entry, &Location::Local(self.profile.path().into())).unwrap()
            })
            .collect();
        let invocation = self.service.invocation(
            &self.bundle.manifest.id,
            handler,
            files,
            "official-pane".into(),
            1,
        )?;
        assert_eq!(
            invocation.read_allowed,
            !self.bundle.manifest.capabilities.is_empty()
        );
        let result = self.service.run(invocation, &OperationContext::default())?;
        assert!(result.complete);
        assert_eq!(result.offset, 0);
        assert!(
            result
                .rows
                .iter()
                .all(|row| row.cells.len() == result.columns.len())
        );
        Ok(result)
    }

    fn uninstall(&self, handler: &str) {
        let id = &self.bundle.manifest.id;
        self.service
            .change(|registry| registry.set_enabled(id, false))
            .unwrap();
        let error = self
            .service
            .invocation(id, handler, Vec::new(), "disabled-pane".into(), 2)
            .err()
            .expect("disabled official plugin retained its entry point");
        assert_eq!(error.kind, AppErrorKind::PermissionDenied);
        let component = self.service.component(&self.bundle.sha256);
        let package_directory = component.parent().unwrap();
        assert!(package_directory.join("package.aether-plugin").is_file());
        let registry = self
            .service
            .change(|registry| registry.uninstall(id))
            .unwrap();
        assert!(registry.installed.is_empty());
        assert!(
            !package_directory.exists(),
            "uninstall retained executable package files"
        );
        assert_eq!(
            std::fs::read_dir(self.profile.path().join("plugins"))
                .unwrap()
                .count(),
            0
        );
    }
}

#[test]
#[ignore = "requires AETHER_OFFICIAL_PLUGIN_DIR"]
fn checksum_runs_after_explicit_grant_and_cleans_up() {
    let installed = Installed::new("checksum");
    let path = installed.file("校验.txt", b"abc");
    let result = installed.run("calculate", &[(&path, false)]).unwrap();
    assert_eq!(result.rows.len(), 1);
    assert_eq!(
        result.rows[0].cells,
        [
            "校验.txt",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "OK",
        ]
    );
    installed.uninstall("calculate");
    assert_eq!(std::fs::read(path).unwrap(), b"abc");
}

#[test]
#[ignore = "requires AETHER_OFFICIAL_PLUGIN_DIR"]
fn data_preview_parses_csv_and_json_through_the_real_broker() {
    let installed = Installed::new("data-preview");
    let text = installed.file("sample.txt", b"a,b");
    assert_eq!(
        installed
            .run("preview", &[(&text, false)])
            .unwrap_err()
            .kind,
        AppErrorKind::Unsupported
    );
    let csv = installed.file(
        "数据.csv",
        "name,value\n甲,\"line\nbreak\"\n乙,2\n".as_bytes(),
    );
    let result = installed.run("preview", &[(&csv, false)]).unwrap();
    assert_eq!(result.rows.len(), 2);
    assert_eq!(
        result
            .columns
            .iter()
            .map(|column| column.title.as_str())
            .collect::<Vec<_>>(),
        ["name", "value"]
    );
    assert_eq!(result.rows[0].cells, ["甲", "line\nbreak"]);
    assert_eq!(result.rows[1].cells, ["乙", "2"]);
    let json = installed.file("数据.json", "[{\"name\":\"甲\",\"value\":2}]".as_bytes());
    let result = installed.run("preview", &[(&json, false)]).unwrap();
    assert_eq!(result.rows.len(), 1);
    assert_eq!(result.rows[0].cells, ["甲", "2"]);
    let bom = installed.file(
        "Excel.csv",
        "\u{feff}\"名称\",\"value\"\r\n\"甲\",\"a,b\"\r\n".as_bytes(),
    );
    let result = installed.run("preview", &[(&bom, false)]).unwrap();
    assert_eq!(result.columns[0].title, "名称");
    assert_eq!(result.rows[0].cells, ["甲", "a,b"]);
    installed.uninstall("preview");
    assert_eq!(
        std::fs::read_to_string(json).unwrap(),
        "[{\"name\":\"甲\",\"value\":2}]"
    );
}

#[test]
#[ignore = "requires AETHER_OFFICIAL_PLUGIN_DIR"]
fn image_info_detects_content_handles_bad_files_and_removes_its_package() {
    let installed = Installed::new("image-info");
    let mut bitmap = vec![0_u8; 54 + 40 * 7];
    let length = bitmap.len() as u32;
    bitmap[..2].copy_from_slice(b"BM");
    bitmap[2..6].copy_from_slice(&length.to_le_bytes());
    bitmap[10..14].copy_from_slice(&54_u32.to_le_bytes());
    bitmap[14..18].copy_from_slice(&40_u32.to_le_bytes());
    bitmap[18..22].copy_from_slice(&13_i32.to_le_bytes());
    bitmap[22..26].copy_from_slice(&7_i32.to_le_bytes());
    bitmap[26..28].copy_from_slice(&1_u16.to_le_bytes());
    bitmap[28..30].copy_from_slice(&24_u16.to_le_bytes());
    let path = installed.file("实际BMP.png", &bitmap);
    let bad = installed.file("坏图片.png", b"not a PNG");
    let result = installed
        .run("inspect", &[(&path, true), (&bad, false)])
        .unwrap();
    assert_eq!(result.rows.len(), 2);
    assert_eq!(
        result.rows[0].cells,
        ["实际BMP.png", "BMP", "13", "7", "91", "334", "OK"]
    );
    assert!(result.rows[1].cells[6].contains("Failed:"));
    assert_eq!(
        result.title,
        std::env::var("AETHER_IMAGE_INFO_TITLE").unwrap_or_else(|_| "Image information".into())
    );
    let again = installed.run("inspect", &[(&path, false)]).unwrap();
    assert_eq!(again.rows[0].cells[6], "OK");
    installed.uninstall("inspect");
    assert_eq!(std::fs::read(path).unwrap(), bitmap);
}

#[test]
#[ignore = "requires AETHER_OFFICIAL_PLUGIN_DIR"]
fn selection_report_preserves_unknown_size_without_any_read_grant() {
    let installed = Installed::new("selection-report");
    let known = installed.file("报告.数据.CSV", b"abcdefghijkl");
    let unknown = installed.file("未知.txt", b"unknown does not mean empty");
    let empty = installed.file("README", b"");
    let result = installed
        .run(
            "report",
            &[(&known, false), (&unknown, true), (&empty, false)],
        )
        .unwrap();
    assert_eq!(result.rows.len(), 4);
    assert_eq!(
        result.rows[0].cells,
        ["报告.数据.CSV", "csv", "12", "1", "0"]
    );
    assert_eq!(result.rows[1].cells, ["未知.txt", "txt", "未知", "1", "1"]);
    assert_eq!(result.rows[2].cells, ["README", "", "0", "1", "0"]);
    assert_eq!(result.rows[3].cells, ["合计", "", "12", "3", "1"]);
    assert!(
        installed
            .service
            .store
            .load_code_plugins()
            .unwrap()
            .installed[0]
            .granted
            .is_empty()
    );
    installed.uninstall("report");
    assert_eq!(
        std::fs::read(unknown).unwrap(),
        b"unknown does not mean empty"
    );
}

#[test]
#[ignore = "requires AETHER_OFFICIAL_PLUGIN_DIR"]
fn text_analysis_counts_unicode_and_retains_per_file_errors() {
    let installed = Installed::new("text-analysis");
    let text = "你好 世界\r\nRust 🦀\n末行";
    let path = installed.file("文本.md", text.as_bytes());
    let invalid = installed.file("坏编码.txt", &[0xff]);
    let result = installed
        .run("analyze", &[(&path, false), (&invalid, false)])
        .unwrap();
    assert_eq!(result.rows.len(), 2);
    assert_eq!(
        result
            .columns
            .iter()
            .map(|column| column.id.as_str())
            .collect::<Vec<_>>(),
        [
            "file",
            "bytes",
            "characters",
            "words",
            "lines",
            "lf",
            "crlf",
            "status"
        ]
    );
    assert_eq!(
        result.rows[0].cells,
        ["文本.md", "31", "16", "5", "3", "1", "1", "OK"]
    );
    assert_eq!(&result.rows[1].cells[1..7], ["", "", "", "", "", ""]);
    assert!(result.rows[1].cells[7].contains("Failed"));
    assert!(result.rows[1].cells[7].contains("UTF-8"));
    installed.uninstall("analyze");
    assert_eq!(std::fs::read(path).unwrap(), text.as_bytes());
}

#[test]
#[ignore = "requires AETHER_OFFICIAL_PLUGIN_DIR"]
fn file_compare_reports_real_binary_sizes_and_first_difference() {
    let installed = Installed::new("file-compare");
    let first = installed.file("第一份.bin", &[0, 255, 0]);
    let second = installed.file("第二份.bin", &[0, 255, 0]);
    let result = installed
        .run("compare", &[(&first, false), (&second, false)])
        .unwrap();
    assert_eq!(
        result.rows[0].cells,
        ["第一份.bin", "第二份.bin", "3", "3", "Identical", ""]
    );
    std::fs::write(&first, [1, 2]).unwrap();
    std::fs::write(&second, [1, 9, 3]).unwrap();
    let result = installed
        .run("compare", &[(&first, false), (&second, false)])
        .unwrap();
    assert_eq!(
        result.rows[0].cells,
        ["第一份.bin", "第二份.bin", "2", "3", "Different", "1"]
    );
    let bytes = vec![0xab; 2 * 65_536 + 1];
    std::fs::write(&first, &bytes).unwrap();
    let mut changed = bytes.clone();
    changed[65_536] = 0xcd;
    std::fs::write(&second, &changed).unwrap();
    let result = installed
        .run("compare", &[(&first, false), (&second, false)])
        .unwrap();
    assert_eq!(
        &result.rows[0].cells[2..],
        ["131073", "131073", "Different", "65536"]
    );
    let error = installed.run("compare", &[(&first, false)]).unwrap_err();
    assert_eq!(error.kind, AppErrorKind::Unsupported);
    installed.uninstall("compare");
    assert_eq!(std::fs::read(first).unwrap(), bytes);
    assert_eq!(std::fs::read(second).unwrap(), changed);
}

fn metadata_archive() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for name in [
        "目录/重复-a.txt",
        "目录/重复-b.txt",
        "../../不得写入.txt",
        "huge.bin",
    ] {
        writer.start_file(name, options).unwrap();
        writer.write_all(&[0xff; 3]).unwrap();
    }
    let mut bytes = writer.finish().unwrap().into_inner();
    let old = "目录/重复-b.txt".as_bytes();
    let new = "目录/重复-a.txt".as_bytes();
    let names = bytes
        .windows(old.len())
        .enumerate()
        .filter_map(|(offset, name)| (name == old).then_some(offset))
        .collect::<Vec<_>>();
    assert_eq!(names.len(), 2);
    for offset in names {
        bytes[offset..offset + old.len()].copy_from_slice(new);
    }
    let central = bytes
        .windows(4)
        .enumerate()
        .filter_map(|(offset, signature)| (signature == b"PK\x01\x02").then_some(offset))
        .collect::<Vec<_>>();
    let last = *central.last().unwrap();
    let local = u32::from_le_bytes(bytes[last + 42..last + 46].try_into().unwrap()) as usize;
    // 植入无法解压的 Deflate 载荷和巨大声明大小；目录预览只应读取 metadata。
    bytes[last + 10..last + 12].copy_from_slice(&8_u16.to_le_bytes());
    bytes[last + 24..last + 28].copy_from_slice(&u32::MAX.to_le_bytes());
    bytes[local + 8..local + 10].copy_from_slice(&8_u16.to_le_bytes());
    bytes[local + 22..local + 26].copy_from_slice(&u32::MAX.to_le_bytes());
    let mut archive = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
    let mut content = Vec::new();
    assert!(
        archive
            .by_name("huge.bin")
            .unwrap()
            .take(16)
            .read_to_end(&mut content)
            .is_err()
    );
    bytes
}

#[test]
#[ignore = "requires AETHER_OFFICIAL_PLUGIN_DIR"]
fn archive_preview_keeps_duplicate_metadata_without_extracting_content() {
    let installed = Installed::new("archive-preview");
    let bytes = metadata_archive();
    let path = installed.file("归档.ZIP", &bytes);
    let result = installed.run("preview", &[(&path, false)]).unwrap();
    assert_eq!(result.rows.len(), 4);
    assert_eq!(result.rows[0].id, "entry-0");
    assert_eq!(result.rows[1].id, "entry-1");
    assert_eq!(
        result.rows[0].cells,
        ["目录/重复-a.txt", "文件", "3", "3", "Stored"]
    );
    assert_eq!(result.rows[1].cells, result.rows[0].cells);
    assert_eq!(result.rows[2].cells[0], "../../不得写入.txt");
    assert_eq!(
        result.rows[3].cells,
        ["huge.bin", "文件", "4294967295", "3", "Deflated"]
    );
    assert!(!installed.profile.path().join("目录").exists());
    assert!(!installed.profile.path().join("不得写入.txt").exists());
    installed.uninstall("preview");
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}
