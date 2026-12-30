//! 按实际文件身份去掉硬链接，先看大小和首尾片段，再逐字节核对每一组。
use super::*;
use std::io::{Seek, SeekFrom};

fn sample(node: &Node) -> Result<[u8; 64]> {
    let mut source = node.open()?;
    let mut sample = [0; 64];
    let n = node.identity.size_bytes.min(64) as usize;
    if node.identity.size_bytes > 64 {
        read_chunk(&mut source, &mut sample[..32])?;
        source
            .file
            .as_mut()
            .ok_or_else(|| changed(&node.path))?
            .seek(SeekFrom::End(-32))
            .map_err(|e| AppError::from_io(&e, &node.path))?;
        read_chunk(&mut source, &mut sample[32..])?;
    } else {
        read_chunk(&mut source, &mut sample[..n])?;
    }
    source.check()?;
    Ok(sample)
}

pub fn duplicates(paths: &[PathBuf], hidden: bool, cancel: &CancelToken) -> Result<Report> {
    let mut sizes = BTreeMap::<u64, Vec<Node>>::new();
    let mut seen = HashSet::new();
    let mut report = walk(paths, hidden, cancel, |node, _| {
        if node.identity.size_bytes > 0 && seen.insert((node.identity.device, node.identity.inode))
        {
            sizes
                .entry(node.identity.size_bytes)
                .or_default()
                .push(node);
        }
        Ok(())
    })?;
    for (_, mut candidates) in sizes.into_iter().rev().filter(|(_, v)| v.len() > 1) {
        candidates.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        let mut groups = BTreeMap::<[u8; 64], Vec<Node>>::new();
        for node in candidates {
            cancel.check()?;
            match sample(&node) {
                Ok(bytes) => groups.entry(bytes).or_default().push(node),
                Err(_) => report.skipped += 1,
            }
        }
        for (_, group) in groups.into_iter().filter(|(_, v)| v.len() > 1) {
            // 大量相同大小、首尾相同的素材也只需对数次内容比较，不逐一重读所有保留件。
            let mut keep: Vec<Arc<Node>> = Vec::new();
            'next: for node in group {
                cancel.check()?;
                let (mut low, mut high) = (0, keep.len());
                while low < high {
                    let mid = low + (high - low) / 2;
                    match compare_bytes(&node, &keep[mid], cancel)? {
                        Ordering::Less => high = mid,
                        Ordering::Greater => low = mid + 1,
                        Ordering::Equal => {
                            let mut row = node.row(Difference::Duplicate);
                            row.keeper = Some(keep[mid].clone());
                            report.push(row);
                            if report.rows.len() >= MAX_ROWS {
                                report.limited = true;
                                return Ok(report);
                            }
                            continue 'next;
                        }
                    }
                }
                keep.insert(low, Arc::new(node));
            }
        }
    }
    Ok(report)
}
