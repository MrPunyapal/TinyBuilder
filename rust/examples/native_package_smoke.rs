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
    markers: &[&str],
) -> Result<()> {
    let out = home.join(format!("{label}.stdout"));
    let err = home.join(format!("{label}.stderr"));
    let stdin = if label == "first_launch" {
        let input = home.join("first-launch.stdin");
        fs::write(
            &input,
            format!("\n/cat probe.txt\n/search {}\n/quit\n", PROBE.trim()),
        )?;
        Stdio::from(File::open(input)?)
    } else {
        Stdio::null()
    };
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
        .stdin(stdin)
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
    let stdout = fs::read_to_string(out)?;
    ensure!(
        markers.iter().all(|marker| stdout.contains(marker)),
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
    run(&binary, &project, &home, "help", &["--help"], &["Usage:"])?;
    run(
        &binary,
        &project,
        &home,
        "version",
        &["--version"],
        &["tinybuilder "],
    )?;
    run(
        &binary,
        &project,
        &home,
        "doctor",
        &["doctor", "--project", "."],
        &["Native Rust executable"],
    )?;
    run(
        &binary,
        &project,
        &home,
        "read",
        &["read", "probe.txt", "--project", "."],
        &[PROBE.trim()],
    )?;
    run(
        &binary,
        &project,
        &home,
        "search",
        &["search", PROBE.trim(), "--project", "."],
        &["probe.txt"],
    )?;
    run(
        &binary,
        &project,
        &home,
        "inspect",
        &["inspect", "What is in probe.txt?", "--project", "."],
        &[PROBE.trim()],
    )?;
    run(
        &binary,
        &project,
        &home,
        "first_launch",
        &["app", "--project", "."],
        &[
            "Model-free mode",
            "File read verified: probe.txt",
            "probe.txt:1: tinybuilder-package-smoke-fact",
        ],
    )?;
    let spec = home.join("laravel-spec.json");
    fs::write(
        &spec,
        r#"{"schema":1,"model":"SmokeNote","table":"smoke_notes","slug":"smoke-notes","migration":"2026_12_23_180006","web_ui":true,"fields":[{"name":"title","kind":"string","nullable":false,"max_length":40}]}"#,
    )?;
    let spec_arg = spec.to_str().context("UTF-8 spec path")?;
    run(
        &binary,
        &project,
        &home,
        "laravel_preview",
        &["laravel-plan", "--spec", spec_arg],
        &["laravel_crud_plan", "SmokeNote", "resources/views/"],
    )?;
    let bundle = home.join("new-bundle");
    run(
        &binary,
        &project,
        &home,
        "laravel_export",
        &[
            "laravel-plan",
            "--spec",
            spec_arg,
            "--emit",
            bundle.to_str().context("UTF-8 bundle path")?,
        ],
        &["Emitted 5 files", "PHP not executed"],
    )?;
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(bundle.join("tinybuilder-plan.json"))?)?;
    let preview: serde_json::Value =
        serde_json::from_slice(&fs::read(home.join("laravel_preview.stdout"))?)?;
    ensure!(manifest == preview, "Laravel bundle differs from preview");
    let files = manifest["files"].as_array().context("Laravel plan files")?;
    ensure!(files.len() == 5, "Expected five Laravel files");
    for artifact in files {
        let path = artifact["path"].as_str().context("Laravel artifact path")?;
        let content = artifact["content"]
            .as_str()
            .context("Laravel artifact content")?;
        ensure!(
            fs::read_to_string(bundle.join(path))? == content,
            "Laravel bundle content mismatch"
        );
    }
    let prompt = "Private notes with a required title and Blade management screen";
    let migration = "2026_12_23_180006";
    run(
        &binary,
        &project,
        &home,
        "intent_request",
        &[
            "laravel-intent",
            "--prompt",
            prompt,
            "--migration",
            migration,
        ],
        &["messages", "grammar", "max_tokens", prompt],
    )?;
    let proposal = r#"{"model":"SmokeNote","table":"smoke_notes","slug":"smoke-notes","web_ui":true,"fields":[{"name":"title","kind":"string","nullable":false,"max_length":40}]}"#;
    let completion = home.join("scripted-completion.json");
    fs::write(
        &completion,
        serde_json::to_vec(&serde_json::json!({
            "choices":[{"finish_reason":"stop","message":{"role":"assistant","content":proposal}}]
        }))?,
    )?;
    run(
        &binary,
        &project,
        &home,
        "intent_review",
        &[
            "laravel-intent",
            "--prompt",
            prompt,
            "--migration",
            migration,
            "--response",
            completion.to_str().context("UTF-8 completion path")?,
        ],
        &["SmokeNote", "2026_12_23_180006"],
    )?;
    let reviewed: serde_json::Value =
        serde_json::from_slice(&fs::read(home.join("intent_review.stdout"))?)?;
    ensure!(
        reviewed == manifest["spec"],
        "Scripted intent canonical spec differs"
    );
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
