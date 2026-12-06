use std::io::{Cursor, Read};

use aether_plugin_sdk::v02::{ArchiveEntry, ArchiveEntryKind};
use zip::{ZipArchive, ZipWriter};

use super::encode::write_entry;

fn entry(name: &str, kind: ArchiveEntryKind, size: u64) -> ArchiveEntry {
    ArchiveEntry { token: "entry-1".into(), name: name.into(), kind, size, mode: 0o644, link_target: None }
}

#[test]
fn file_contents_empty_files_and_unicode_round_trip() {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    write_entry(&mut zip, &entry("目录/文件.txt", ArchiveEntryKind::File, 5), &mut &b"hello"[..]).unwrap();
    write_entry(&mut zip, &entry("empty", ArchiveEntryKind::File, 0), &mut &b""[..]).unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
    assert_eq!(archive.len(), 2);
    let mut text = String::new();
    archive.by_name("目录/文件.txt").unwrap().read_to_string(&mut text).unwrap();
    assert_eq!(text, "hello");
    assert_eq!(archive.by_name("empty").unwrap().size(), 0);
}

#[test]
fn directories_and_symlink_text_are_preserved_without_following_links() {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    write_entry(&mut zip, &entry("folder", ArchiveEntryKind::Directory, 0), &mut &b""[..]).unwrap();
    let mut link = entry("link", ArchiveEntryKind::Symlink, 10);
    link.mode = 0o777;
    link.link_target = Some("../outside".into());
    write_entry(&mut zip, &link, &mut &b""[..]).unwrap();
    let mut archive = ZipArchive::new(zip.finish().unwrap()).unwrap();
    assert!(archive.by_name("folder/").unwrap().is_dir());
    let mut file = archive.by_name("link").unwrap();
    assert_eq!(file.unix_mode().unwrap() & 0o170000, 0o120000);
    let mut target = String::new();
    file.read_to_string(&mut target).unwrap();
    assert_eq!(target, "../outside");
}

#[test]
fn input_size_mismatch_and_reader_failure_abort_encoding() {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    assert!(write_entry(&mut zip, &entry("short", ArchiveEntryKind::File, 2), &mut &b"a"[..]).is_err());
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    assert!(write_entry(&mut zip, &entry("long", ArchiveEntryKind::File, 1), &mut &b"ab"[..]).is_err());
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("source changed"))
        }
    }
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    assert!(write_entry(&mut zip, &entry("bad", ArchiveEntryKind::File, 1), &mut Broken).is_err());
}

#[test]
fn append_only_stream_writer_generates_decodable_zip() {
    let mut bytes = Vec::new();
    let mut zip = ZipWriter::new_stream(&mut bytes);
    write_entry(&mut zip, &entry("file", ArchiveEntryKind::File, 100_000), &mut &vec![7;100_000][..]).unwrap();
    zip.finish().unwrap();
    let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut decoded = Vec::new();
    archive.by_name("file").unwrap().read_to_end(&mut decoded).unwrap();
    assert_eq!(decoded, vec![7;100_000]);
}
