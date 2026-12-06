#![allow(dead_code)]
use aether_core::{operations::*, *};
use aether_plugin_protocol::ipc::{ArchiveEntry, ArchiveEntryKind};
use std::{
    io::{Cursor, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Clone, Copy, Default, Debug)]
pub enum Behavior {
    #[default]
    Valid,
    WrongReadToken,
    WrongReadOffset,
    ReadDirectory,
    UnreadFinish,
    NextBeforeFinish,
    ReplayFinish,
    MissingFinish,
    MissingEnumerationEnd,
    Omit,
    Extra,
    AlterContents,
    AlterLink,
    WrongOutputToken,
    WrongOutputOffset,
    FailAfterWrite,
    TrailingBytes,
    PrefixBytes,
    Duplicate,
    UnsafeName,
    SwallowReadError,
    ZeroRead,
    OversizedRead,
    ZeroWrite,
    OversizedWrite,
    ChangeSize,
    InvalidZip,
    DeflateMemberTail,
}

#[derive(Default)]
pub struct TestEncoder {
    pub behavior: Behavior,
    pub before_encode: Option<Box<dyn Fn() + Send + Sync>>,
    pub before_commit: Option<Box<dyn Fn() + Send + Sync>>,
    pub before_finish: Option<EntryAction>,
    pub after_execution: Option<Box<dyn Fn() + Send + Sync>>,
    pub revoked: Arc<AtomicBool>,
}
type EntryAction = Box<dyn Fn(&ArchiveEntry) + Send + Sync>;
impl TestEncoder {
    pub fn new(behavior: Behavior) -> Self {
        Self {
            behavior,
            ..Self::default()
        }
    }
}
impl ArchiveEncoder for TestEncoder {
    fn encode(&self, io: &mut dyn ArchiveIo, _: &OperationContext) -> Result<()> {
        if let Some(action) = &self.before_encode {
            action();
        }
        let mut entries = Vec::<(ArchiveEntry, Vec<u8>)>::new();
        while let Some(entry) = io.next_entry()? {
            if matches!(self.behavior, Behavior::NextBeforeFinish) {
                io.next_entry()?;
            }
            let mut contents = Vec::new();
            if entry.kind == ArchiveEntryKind::File {
                if matches!(self.behavior, Behavior::UnreadFinish) {
                    io.finish_entry(&entry.token)?;
                }
                if matches!(self.behavior, Behavior::SwallowReadError) {
                    let _ = io.read_entry("other", 0, 1);
                }
                loop {
                    let token = if matches!(self.behavior, Behavior::WrongReadToken) {
                        "other"
                    } else {
                        &entry.token
                    };
                    let offset = contents.len() as u64
                        + u64::from(matches!(self.behavior, Behavior::WrongReadOffset));
                    let max_bytes = match self.behavior {
                        Behavior::ZeroRead => 0,
                        Behavior::OversizedRead => 65_537,
                        _ => 7,
                    };
                    let chunk = io.read_entry(token, offset, max_bytes)?;
                    contents.extend_from_slice(&chunk.bytes);
                    if chunk.end_of_file {
                        break;
                    }
                }
            } else if matches!(self.behavior, Behavior::ReadDirectory) {
                io.read_entry(&entry.token, 0, 7)?;
            }
            if matches!(self.behavior, Behavior::MissingFinish) {
                return Ok(());
            }
            if let Some(action) = &self.before_finish {
                action(&entry);
            }
            io.finish_entry(&entry.token)?;
            if matches!(self.behavior, Behavior::MissingEnumerationEnd) {
                return Ok(());
            }
            if matches!(self.behavior, Behavior::ReplayFinish) {
                io.finish_entry(&entry.token)?;
            }
            entries.push((entry, contents));
        }
        if matches!(self.behavior, Behavior::Omit) {
            entries.pop();
        }
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (entry, mut contents) in entries {
            let options = zip::write::SimpleFileOptions::default()
                .unix_permissions(entry.mode)
                .compression_method(zip::CompressionMethod::Deflated);
            let name = if matches!(self.behavior, Behavior::UnsafeName) {
                "../victim"
            } else {
                &entry.name
            };
            match entry.kind {
                ArchiveEntryKind::Directory => {
                    zip.add_directory(format!("{name}/"), options).unwrap()
                }
                ArchiveEntryKind::Symlink => {
                    let target = if matches!(self.behavior, Behavior::AlterLink) {
                        "changed-target"
                    } else {
                        entry.link_target.as_deref().unwrap()
                    };
                    zip.add_symlink(name, target, options).unwrap();
                }
                ArchiveEntryKind::File => {
                    if matches!(self.behavior, Behavior::ChangeSize) {
                        contents.push(0);
                    }
                    if matches!(self.behavior, Behavior::AlterContents)
                        && let Some(byte) = contents.first_mut()
                    {
                        *byte ^= 1;
                    }
                    zip.start_file(name, options).unwrap();
                    zip.write_all(&contents).unwrap();
                }
            }
            if matches!(self.behavior, Behavior::Duplicate) {
                zip.start_file(format!("{name}/./"), options).unwrap();
            }
        }
        if matches!(self.behavior, Behavior::Extra) {
            zip.start_file("extra", zip::write::SimpleFileOptions::default())
                .unwrap();
        }
        let mut bytes = zip.finish().unwrap().into_inner();
        if matches!(self.behavior, Behavior::DeflateMemberTail) {
            insert_deflate_member_tail(&mut bytes);
        }
        if matches!(self.behavior, Behavior::InvalidZip) {
            bytes = b"not a ZIP".to_vec();
        }
        if matches!(self.behavior, Behavior::TrailingBytes) {
            bytes.extend_from_slice(b"hidden payload");
        }
        if matches!(self.behavior, Behavior::PrefixBytes) {
            bytes.splice(0..0, *b"hidden payload");
        }
        let token = if matches!(self.behavior, Behavior::WrongOutputToken) {
            "other".to_owned()
        } else {
            io.output_token().to_owned()
        };
        let mut offset = u64::from(matches!(self.behavior, Behavior::WrongOutputOffset));
        if matches!(self.behavior, Behavior::ZeroWrite) {
            io.append_output(&token, 0, &[])?;
        }
        if matches!(self.behavior, Behavior::OversizedWrite) {
            io.append_output(&token, 0, &vec![0; 65_537])?;
        }
        for chunk in bytes.chunks(17) {
            offset = io.append_output(&token, offset, chunk)?;
        }
        if matches!(self.behavior, Behavior::FailAfterWrite) {
            return Err(AppError::internal("fixture encoder failed"));
        }
        Ok(())
    }
    fn check_authorization(&self) -> Result<()> {
        if self.revoked.load(Ordering::SeqCst) {
            Err(
                AppError::new(AppErrorKind::PermissionDenied, "Provider revoked")
                    .with_code("archive.provider_revoked"),
            )
        } else {
            Ok(())
        }
    }
    fn commit_authorized(&self, commit: &mut dyn FnMut() -> Result<()>) -> Result<()> {
        if let Some(action) = &self.before_commit {
            action();
        }
        self.check_authorization()?;
        commit()
    }
    fn finish_execution(&self) {
        if let Some(action) = &self.after_execution {
            action();
        }
    }
}

fn insert_deflate_member_tail(bytes: &mut Vec<u8>) {
    let read_u32 = |bytes: &[u8]| u32::from_le_bytes(bytes[..4].try_into().unwrap());
    let end = bytes.len() - 22;
    let central = read_u32(&bytes[end + 16..]) as usize;
    assert_eq!(&bytes[8..10], &8u16.to_le_bytes());
    let compressed = read_u32(&bytes[18..]);
    let payload = b"hidden inside the compressed member";
    bytes.splice(central..central, payload.iter().copied());
    let new_central = central + payload.len();
    let new_size = compressed + payload.len() as u32;
    bytes[18..22].copy_from_slice(&new_size.to_le_bytes());
    bytes[new_central + 20..new_central + 24].copy_from_slice(&new_size.to_le_bytes());
    bytes[end + payload.len() + 16..end + payload.len() + 20]
        .copy_from_slice(&(new_central as u32).to_le_bytes());
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes.as_slice())).unwrap();
    let mut content = Vec::new();
    std::io::Read::read_to_end(&mut zip.by_index(0).unwrap(), &mut content).unwrap();
    assert_eq!(content, b"approved payload");
}
