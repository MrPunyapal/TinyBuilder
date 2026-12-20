//! Inspect the entire pinned input, including unselected members. No archive
//! path or link is ever handed to an extraction API.
use anyhow::{bail, ensure, Context, Result};
use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::File,
    io::{self, Cursor, Read},
    path::Path,
};

pub const MAX_ARCHIVE: u64 = 128 << 20;
pub const EXPANDED: u64 = 512 << 20;
const MAX_COUNT: usize = 10_000;

pub fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn pinned(path: &Path, expected: &str) -> Result<Vec<u8>> {
    ensure!(
        path.symlink_metadata()?.is_file(),
        "Expected regular archive"
    );
    let file = File::open(path)?;
    ensure!(file.metadata()?.len() <= MAX_ARCHIVE, "Oversized archive");
    let mut bytes = vec![];
    file.take(MAX_ARCHIVE + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_ARCHIVE && hash(&bytes) == expected,
        "Archive digest or size mismatch"
    );
    Ok(bytes)
}

#[derive(Debug, PartialEq)]
pub enum Kind {
    Regular,
    Symlink(String),
    Hardlink(String),
    Directory,
}
pub struct Member {
    pub path: String,
    pub kind: Kind,
    pub data: Vec<u8>,
}

#[derive(Default)]
struct Budget {
    names: BTreeSet<String>,
    size: u64,
}

impl Budget {
    fn charge(&mut self, path: &str, size: u64) -> Result<()> {
        ensure!(
            path.len() <= 4096
                && path.split('/').all(|p| !matches!(p, "" | "." | ".."))
                && path
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_./+ -".contains(&b)),
            "Invalid archive path"
        );
        ensure!(
            self.names.len() < MAX_COUNT && self.names.insert(path.to_ascii_lowercase()),
            "Duplicate member or too many entries"
        );
        ensure!(size <= EXPANDED - self.size, "Expansion limit");
        self.size += size;
        Ok(())
    }
}

fn read_exact_member(input: impl Read, size: u64) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    input.take(size + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 == size, "Member size mismatch");
    Ok(data)
}

pub fn visit(bytes: &[u8], zip: bool, mut emit: impl FnMut(Member) -> Result<()>) -> Result<()> {
    let mut budget = Budget::default();
    if zip {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
        ensure!(
            archive.len() <= MAX_COUNT
                && !archive.has_duplicate_names()
                && !archive.has_overlapping_entries()?,
            "Ambiguous or oversized ZIP"
        );
        for i in 0..archive.len() {
            let file = archive.by_index(i)?;
            ensure!(
                file.name()?.as_bytes() == file.name_raw(),
                "Ambiguous ZIP encoding"
            );
            let path = file.name()?.trim_end_matches('/').to_owned();
            let size = file.size();
            budget.charge(&path, size)?;
            let mode = file.unix_mode().unwrap_or_default() & 0o170000;
            let kind = match (file.is_dir(), mode) {
                (true, 0 | 0o040000) if size == 0 => Kind::Directory,
                (false, 0 | 0o100000) => Kind::Regular,
                (false, 0o120000) => Kind::Symlink(String::new()),
                _ => bail!("Unexpected ZIP member type"),
            };
            let data = read_exact_member(file, size)?;
            emit(Member { path, kind, data })?;
        }
    } else {
        // Bound metadata and padding as well as logical member bytes.
        const STREAM_LIMIT: u64 = EXPANDED + (32 << 20);
        let mut stream = GzDecoder::new(bytes).take(STREAM_LIMIT + 1);
        let mut archive = tar::Archive::new(&mut stream);
        for file in archive.entries()? {
            let mut file = file?;
            let path = std::str::from_utf8(&file.path_bytes())?
                .trim_end_matches('/')
                .to_owned();
            let size = file.size();
            budget.charge(&path, size)?;
            if let Some(pax) = file.pax_extensions()? {
                for attr in pax {
                    ensure!(
                        !attr?.key_bytes().starts_with(b"GNU.sparse"),
                        "Sparse TAR member"
                    );
                }
            }
            let typ = file.header().entry_type();
            let kind = if typ.is_dir() && size == 0 {
                Kind::Directory
            } else if typ.is_file() {
                Kind::Regular
            } else if (typ.is_symlink() || typ.is_hard_link()) && size == 0 {
                let link = file.link_name_bytes().context("Missing link target")?;
                let target = std::str::from_utf8(&link)?.to_owned();
                if typ.is_symlink() {
                    Kind::Symlink(target)
                } else {
                    Kind::Hardlink(target)
                }
            } else {
                bail!("Unsupported TAR member")
            };
            let data = read_exact_member(file, size)?;
            emit(Member { path, kind, data })?;
        }
        // Force gzip trailer/CRC verification even after the TAR end marker.
        let mut block = [0; 8192];
        loop {
            let n = stream.read(&mut block)?;
            if n == 0 {
                break;
            }
            ensure!(
                block[..n].iter().all(|b| *b == 0),
                "Unexpected trailing data"
            );
        }
        ensure!(stream.limit() > 0, "TAR stream exceeds limit");
    }
    Ok(())
}

pub fn file_hash(path: &Path) -> Result<String> {
    let mut sha = Sha256::new();
    io::copy(&mut File::open(path)?, &mut sha)?;
    Ok(format!("{:x}", sha.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inventory_limits_and_paths() -> Result<()> {
        for invalid in [
            "", "../x", "/x", "x/../z", "a//b", "a/./b", "a\\b", "a:b", "a\0",
        ] {
            assert!(Budget::default().charge(invalid, 1).is_err());
        }
        let mut budget = Budget::default();
        budget.charge("A", EXPANDED)?;
        assert!(budget.charge("a", 0).is_err());
        assert!(budget.charge("x", u64::MAX).is_err());
        let mut count = Budget::default();
        for i in 0..MAX_COUNT {
            count.charge(&i.to_string(), 0)?;
        }
        assert!(count.charge("overflow", 0).is_err());
        assert!(read_exact_member(&b"x"[..], 2).is_err());
        assert!(read_exact_member(&b"xx"[..], 1).is_err());
        Ok(())
    }
}
