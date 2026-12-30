//! 组合包仅保存原始插件。固定索引的 ZIP 成员不解包到磁盘，无路径、来源、授权或脚本字段。
use crate::declaration::{Result, invalid, validate_text};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read, Write};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

pub const LIMIT: usize = 32 * 1024 * 1024;
pub const MAX_MEMBERS: usize = 16;
const MAX_HEADER: usize = 4096;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Skin,
    Icon,
    Code,
}
impl Kind {
    pub fn limit(self) -> usize {
        match self {
            Self::Skin => 64 * 1024,
            Self::Icon => 512 * 1024,
            Self::Code => crate::package::MAX_PACKAGE_BYTES,
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Header {
    schema_version: u32,
    name: String,
    members: Vec<Kind>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Collection {
    pub name: String,
    pub members: Vec<(Kind, Vec<u8>)>,
}

fn error(e: impl std::fmt::Display) -> crate::declaration::DeclarationError {
    invalid(format!("Invalid collection: {e}"))
}
fn validate(name: &str, count: usize) -> Result<()> {
    validate_text(name, 100, "collection name")?;
    if !(2..=MAX_MEMBERS).contains(&count) {
        return Err(invalid("A collection needs 2–16 plugins"));
    }
    Ok(())
}
impl Collection {
    pub fn encode(&self) -> Result<Vec<u8>> {
        validate(&self.name, self.members.len())?;
        let header = serde_json::to_vec(&Header {
            schema_version: 1,
            name: self.name.clone(),
            members: self.members.iter().map(|(k, _)| *k).collect(),
        })?;
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let options =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("collection.json", options).map_err(error)?;
        zip.write_all(&header).map_err(error)?;
        let mut size = header.len();
        for (i, (kind, data)) in self.members.iter().enumerate() {
            size = size.saturating_add(data.len());
            if data.is_empty() || data.len() > kind.limit() || size > LIMIT {
                return Err(invalid("Empty or oversized collection member"));
            }
            zip.start_file(format!("member-{i}"), options)
                .map_err(error)?;
            zip.write_all(data).map_err(error)?;
        }
        let data = zip.finish().map_err(error)?.into_inner();
        if data.len() > LIMIT {
            return Err(invalid("Collection exceeds 32 MiB"));
        }
        Ok(data)
    }
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() > LIMIT {
            return Err(invalid("Collection exceeds 32 MiB"));
        }
        let mut zip = ZipArchive::new(Cursor::new(data)).map_err(error)?;
        let count = zip.len();
        if !(3..=MAX_MEMBERS + 1).contains(&count) {
            return Err(invalid("Invalid number of collection entries"));
        }
        let mut remaining = LIMIT;
        let mut read = |i: usize, expected: &str, max: usize| -> Result<Vec<u8>> {
            let entry = zip.by_index(i).map_err(error)?;
            let size = entry.size();
            if entry.name().map_err(error)? != expected
                || !entry.is_file()
                || entry
                    .unix_mode()
                    .is_some_and(|mode| mode & 0o170000 == 0o120000)
                || entry.compression() != zip::CompressionMethod::Stored
                || size == 0
                || size > remaining.min(max) as u64
            {
                return Err(invalid("Unexpected or oversized collection entry"));
            }
            let mut contents = Vec::new();
            entry
                .take(size + 1)
                .read_to_end(&mut contents)
                .map_err(error)?;
            if contents.len() as u64 != size {
                return Err(invalid("Incomplete collection entry"));
            }
            remaining -= contents.len();
            Ok(contents)
        };
        let header: Header = serde_json::from_slice(&read(0, "collection.json", MAX_HEADER)?)?;
        validate(&header.name, header.members.len())?;
        if header.schema_version != 1 || count != header.members.len() + 1 {
            return Err(invalid("Unsupported or incomplete collection"));
        }
        let mut members = Vec::new();
        for (i, kind) in header.members.into_iter().enumerate() {
            members.push((kind, read(i + 1, &format!("member-{i}"), kind.limit())?));
        }
        Ok(Self {
            name: header.name,
            members,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn envelope_preserves_package_bytes_and_limits_members() {
        let mut set = Collection {
            name: "Album".into(),
            members: vec![(Kind::Skin, vec![1]), (Kind::Code, vec![2])],
        };
        let bytes = set.encode().unwrap();
        assert_eq!(Collection::parse(&bytes).unwrap(), set);
        assert!(Collection::parse(&bytes[..bytes.len() / 2]).is_err());
        set.members[0].1 = vec![1; 65537];
        assert!(set.encode().is_err());
        set.members.remove(0);
        assert!(set.encode().is_err());
        set.members = vec![(Kind::Icon, vec![1]); 17];
        assert!(set.encode().is_err());
    }
    #[test]
    fn envelope_refuses_extra_authority_and_arbitrary_names() {
        let header =
            serde_json::json!({"schemaVersion":1,"name":"Studio","members":["skin","icon"]});
        for (name, field) in [("member-0", true), ("other", false), ("member-1", false)] {
            let mut header = header.clone();
            if field {
                header["grants"] = serde_json::json!([]);
            }
            let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
            for (file, body) in [
                ("collection.json", header.to_string()),
                (name, "1".into()),
                ("member-1", "2".into()),
            ] {
                if zip
                    .start_file(
                        file,
                        SimpleFileOptions::default()
                            .compression_method(zip::CompressionMethod::Stored),
                    )
                    .is_err()
                {
                    break;
                }
                zip.write_all(body.as_bytes()).unwrap();
            }
            assert!(Collection::parse(&zip.finish().unwrap().into_inner()).is_err());
        }
    }
}
