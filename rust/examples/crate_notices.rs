//! Stage crate notices from locked Cargo metadata; not a legal review.
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const MAX_METADATA: u64 = 16 * 1024 * 1024;
const NOTICE_PREFIXES: &[&str] = &["LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"];
const VENDORED_SOURCE: &str = "path+vendor/crossterm";

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    manifest_path: PathBuf,
    source: Option<String>,
    license: Option<String>,
    license_file: Option<String>,
}

fn single_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.ends_with(['.', ' '])
        && !name
            .chars()
            .any(|c| c.is_control() || "/\\:<>\"|?*".contains(c))
}

fn reparse(metadata: &fs::Metadata) -> bool {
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

fn regular_file(path: &Path) -> Result<bool> {
    match path.symlink_metadata() {
        Ok(meta) => Ok(meta.is_file() && !reparse(&meta)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn inventory(
    rust_root: &Path,
    staging: &Path,
    target: &str,
    mut metadata: Metadata,
) -> Result<Value> {
    ensure!(
        staging.is_dir(),
        "Existing candidate staging directory required"
    );
    let output = staging.join("crate-notices");
    fs::create_dir(&output).context("Create fresh crate notices directory")?;
    metadata
        .packages
        .sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
    let mut records = Vec::new();
    let mut crate_paths = BTreeSet::new();
    for pkg in metadata.packages {
        let source_path = pkg
            .manifest_path
            .parent()
            .context("Missing crate directory")?;
        let source_path = source_path
            .canonicalize()
            .context("Resolve crate directory")?;
        let origin = match pkg.source.as_deref() {
            Some(origin) => origin,
            None if pkg.name == "tinybuilder" && source_path == rust_root.canonicalize()? => {
                continue
            }
            None => {
                ensure!(
                    pkg.name == "crossterm"
                        && pkg.version == "0.29.0"
                        && source_path == rust_root.join("vendor/crossterm").canonicalize()?,
                    "Unreviewed local crate"
                );
                VENDORED_SOURCE
            }
        };
        ensure!(
            single_name(&pkg.name) && single_name(&pkg.version),
            "Invalid crate name or version"
        );
        let identifier = format!("{}-{}", pkg.name, pkg.version);
        ensure!(
            crate_paths.insert(identifier.to_ascii_lowercase()),
            "Duplicate crate notice directory"
        );
        let dest = output.join(identifier);
        let mut names = BTreeSet::new();
        for child in source_path.read_dir()? {
            let child = child?;
            let os_name = child.file_name();
            let Some(name) = os_name.to_str() else {
                continue;
            };
            if NOTICE_PREFIXES
                .iter()
                .any(|p| name.to_ascii_uppercase().starts_with(p))
                && regular_file(&child.path())?
            {
                ensure!(single_name(name), "Invalid crate notice filename");
                names.insert(name.to_owned());
            }
        }
        if let Some(name) = pkg.license_file.as_deref().filter(|name| single_name(name)) {
            names.insert(name.to_owned());
        }
        let mut copied = Vec::new();
        let mut output_names = BTreeSet::new();
        for name in names {
            let input = source_path.join(&name);
            if !regular_file(&input)? {
                continue;
            }
            ensure!(
                output_names.insert(name.to_ascii_lowercase()),
                "Duplicate crate notice filename"
            );
            if copied.is_empty() {
                fs::create_dir(&dest)?;
            }
            fs::copy(input, dest.join(&name)).context("Copy staged crate notice")?;
            copied.push(name);
        }
        ensure!(
            origin != VENDORED_SOURCE || copied.iter().any(|name| name == "LICENSE"),
            "Missing Crossterm license"
        );
        records.push(json!({"name":pkg.name,"version":pkg.version,"source":origin,
            "license":pkg.license,"declared_license_file":pkg.license_file,"copied_notice_files":copied}));
    }
    let report = json!({"status":"locked dependency notice inventory; not legal clearance",
        "target":target,"packages":records});
    let mut file = fs::File::create(output.join("inventory.json"))?;
    serde_json::to_writer_pretty(&mut file, &report)?;
    file.write_all(b"\n")?;
    Ok(report)
}

fn main() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    ensure!(
        args.len() == 3,
        "Usage: crate_notices RUST_ROOT TARGET STAGING < cargo-metadata.json"
    );
    let target = args[1].to_str().context("Expected UTF-8 target")?;
    let mut raw = Vec::new();
    io::stdin()
        .lock()
        .take(MAX_METADATA + 1)
        .read_to_end(&mut raw)?;
    ensure!(
        raw.len() as u64 <= MAX_METADATA,
        "Cargo metadata exceeds limit"
    );
    inventory(
        Path::new(&args[0]),
        Path::new(&args[2]),
        target,
        serde_json::from_slice(&raw)?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(path: &Path, name: &str, license_file: Option<&str>, source: Option<&str>) -> Package {
        Package {
            name: name.into(),
            version: "0.29.0".into(),
            manifest_path: path.join("Cargo.toml"),
            source: source.map(str::to_owned),
            license: Some("MIT".into()),
            license_file: license_file.map(str::to_owned),
        }
    }

    #[test]
    fn preserves_vendor_and_registry_notice_metadata() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path().join("rust");
        let vendor = root.join("vendor/crossterm");
        let registry = tmp.path().join("registry");
        let staging = tmp.path().join("staging");
        fs::create_dir_all(&vendor)?;
        fs::create_dir(&registry)?;
        fs::create_dir(&staging)?;
        fs::write(vendor.join("LICENSE"), b"vendor\n")?;
        fs::write(registry.join("NOTICE"), b"notice\n")?;
        fs::write(registry.join("extra"), b"license\n")?;
        fs::write(registry.join("README"), b"skip\n")?;
        let report = inventory(
            &root,
            &staging,
            "test",
            Metadata {
                packages: vec![
                    pkg(
                        &registry,
                        "fixture",
                        Some("extra"),
                        Some("registry+example"),
                    ),
                    pkg(&root, "tinybuilder", None, None),
                    pkg(&vendor, "crossterm", None, None),
                ],
            },
        )?;
        assert_eq!(report["packages"][0]["source"], VENDORED_SOURCE);
        assert_eq!(
            report["packages"][1]["copied_notice_files"],
            json!(["NOTICE", "extra"])
        );
        let staged = staging.join("crate-notices");
        assert_eq!(
            fs::read(staged.join("crossterm-0.29.0/LICENSE"))?,
            b"vendor\n"
        );
        assert!(!staged.join("fixture-0.29.0/README").exists());
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(staged.join("inventory.json"))?)?,
            report
        );
        Ok(())
    }

    #[test]
    fn does_not_copy_nested_declared_license() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let registry = tmp.path().join("registry");
        let staging = tmp.path().join("staging");
        fs::create_dir(&registry)?;
        fs::create_dir(&staging)?;
        fs::write(tmp.path().join("outside"), b"not a notice")?;
        let report = inventory(
            tmp.path(),
            &staging,
            "test",
            Metadata {
                packages: vec![pkg(
                    &registry,
                    "fixture",
                    Some("../outside"),
                    Some("registry+example"),
                )],
            },
        )?;
        assert_eq!(report["packages"][0]["copied_notice_files"], json!([]));
        assert!(!staging.join("crate-notices/fixture-0.29.0").exists());
        Ok(())
    }

    #[test]
    fn unreviewed_local_crate_and_vendor_without_license_fail() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let vendor = tmp.path().join("vendor/crossterm");
        fs::create_dir_all(&vendor)?;
        for (name, message) in [
            ("other", "Unreviewed local crate"),
            ("crossterm", "Missing Crossterm license"),
        ] {
            let stage = tmp.path().join(name);
            fs::create_dir(&stage)?;
            let error = inventory(
                tmp.path(),
                &stage,
                "test",
                Metadata {
                    packages: vec![pkg(&vendor, name, None, None)],
                },
            )
            .unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
        }
        Ok(())
    }
}
