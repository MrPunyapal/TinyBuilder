//! The synthetic route has no archive argument, server launch, or output directory.
use crate::{
    archive::{self, Kind},
    repo,
    runtime::{self, create, json_bytes, Pin, REV, UPSTREAM},
};
use anyhow::{ensure, Context, Result};
use flate2::{write::GzEncoder, Compression};
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Read, Seek, Write},
    path::Path,
    process::Command,
    time::{Duration, Instant},
};
use zip::{write::SimpleFileOptions, ZipWriter};

pub(crate) fn command(
    cmd: &mut Command,
    input: &[u8],
    seconds: u64,
    negative: bool,
) -> Result<Vec<u8>> {
    let mut stdin = tempfile::tempfile()?;
    stdin.write_all(input)?;
    stdin.rewind()?;
    let mut out = tempfile::tempfile()?;
    let mut err = tempfile::tempfile()?;
    let mut child = cmd
        .stdin(stdin)
        .stdout(out.try_clone()?)
        .stderr(err.try_clone()?)
        .spawn()
        .with_context(|| format!("Launch {cmd:?}"))?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < Duration::from_secs(seconds) => {
                std::thread::sleep(Duration::from_millis(20))
            }
            other => {
                let _ = child.kill();
                let _ = child.wait();
                other?;
                anyhow::bail!("Timeout running {cmd:?}")
            }
        }
    };
    out.rewind()?;
    err.rewind()?;
    let mut stderr = String::new();
    err.take(65536).read_to_string(&mut stderr)?;
    if negative {
        ensure!(
            status.code().is_some()
                && !status.success()
                && stderr.contains("Packaged runtime manifest authentication failed"),
            "Expected manifest rejection"
        );
    } else {
        ensure!(status.success(), "{cmd:?} failed ({status}): {stderr}");
    }
    ensure!(out.metadata()?.len() <= 16 << 20, "Excessive tool output");
    let mut result = vec![];
    out.read_to_end(&mut result)?;
    Ok(result)
}

fn executable(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

fn check_source(target: &str, commit: &str) -> Result<&'static Pin> {
    let pin = runtime::PINS
        .iter()
        .find(|p| p.target == target)
        .context("Unsupported target")?;
    ensure!(
        pin.os == std::env::consts::OS && target.starts_with(std::env::consts::ARCH),
        "Native target required"
    );
    let head = command(
        Command::new("git")
            .current_dir(repo())
            .args(["rev-parse", "HEAD"]),
        &[],
        30,
        false,
    )?;
    ensure!(
        commit.len() == 40 && std::str::from_utf8(&head)?.trim() == commit,
        "Checkout SHA mismatch"
    );
    Ok(pin)
}

pub(crate) fn write_archive(
    path: &Path,
    root: &Path,
    name: &str,
    paths: &BTreeSet<String>,
    zip: bool,
) -> Result<()> {
    let output = File::create_new(path)?;
    if zip {
        let mut z = ZipWriter::new(output);
        for file in paths {
            z.start_file(
                format!("{name}/{file}"),
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
            )?;
            io::copy(&mut File::open(root.join(file))?, &mut z)?;
        }
        z.finish()?;
    } else {
        let mut tar = tar::Builder::new(GzEncoder::new(output, Compression::default()));
        for file in paths {
            let mut input = File::open(root.join(file))?;
            let mut header = tar::Header::new_gnu();
            header.set_size(input.metadata()?.len());
            header.set_mode(
                if matches!(file.as_str(), "tinybuilder" | "runtime/llama-server") {
                    0o755
                } else {
                    0o644
                },
            );
            tar.append_data(&mut header, format!("{name}/{file}"), &mut input)?;
        }
        tar.into_inner()?.finish()?;
    }
    Ok(())
}

// Only the exact file names from the trusted staging inventory can be
// materialized. Never run a file until all bytes have been checked.
fn unpack(
    bytes: &[u8],
    dest: &Path,
    name: &str,
    mut expected: BTreeSet<String>,
    zip: bool,
) -> Result<()> {
    let prefix = format!("{name}/");
    archive::visit(bytes, zip, |m| {
        let relative = m
            .path
            .strip_prefix(&prefix)
            .context("Unexpected archive root")?;
        ensure!(
            m.kind == Kind::Regular && expected.remove(relative),
            "Unexpected package member"
        );
        let path = dest.join(relative);
        fs::create_dir_all(path.parent().unwrap())?;
        create(
            &path,
            &m.data,
            matches!(relative, "tinybuilder" | "runtime/llama-server"),
        )
    })?;
    ensure!(expected.is_empty(), "Missing package files");
    Ok(())
}

fn doctor(root: &Path, project: &Path, negative: bool) -> Result<()> {
    let result = command(
        Command::new(root.join(executable("tinybuilder")))
            .current_dir(project)
            .args(["doctor", "--project", ".", "--runtime"])
            .arg(root.join("runtime")),
        &[],
        30,
        negative,
    )?;
    ensure!(
        negative || std::str::from_utf8(&result)?.contains("Runtime inventory verified"),
        "Missing runtime validation"
    );
    Ok(())
}

fn check_runtime(root: &Path, project: &Path, pin: &Pin) -> Result<()> {
    doctor(root, project, false)?;
    let runtime = root.join("runtime");
    let path = runtime.join("runtime-manifest.json");
    let original = fs::read(&path)?;
    let mut changed = original.clone();
    changed.push(b'\n');
    fs::write(&path, changed)?;
    let rejection = doctor(root, project, true);
    fs::write(path, original)?;
    rejection?;
    // Retain the manual packaging job's version check only for the
    // production pin after the native inventory and tamper checks.
    let mut cmd = Command::new(runtime.join(pin.server()));
    if pin.os == "linux" {
        cmd.env("LD_LIBRARY_PATH", &runtime);
    }
    command(cmd.arg("--version").current_dir(runtime), &[], 30, false)?;
    Ok(())
}

fn guided_files(binary: &str, target: &str, notices: &Value) -> Result<BTreeSet<String>> {
    ensure!(notices["target"] == target, "Wrong notice target");
    let mut files = [
        binary,
        "LICENSE",
        "README.md",
        "build.json",
        "crate-notices/inventory.json",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<BTreeSet<_>>();
    let packages = notices["packages"]
        .as_array()
        .context("Missing crate inventory")?;
    ensure!(!packages.is_empty(), "Empty crate inventory");
    for pkg in packages {
        let name = pkg["name"].as_str().context("Missing crate name")?;
        let version = pkg["version"].as_str().context("Missing crate version")?;
        let copied = pkg["copied_notice_files"]
            .as_array()
            .context("Missing notices")?;
        ensure!(
            !copied.is_empty(),
            "Review missing notice for {name}-{version}"
        );
        for file in copied {
            let file = file.as_str().context("Invalid notice")?;
            files.insert(format!("crate-notices/{name}-{version}/{file}"));
        }
    }
    Ok(files)
}

pub enum Mode<'a> {
    Synthetic,
    Guided(&'a Path),
    Candidate(&'a Path, &'a Path),
}

pub fn build(target: &str, commit: &str, mode: Mode<'_>) -> Result<()> {
    let pin = check_source(target, commit)?;
    let rust = repo().join("rust");
    let tmp = tempfile::Builder::new()
        .prefix("native package ")
        .tempdir()?;
    let version = include_str!("../../rust/PRODUCT_VERSION").trim();
    ensure!(
        version
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c)),
        "Bad version"
    );
    let (name, archive, output, readme) = match mode {
        Mode::Synthetic => (
            format!("synthetic-{target}"),
            None,
            None,
            "docs/CANDIDATE_QUICKSTART.md",
        ),
        Mode::Guided(out) => (
            format!("tinybuilder-guided-{version}-{target}"),
            None,
            Some(out),
            "docs/GUIDED_PREVIEW.md",
        ),
        Mode::Candidate(input, out) => (
            format!("tinybuilder-{version}-{target}"),
            Some(input),
            Some(out),
            "docs/CANDIDATE_QUICKSTART.md",
        ),
    };
    let guided = output.is_some() && archive.is_none();
    let root = tmp.path().join(&name);
    fs::create_dir(&root)?;
    let mut build = Command::new("cargo");
    build
        .current_dir(&rust)
        .args([
            "build",
            "--locked",
            "--offline",
            "--release",
            "--target",
            target,
            "--bin",
            "tinybuilder",
            "--example",
            "native_package_smoke",
            "--example",
            "crate_notices",
            "--example",
            "package_inventory",
        ])
        .env_remove("TINYBUILDER_RUNTIME_MANIFEST_SHA256");
    let (target_dir, manifest) = if let Some(output) = output {
        ensure!(!output.try_exists()?, "Choose a new output directory");
        ensure!(
            command(
                Command::new("git")
                    .current_dir(repo())
                    .args(["status", "--porcelain"]),
                &[],
                30,
                false
            )?
            .is_empty(),
            "Packaging requires a clean checkout"
        );
        let manifest = archive
            .map(|input| runtime::stage(pin, input, &root.join("runtime")))
            .transpose()?;
        if let Some(digest) = &manifest {
            build.env("TINYBUILDER_RUNTIME_MANIFEST_SHA256", digest);
        }
        (tmp.path().join("target"), manifest)
    } else {
        create(
            &root.join("synthetic.txt"),
            b"model-free fixture only",
            false,
        )?;
        (rust.join("target"), None)
    };
    ensure!(
        build
            .arg("--target-dir")
            .arg(&target_dir)
            .status()?
            .success(),
        "Native build failed"
    );
    let release = target_dir.join(target).join("release");
    let helper = |name: &str| release.join("examples").join(executable(name));
    let binary = executable("tinybuilder");
    fs::copy(release.join(&binary), root.join(&binary))?;
    fs::copy(repo().join("LICENSE"), root.join("LICENSE"))?;
    fs::copy(repo().join(readme), root.join("README.md"))?;
    let metadata = command(
        Command::new("cargo").current_dir(&rust).args([
            "metadata",
            "--locked",
            "--offline",
            "--filter-platform",
            target,
            "--format-version",
            "1",
        ]),
        &[],
        120,
        false,
    )?;
    command(
        Command::new(helper("crate_notices"))
            .arg(&rust)
            .arg(target)
            .arg(&root),
        &metadata,
        120,
        false,
    )?;
    let project = tmp.path().join("separate project");
    fs::create_dir(&project)?;
    let probe = project.join("probe.txt");
    fs::write(&probe, "unpacked-smoke-marker")?;
    let smoke = |dir: &Path| -> Result<()> {
        if guided {
            let actual = command(
                Command::new(dir.join(&binary))
                    .arg("--version")
                    .current_dir(&project),
                &[],
                30,
                false,
            )?;
            ensure!(
                std::str::from_utf8(&actual)?.trim() == format!("tinybuilder {version}"),
                "Product version mismatch"
            );
        }
        command(
            Command::new(helper("native_package_smoke"))
                .arg(dir.join(&binary))
                .current_dir(&project),
            &[],
            240,
            false,
        )?;
        Ok(())
    };
    let inventory = helper("package_inventory");
    let recorded = command(
        Command::new(&inventory).arg("record").arg(&root),
        &[],
        120,
        false,
    )?;
    let files: Value = serde_json::from_slice(&recorded)?;
    let mut paths = BTreeSet::from(["build.json".to_string()]);
    for row in files.as_array().context("Invalid inventory")? {
        ensure!(
            paths.insert(row["path"].as_str().context("Missing path")?.to_owned()),
            "Duplicate file"
        );
    }
    if guided {
        let notices =
            serde_json::from_slice(&fs::read(root.join("crate-notices/inventory.json"))?)?;
        ensure!(
            paths == guided_files(&binary, target, &notices)?,
            "Missing or unexpected preview payload"
        );
    }
    for name in paths.iter().filter(|name| name.as_str() != "build.json") {
        crate::verify::payload(name, &fs::read(root.join(name))?, pin)
            .with_context(|| format!("Invalid package member {name}"))?;
    }
    smoke(&root)?;
    if archive.is_some() {
        check_runtime(&root, &project, pin)?;
    }
    let report = if let Some(digest) = manifest {
        json!({"product_version":version,"source_commit":commit,"target":target,"runtime_revision":REV,
        "runtime_source_commit":UPSTREAM,"runtime_archive_sha256":pin.sha,"runtime_manifest_sha256":digest,
        "signing":"unsigned; not notarized","status":"unqualified candidate; not for public distribution","files":files})
    } else if guided {
        json!({"product_version":version,"source_commit":commit,"target":target,
        "signing":"unsigned; not notarized","status":"guided Laravel developer preview",
        "bundled_runtime":false,"bundled_model":false,"files":files})
    } else {
        json!({"status":"synthetic only","files":files})
    };
    let raw = json_bytes(&report)?;
    ensure!(raw.len() <= 1 << 20, "Build report too large");
    create(&root.join("build.json"), &raw, false)?;
    let filename = format!("{name}.{}", if pin.zip() { "zip" } else { "tar.gz" });
    let package = tmp.path().join(&filename);
    write_archive(&package, &root, &name, &paths, pin.zip())?;
    let installed = tmp.path().join("unpack").join(&name);
    let bytes = fs::read(&package)?;
    unpack(&bytes, &installed, &name, paths, pin.zip())?;
    ensure!(
        fs::read(installed.join("build.json"))? == raw,
        "Build metadata mismatch"
    );
    command(
        Command::new(&inventory).arg("verify").arg(&installed),
        &recorded,
        120,
        false,
    )?;
    smoke(&installed)?;
    if archive.is_some() {
        doctor(&installed, &project, false)?;
    }
    fs::remove_dir_all(&installed)?;
    ensure!(
        project.read_dir()?.count() == 1 && fs::read(&probe)? == b"unpacked-smoke-marker",
        "Project changed"
    );
    if let Some(out) = output {
        fs::create_dir(out)?;
        create(&out.join(&filename), &bytes, false)?;
        let digest = archive::hash(&bytes);
        ensure!(
            archive::file_hash(&out.join(&filename))? == digest,
            "Output mismatch"
        );
        create(
            &out.join("artifact.json"),
            &json_bytes(&json!({"name":filename,"bytes":bytes.len(),
            "sha256":digest,"source_commit":commit,"target":target}))?,
            false,
        )?;
        println!("Unqualified package verified");
    } else {
        println!("Synthetic round trip passed for {target} at {commit}. No runtime, model or retained artifact.");
    }
    tmp.close()?;
    Ok(())
}

#[test]
fn guided_inventory_requires_target_notices_and_only_one_product() -> Result<()> {
    let mut report = json!({"target":"test","packages":[{"name":"dep","version":"1","copied_notice_files":["LICENSE"]}]});
    let paths = guided_files("tinybuilder", "test", &report)?;
    assert_eq!(paths.len(), 6);
    assert!(paths.contains("tinybuilder") && paths.contains("crate-notices/dep-1/LICENSE"));
    assert!(guided_files("tinybuilder", "other", &report).is_err());
    report["packages"][0]["copied_notice_files"] = json!([]);
    assert!(guided_files("tinybuilder", "test", &report).is_err());
    Ok(())
}

#[test]
fn both_formats_preserve_exact_inventory() -> Result<()> {
    for zip in [true, false] {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        fs::create_dir(root.join("nested"))?;
        fs::write(root.join("nested/a"), b"ok")?;
        let paths = BTreeSet::from(["nested/a".to_owned()]);
        let archive = root.join("archive");
        write_archive(&archive, root, "pkg", &paths, zip)?;
        let bytes = fs::read(archive)?;
        let dest = root.join("dest");
        assert!(unpack(&bytes, &dest, "pkg", BTreeSet::new(), zip).is_err());
        assert!(unpack(&bytes, &dest, "other", paths.clone(), zip).is_err());
        unpack(&bytes, &dest, "pkg", paths, zip)?;
        assert_eq!(fs::read(dest.join("nested/a"))?, b"ok");
    }
    Ok(())
}
