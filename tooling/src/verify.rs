//! Static verification only. Authority comes from independent expected digests,
//! never from the candidate's own JSON or from executing a packaged helper.
use crate::{
    archive::{self, Kind},
    runtime::{self, Pin},
};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

fn check_name(path: &str) -> Result<()> {
    let lower = path.to_ascii_lowercase();
    for part in lower.split('/') {
        ensure!(
            !matches!(
                part,
                "" | "."
                    | ".."
                    | ".git"
                    | ".venv"
                    | "__pycache__"
                    | ".ssh"
                    | "transcripts"
                    | "private"
                    | "credentials.json"
                    | "id_rsa"
                    | "id_ed25519"
                    | "node_modules"
                    | "vendor"
            ) && !part.starts_with(".env")
                && !part.ends_with(['.', ' '])
                && part
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_+.-".contains(&c)),
            "Forbidden package path"
        );
    }
    let ext = lower.rsplit('.').next().unwrap();
    ensure!(
        !matches!(
            ext,
            "gguf"
                | "safetensors"
                | "sqlite"
                | "sqlite3"
                | "db"
                | "pem"
                | "p12"
                | "pfx"
                | "key"
                | "jsonl"
                | "pt"
                | "pth"
                | "onnx"
                | "bin"
                | "py"
                | "pyc"
                | "whl"
        ),
        "Forbidden payload"
    );
    Ok(())
}

fn native(data: &[u8], pin: &Pin) -> Result<()> {
    let ok = match pin.os {
        "windows" if data.starts_with(b"MZ") && data.len() >= 64 => {
            let off = u32::from_le_bytes(data[60..64].try_into()?) as usize;
            off >= 64
                && data
                    .get(off..)
                    .is_some_and(|rest| rest.starts_with(b"PE\0\0\x64\x86"))
        }
        "linux" => data.starts_with(b"\x7fELF\x02\x01") && data.get(18..20) == Some(&[62, 0]),
        "macos" => data.len() >= 32 && data.starts_with(b"\xcf\xfa\xed\xfe\x0c\0\0\x01"),
        _ => false,
    };
    ensure!(ok, "Expected target-specific native executable or library");
    Ok(())
}

pub fn payload(path: &str, data: &[u8], pin: &Pin) -> Result<()> {
    check_name(path)?;
    ensure!(
        !data.starts_with(b"GGUF") && !data.starts_with(b"SQLite format 3\0"),
        "Model/database content"
    );
    if path == "tinybuilder"
        || path == "tinybuilder.exe"
        || (path.starts_with("runtime/")
            && !path.starts_with("runtime/LICENSE")
            && path != "runtime/runtime-manifest.json")
        || [
            b"MZ".as_slice(),
            b"\x7fELF",
            b"\xcf\xfa\xed\xfe",
            b"\xfe\xed\xfa",
            b"\xce\xfa\xed\xfe",
            b"\xca\xfe\xba",
        ]
        .iter()
        .any(|magic| data.starts_with(magic))
    {
        native(data, pin)?;
    }
    Ok(())
}

fn regular(path: &Path, limit: u64) -> Result<Vec<u8>> {
    let m = path.symlink_metadata()?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(m.file_attributes() & 0x400 == 0, "Reparse point");
    }
    ensure!(
        m.is_file() && m.len() <= limit,
        "Invalid verification input"
    );
    let mut bytes = vec![];
    use std::io::Read;
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 == m.len(), "Input size changed");
    Ok(bytes)
}

/// Compare a quiescent extracted directory with the independently verified archive.
/// Never launch anything from the directory. Only hash expected, bounded files.
fn installed_tree(root: &Path, records: &BTreeMap<String, Value>) -> Result<()> {
    fn unlinked(path: &Path) -> Result<fs::Metadata> {
        let metadata = path.symlink_metadata()?;
        ensure!(!metadata.file_type().is_symlink(), "Linked installed path");
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            ensure!(metadata.file_attributes() & 0x400 == 0, "Reparse point");
        }
        Ok(metadata)
    }

    ensure!(unlinked(root)?.is_dir(), "Expected installed directory");
    let mut expected_dirs = BTreeSet::new();
    for path in records.keys() {
        let mut parent = path.as_str();
        while let Some((prefix, _)) = parent.rsplit_once('/') {
            ensure!(prefix.matches('/').count() < 32, "Installed path too deep");
            expected_dirs.insert(prefix.to_owned());
            parent = prefix;
        }
    }
    let mut directories = vec![(root.to_path_buf(), String::new())];
    let mut seen = BTreeSet::new();
    let mut files_seen = 0;
    while let Some((dir, prefix)) = directories.pop() {
        for child in dir.read_dir()? {
            let child = child?;
            let name = child.file_name();
            let name = name.to_str().context("Non-UTF-8 installed path")?;
            let relative = if prefix.is_empty() {
                name.to_owned()
            } else {
                format!("{prefix}/{name}")
            };
            check_name(&relative)?;
            ensure!(
                seen.insert(relative.to_ascii_lowercase()),
                "Duplicate installed path"
            );
            let path = child.path();
            let metadata = unlinked(&path)?;
            if metadata.is_dir() {
                ensure!(
                    expected_dirs.remove(&relative),
                    "Unexpected installed directory: {relative}"
                );
                directories.push((path, relative));
                continue;
            }
            let expected = records
                .get(&relative)
                .with_context(|| format!("Unexpected installed file: {relative}"))?;
            let length = expected["bytes"].as_u64().context("Missing byte count")?;
            ensure!(
                metadata.is_file() && metadata.len() == length,
                "Wrong installed file type or size: {relative}"
            );
            let bytes = regular(&path, length)?;
            ensure!(
                bytes.len() as u64 == length && expected["sha256"] == archive::hash(&bytes),
                "Installed file differs from archive: {relative}"
            );
            files_seen += 1;
        }
    }
    ensure!(
        expected_dirs.is_empty() && files_seen == records.len(),
        "Missing installed files or directories"
    );
    Ok(())
}

pub fn package(
    path: &Path,
    artifact: &Path,
    commit: &str,
    digest: &str,
    reviewed: &str,
    installed: Option<&Path>,
) -> Result<()> {
    ensure!(
        commit.len() == 40
            && commit
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
        "Invalid commit"
    );
    let bytes = regular(path, archive::EXPANDED)?;
    let meta: Value = serde_json::from_slice(&regular(artifact, 65536)?)?;
    let pin = runtime::PINS
        .iter()
        .find(|p| meta["target"] == p.target)
        .context("Unknown target")?;
    let version = include_str!("../../rust/PRODUCT_VERSION").trim();
    let root = format!("tinybuilder-{version}-{}", pin.target);
    let filename = format!("{root}.{}", if pin.zip() { "zip" } else { "tar.gz" });
    ensure!(
        path.file_name().and_then(|x| x.to_str()) == Some(&filename)
            && meta["name"] == filename
            && meta["source_commit"] == commit
            && meta["sha256"] == digest
            && archive::hash(&bytes) == digest
            && meta["bytes"] == bytes.len(),
        "Artifact identity mismatch"
    );
    let mut records = BTreeMap::new();
    let mut build = Value::Null;
    let mut build_record = Value::Null;
    let mut manifest = Value::Null;
    let mut runtime_files = BTreeMap::new();
    let mut notices = Value::Null;
    archive::visit(&bytes, pin.zip(), |entry| {
        let name = entry
            .path
            .strip_prefix(&format!("{root}/"))
            .context("Package root mismatch")?;
        ensure!(entry.kind == Kind::Regular, "Invalid member");
        payload(name, &entry.data, pin)?;
        let hash = archive::hash(&entry.data);
        if name == "build.json" {
            ensure!(
                entry.data.len() <= 1 << 20 && hash == reviewed,
                "Reviewed build inventory mismatch"
            );
            build = serde_json::from_slice(&entry.data)?;
            build_record = json!({"bytes":entry.data.len(),"path":name,"sha256":hash});
            return Ok(());
        }
        if name == "runtime/runtime-manifest.json" {
            ensure!(entry.data.len() <= 1 << 20, "Oversized runtime manifest");
            manifest = serde_json::from_slice(&entry.data)?;
        } else if let Some(file) = name.strip_prefix("runtime/") {
            ensure!(!file.contains('/'), "Nested runtime");
            runtime_files.insert(file.to_owned(), hash.clone());
        } else if name == "crate-notices/inventory.json" {
            notices = serde_json::from_slice(&entry.data)?;
        }
        records.insert(
            name.to_owned(),
            json!({"bytes":entry.data.len(),"path":name,"sha256":hash}),
        );
        Ok(())
    })?;
    let manifest_hash = &records
        .get("runtime/runtime-manifest.json")
        .context("Missing manifest")?["sha256"];
    ensure!(
        build["source_commit"] == commit
            && build["target"] == pin.target
            && build["product_version"] == version
            && build["runtime_source_commit"] == runtime::UPSTREAM
            && build["runtime_revision"] == runtime::REV
            && build["runtime_archive_sha256"] == pin.sha
            && build["runtime_manifest_sha256"] == *manifest_hash,
        "Build identity mismatch"
    );
    for name in [
        "LICENSE",
        "README.md",
        "runtime/LICENSE",
        "runtime/LICENSE-jsonhpp",
        "runtime/LICENSE-httplib",
        "crate-notices/crossterm-0.29.0/LICENSE",
        if pin.zip() {
            "tinybuilder.exe"
        } else {
            "tinybuilder"
        },
    ] {
        ensure!(
            records
                .get(name)
                .is_some_and(|r| r["bytes"].as_u64().is_some_and(|n| n > 0)),
            "Missing or empty {name}"
        );
    }
    ensure!(
        notices["target"] == pin.target
            && notices["packages"]
                .as_array()
                .is_some_and(|pkgs| !pkgs.is_empty()),
        "Invalid dependency inventory"
    );
    ensure!(
        runtime_files.contains_key(pin.server())
            && pin.libs.iter().all(|n| runtime_files.contains_key(*n)),
        "Incomplete runtime"
    );
    let deps: BTreeSet<_> = runtime_files
        .keys()
        .filter(|name| name.as_str() != pin.server() && !name.starts_with("LICENSE"))
        .collect();
    ensure!(
        manifest
            == json!({"schema":1,"os":pin.os,"architecture":pin.arch,"backend":"cpu","revision":runtime::REV,
        "archive":pin.file,"archive_sha256":pin.sha,"executable":pin.server(),"files":runtime_files,"native_dependencies":deps}),
        "Runtime inventory mismatch"
    );
    ensure!(
        build["files"] == json!(records.values().collect::<Vec<_>>()),
        "File inventory mismatch"
    );
    if let Some(root) = installed {
        records.insert("build.json".into(), build_record);
        installed_tree(root, &records)?;
        println!("Installed files match the verified archive. No execution or qualification.");
    } else {
        println!("Static archive and inventory verified. No execution or qualification.");
    }
    Ok(())
}

#[test]
fn forbidden_content_and_wrong_architectures_are_rejected() -> Result<()> {
    for name in [
        "../file",
        "C:/x",
        "/app",
        "x//y",
        "x\\y",
        "x/./y",
        "m.GGUF",
        "lib/.env.local",
        "venv/app.py",
        "db.sqlite",
        "private/a",
    ] {
        assert!(check_name(name).is_err(), "{name}");
    }
    let mut pe = vec![0; 70];
    pe[..2].copy_from_slice(b"MZ");
    pe[60] = 64;
    pe[64..].copy_from_slice(b"PE\0\0\x64\x86");
    let mut linux = vec![0; 20];
    linux[..6].copy_from_slice(b"\x7fELF\x02\x01");
    linux[18] = 62;
    let mut mac = vec![0; 32];
    mac[..8].copy_from_slice(b"\xcf\xfa\xed\xfe\x0c\0\0\x01");
    for (i, pin) in runtime::PINS.iter().enumerate() {
        for (j, bytes) in [&pe, &mac, &linux].iter().enumerate() {
            assert_eq!(payload("tinybuilder", bytes, pin).is_ok(), i == j);
        }
        assert!(payload("README.md", b"GGUF", pin).is_err());
        assert!(payload("README.md", b"SQLite format 3\0", pin).is_err());
    }
    Ok(())
}

#[test]
fn independently_bound_archive_and_report() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let pin = &runtime::PINS[2];
    let commit = "a".repeat(40);
    let version = include_str!("../../rust/PRODUCT_VERSION").trim();
    let name = format!("tinybuilder-{version}-{}", pin.target);
    let root = tmp.path();
    let mut linux = vec![0; 20];
    linux[..6].copy_from_slice(b"\x7fELF\x02\x01");
    linux[18] = 62;
    let mut inputs = BTreeMap::new();
    for file in [
        "LICENSE",
        "README.md",
        "crate-notices/crossterm-0.29.0/LICENSE",
    ] {
        inputs.insert(file.to_owned(), b"fixture".to_vec());
    }
    inputs.insert("tinybuilder".into(), linux.clone());
    inputs.insert(
        "crate-notices/inventory.json".into(),
        serde_json::to_vec(
            &json!({"target":pin.target,"packages":[{"name":"crossterm","version":"0.29.0"}]}),
        )?,
    );
    let mut files = BTreeMap::new();
    for file in pin.libs.iter().copied().chain([
        pin.server(),
        "LICENSE",
        "LICENSE-jsonhpp",
        "LICENSE-httplib",
    ]) {
        let body = if file.starts_with("LICENSE") {
            b"fixture".to_vec()
        } else {
            linux.clone()
        };
        files.insert(file, archive::hash(&body));
        inputs.insert(format!("runtime/{file}"), body);
    }
    let manifest = serde_json::to_vec(
        &json!({"schema":1,"os":pin.os,"architecture":pin.arch,"backend":"cpu","revision":runtime::REV,
        "archive":pin.file,"archive_sha256":pin.sha,"executable":pin.server(),"files":files,"native_dependencies":pin.libs.iter().collect::<BTreeSet<_>>()}),
    )?;
    let manifest_digest = archive::hash(&manifest);
    inputs.insert("runtime/runtime-manifest.json".into(), manifest);
    let inventory = inputs
        .iter()
        .map(|(path, bytes)| json!({"path":path,"sha256":archive::hash(bytes),"bytes":bytes.len()}))
        .collect::<Vec<_>>();
    let build = serde_json::to_vec(
        &json!({"source_commit":commit,"target":pin.target,"product_version":version,
        "runtime_revision":runtime::REV,"runtime_source_commit":runtime::UPSTREAM,"runtime_archive_sha256":pin.sha,
        "runtime_manifest_sha256":manifest_digest,"files":inventory}),
    )?;
    let reviewed = archive::hash(&build);
    inputs.insert("build.json".into(), build);
    for (file, bytes) in &inputs {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, bytes)?;
    }
    let path = root.join(format!("{name}.tar.gz"));
    crate::package::write_archive(&path, root, &name, &inputs.keys().cloned().collect(), false)?;
    let digest = archive::file_hash(&path)?;
    let meta = root.join("artifact.json");
    fs::write(
        &meta,
        serde_json::to_vec(
            &json!({"target":pin.target,"source_commit":commit,"name":format!("{name}.tar.gz"),"bytes":path.metadata()?.len(),"sha256":digest}),
        )?,
    )?;
    package(&path, &meta, &commit, &digest, &reviewed, None)?;
    assert!(package(&path, &meta, &commit, &digest, "wrong", None).is_err());
    assert!(package(&path, &meta, &commit, "wrong", &reviewed, None).is_err());
    assert!(package(&path, &meta, &"b".repeat(40), &digest, &reviewed, None).is_err());

    let installed = root.join("installed copy");
    for (file, bytes) in &inputs {
        let path = installed.join(file);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, bytes)?;
    }
    let check = || package(&path, &meta, &commit, &digest, &reviewed, Some(&installed));
    check()?;
    fs::write(installed.join("LICENSE"), b"changed")?;
    assert!(check().is_err(), "same-size change");
    fs::write(installed.join("LICENSE"), &inputs["LICENSE"])?;
    fs::write(installed.join("build.json"), b"{}")?;
    assert!(check().is_err(), "changed build.json");
    fs::write(installed.join("build.json"), &inputs["build.json"])?;
    fs::write(installed.join("extra.txt"), b"extra")?;
    assert!(check().is_err(), "extra file");
    fs::remove_file(installed.join("extra.txt"))?;
    fs::create_dir(installed.join("empty-dir"))?;
    assert!(check().is_err(), "extra directory");
    fs::remove_dir(installed.join("empty-dir"))?;
    fs::remove_file(installed.join("README.md"))?;
    assert!(check().is_err(), "missing file");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join("README.md"), installed.join("README.md"))?;
        assert!(check().is_err(), "symlink in installed tree");
        fs::remove_file(installed.join("README.md"))?;
    }
    fs::write(installed.join("README.md"), &inputs["README.md"])?;
    check()?;
    Ok(())
}
