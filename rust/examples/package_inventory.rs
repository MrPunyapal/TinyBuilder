//! Byte inventory for files staged into a native TinyBuilder candidate.
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, Metadata};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const MAX_DEPTH: usize = 32;
const MAX_ENTRIES: usize = 20_000;
const MAX_INVENTORY: u64 = 4 * 1024 * 1024;
const BUILD_REPORT: &str = "build.json";

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Record {
    bytes: u64,
    path: String,
    sha256: String,
}

fn reparse_point(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = metadata;
        false
    }
}

fn check_metadata(metadata: &Metadata) -> Result<()> {
    ensure!(
        !metadata.file_type().is_symlink() && !reparse_point(metadata),
        "Linked candidate paths are not allowed"
    );
    Ok(())
}

fn file_digest(path: &Path, expected_len: u64) -> Result<String> {
    let mut file = File::open(path)?;
    let mut sha = Sha256::new();
    let count = io::copy(&mut file, &mut sha)?;
    ensure!(
        count == expected_len && file.metadata()?.len() == expected_len,
        "Candidate file size changed while reading"
    );
    Ok(format!("{:x}", sha.finalize()))
}

fn validate_name(name: &str) -> Result<()> {
    ensure!(
        !name.is_empty()
            && name != "."
            && name != ".."
            && !name.ends_with(['.', ' '])
            && !name
                .chars()
                .any(|c| c.is_control() || "/\\:<>\"|?*".contains(c)),
        "Candidate path cannot be represented as a portable archive path"
    );
    Ok(())
}

struct Walker {
    entries: usize,
    names: BTreeSet<String>,
    files: BTreeMap<String, Record>,
    checking: bool,
}

impl Walker {
    fn walk(&mut self, directory: &Path, prefix: &str, depth: usize) -> Result<()> {
        ensure!(
            depth <= MAX_DEPTH,
            "Candidate directory depth limit exceeded"
        );
        for entry in directory.read_dir()? {
            self.entries += 1;
            ensure!(
                self.entries <= MAX_ENTRIES,
                "Candidate entry limit exceeded"
            );
            let entry = entry?;
            let path = entry.path();
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow::anyhow!("Non-UTF-8 candidate path"))?;
            validate_name(&name)?;
            let relative = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            ensure!(
                self.names.insert(relative.to_ascii_lowercase()),
                "Duplicate candidate path"
            );
            let meta = path.symlink_metadata()?;
            check_metadata(&meta)?;
            if relative.eq_ignore_ascii_case(BUILD_REPORT) {
                ensure!(
                    self.checking && relative == BUILD_REPORT && meta.is_file(),
                    "Reserved candidate build report path"
                );
            } else if meta.is_dir() {
                self.walk(&path, &relative, depth + 1)?;
            } else {
                ensure!(meta.is_file(), "Candidate contains a non-regular file");
                let bytes = meta.len();
                let sha256 = file_digest(&path, bytes)?;
                self.files.insert(
                    relative.clone(),
                    Record {
                        path: relative,
                        bytes,
                        sha256,
                    },
                );
            }
        }
        Ok(())
    }
}

fn inventory(root: &Path, checking: bool) -> Result<Vec<Record>> {
    let meta = root
        .symlink_metadata()
        .context("Inspect candidate directory")?;
    check_metadata(&meta)?;
    ensure!(meta.is_dir(), "Candidate directory required");
    let mut walker = Walker {
        entries: 0,
        names: BTreeSet::new(),
        files: BTreeMap::new(),
        checking,
    };
    walker.walk(root, "", 0)?;
    ensure!(!walker.files.is_empty(), "Candidate has no tracked files");
    if checking {
        ensure!(
            walker.names.contains(BUILD_REPORT),
            "Unpacked candidate is missing its build report"
        );
    }
    Ok(walker.files.into_values().collect())
}

fn verify(root: &Path, mut expected: Vec<Record>) -> Result<()> {
    expected.sort_by(|a, b| a.path.cmp(&b.path));
    ensure!(
        inventory(root, true)? == expected,
        "Unpacked file inventory mismatch"
    );
    Ok(())
}

fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    ensure!(
        args.len() == 2,
        "Usage: package_inventory record|verify DIRECTORY"
    );
    let root = PathBuf::from(&args[1]);
    if args[0] == "record" {
        serde_json::to_writer(io::stdout().lock(), &inventory(&root, false)?)?;
    } else if args[0] == "verify" {
        let mut raw = Vec::new();
        io::stdin()
            .lock()
            .take(MAX_INVENTORY + 1)
            .read_to_end(&mut raw)?;
        ensure!(
            raw.len() as u64 <= MAX_INVENTORY,
            "Expected inventory exceeds size limit"
        );
        verify(&root, serde_json::from_slice(&raw)?)?;
    } else {
        anyhow::bail!("Expected record or verify");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn reports_sorted_relative_names_and_known_digests() -> Result<()> {
        let root = tempfile::tempdir()?;
        fs::write(root.path().join("z.txt"), b"abc")?;
        fs::create_dir(root.path().join("assets"))?;
        fs::write(root.path().join("assets/probe.txt"), b"x")?;
        let records = inventory(root.path(), false)?;
        assert_eq!(records[0].path, "assets/probe.txt");
        assert_eq!(records[1].path, "z.txt");
        assert_eq!(records[1].bytes, 3);
        assert_eq!(
            records[1].sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        Ok(())
    }

    #[test]
    fn rejects_modified_extra_and_missing_files() -> Result<()> {
        let root = tempfile::tempdir()?;
        let file = root.path().join("probe.txt");
        fs::write(&file, b"one")?;
        let expected = serde_json::to_string(&inventory(root.path(), false)?)?;
        assert!(verify(root.path(), serde_json::from_str(&expected)?).is_err());
        fs::write(root.path().join(BUILD_REPORT), b"{}")?;
        verify(root.path(), serde_json::from_str(&expected)?)?;
        fs::write(&file, b"two")?;
        assert!(verify(root.path(), serde_json::from_str(&expected)?).is_err());
        fs::write(&file, b"one")?;
        fs::write(root.path().join("extra.txt"), b"extra")?;
        assert!(verify(root.path(), serde_json::from_str(&expected)?).is_err());
        fs::remove_file(root.path().join("extra.txt"))?;
        fs::remove_file(file)?;
        assert!(verify(root.path(), serde_json::from_str(&expected)?).is_err());
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn refuses_linked_files() -> Result<()> {
        use std::os::unix::fs::symlink;
        let root = tempfile::tempdir()?;
        fs::write(root.path().join("probe.txt"), b"test")?;
        symlink("probe.txt", root.path().join("link.txt"))?;
        assert!(inventory(root.path(), false).is_err());
        Ok(())
    }
}
