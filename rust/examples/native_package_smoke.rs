//! Model-free smoke checks for a trusted native TinyBuilder binary.
//! Does not start a runtime or qualify an install, runtime, or model.
use anyhow::{bail, ensure, Context, Result};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const PROBE: &str = "tinybuilder-package-smoke-fact\n";
const OUTPUT_LIMIT: u64 = 65_536;
const TIME_LIMIT: Duration = Duration::from_secs(30);

fn run(
    binary: &Path,
    project: &Path,
    home: &Path,
    label: &str,
    args: &[&str],
    marker: &str,
) -> Result<()> {
    let out = home.join(format!("{label}.stdout"));
    let err = home.join(format!("{label}.stderr"));
    let mut cmd = Command::new(binary);
    cmd.current_dir(project)
        .args(args)
        .env_clear()
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("LOCALAPPDATA", home)
        .env("APPDATA", home)
        .env("XDG_CONFIG_HOME", home)
        .env("XDG_CACHE_HOME", home)
        .env("XDG_DATA_HOME", home)
        .env("TEMP", home)
        .env("TMP", home)
        .env("TMPDIR", home)
        .stdin(Stdio::null())
        .stdout(File::create(&out)?)
        .stderr(File::create(&err)?);
    // Windows may need its system directory for DLL loading. No inherited PATH,
    // model settings, package managers, user config, or interpreter are used.
    for key in ["SystemRoot", "WINDIR"] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    let start = Instant::now();
    let mut child = cmd
        .spawn()
        .with_context(|| format!("{label}: native launch failed"))?;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error).with_context(|| format!("{label}: unable to wait"));
            }
        }
        let over_limit = [&out, &err]
            .iter()
            .any(|path| fs::metadata(path).map_or(true, |meta| meta.len() > OUTPUT_LIMIT));
        if over_limit || start.elapsed() >= TIME_LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            bail!("{label}: exceeded output or timing limit");
        }
        thread::sleep(Duration::from_millis(10));
    };
    ensure!(status.success(), "{label}: command failed ({status})");
    ensure!(
        [&out, &err]
            .iter()
            .all(|path| fs::metadata(path).is_ok_and(|meta| meta.len() <= OUTPUT_LIMIT)),
        "{label}: output limit exceeded"
    );
    ensure!(
        fs::read_to_string(out)?.contains(marker),
        "{label}: expected evidence missing"
    );
    println!("{label}: pass");
    Ok(())
}

fn smoke(binary: &Path) -> Result<()> {
    let binary = binary
        .canonicalize()
        .context("Resolve the trusted TinyBuilder executable")?;
    ensure!(
        binary.is_file(),
        "Provide a trusted native TinyBuilder executable"
    );
    let fixture = tempfile::Builder::new()
        .prefix("tinybuilder native smoke ")
        .tempdir()?;
    let home = fixture.path().join("isolated home");
    let project = fixture.path().join("synthetic project");
    fs::create_dir(&home)?;
    fs::create_dir(&project)?;
    let probe = project.join("probe.txt");
    fs::write(&probe, PROBE)?;
    run(&binary, &project, &home, "help", &["--help"], "Usage:")?;
    run(
        &binary,
        &project,
        &home,
        "version",
        &["--version"],
        "tinybuilder ",
    )?;
    run(
        &binary,
        &project,
        &home,
        "doctor",
        &["doctor", "--project", "."],
        "Native Rust executable",
    )?;
    run(
        &binary,
        &project,
        &home,
        "read",
        &["read", "probe.txt", "--project", "."],
        PROBE.trim(),
    )?;
    run(
        &binary,
        &project,
        &home,
        "search",
        &["search", PROBE.trim(), "--project", "."],
        "probe.txt",
    )?;
    run(
        &binary,
        &project,
        &home,
        "inspect",
        &["inspect", "What is in probe.txt?", "--project", "."],
        PROBE.trim(),
    )?;
    let paths = fs::read_dir(&project)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    ensure!(
        paths == [probe.clone()] && fs::read_to_string(&probe)? == PROBE,
        "Synthetic project changed"
    );
    fixture.close().context("Remove isolated smoke fixture")?;
    println!("Model-free native smoke passed; clean-host and release qualification are separate.");
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let binary = PathBuf::from(
        args.next()
            .context("Usage: native_package_smoke TRUSTED_TINYBUILDER_BINARY")?,
    );
    ensure!(
        args.next().is_none(),
        "Expected exactly one executable path"
    );
    smoke(&binary)
}
