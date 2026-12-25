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
    let input = (label == "first_launch")
        .then(|| format!("\n/cat probe.txt\n/search {}\n/quit\n", PROBE.trim()));
    run_checked(
        binary,
        project,
        home,
        label,
        args,
        markers,
        0,
        input.as_deref(),
    )
}

#[allow(clippy::too_many_arguments)]
fn run_checked(
    binary: &Path,
    project: &Path,
    home: &Path,
    label: &str,
    args: &[&str],
    markers: &[&str],
    expected_exit: i32,
    input: Option<&str>,
) -> Result<()> {
    let out = home.join(format!("{label}.stdout"));
    let err = home.join(format!("{label}.stderr"));
    let stdin = if let Some(script) = input {
        let path = home.join(format!("{label}.stdin"));
        fs::write(&path, script)?;
        Stdio::from(File::open(path)?)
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
    ensure!(
        status.code() == Some(expected_exit),
        "{label}: unexpected exit ({status})"
    );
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
    // macOS temporary paths may contain an alias such as /var.
    let fixture_root = fixture.path().canonicalize()?;
    let home = fixture_root.join("isolated home");
    let project = fixture_root.join("synthetic project");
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
    // Exercise the actual manual guide and its read-only integration check,
    // against a disposable synthetic Laravel-shaped directory, not PHP.
    let guided = home.join("guided-bundle");
    let guided_arg = guided.to_str().context("UTF-8 guide bundle path")?;
    run_checked(
        &binary, &project, &home, "laravel_guide_export",
        &["laravel-guide", "--emit", guided_arg], &[], 0,
        Some("crud\nSmokeNote\nsmoke_notes\nsmoke-notes\n2026_12_23_180006\nyes\ntitle string required 40\ndone\nexport\n"),
    )?;
    ensure!(
        fs::read(guided.join("tinybuilder-plan.json"))?
            == fs::read(bundle.join("tinybuilder-plan.json"))?,
        "Manual guide export differs from the plan export"
    );
    for artifact in files {
        let path = artifact["path"].as_str().context("Laravel artifact path")?;
        ensure!(
            fs::read(guided.join(path))? == fs::read(bundle.join(path))?,
            "Manual guide artifact differs from the plan export"
        );
    }

    let app = home.join("synthetic Laravel app");
    for folder in [
        "app/Models",
        "app/Http/Controllers",
        "database/migrations",
        "resources/views",
        "routes",
    ] {
        fs::create_dir_all(app.join(folder))?;
    }
    let composer = r#"{"require":{"laravel/framework":"^13.0"}}"#;
    let routes = "<?php\n// Synthetic app route file.\n";
    fs::write(app.join("composer.json"), composer)?;
    fs::write(app.join("routes/web.php"), routes)?;
    let app_arg = app.to_str().context("UTF-8 synthetic app path")?;
    let check = [
        "laravel-preflight",
        "--bundle",
        guided_arg,
        "--project",
        app_arg,
    ];
    run_checked(
        &binary,
        &project,
        &home,
        "laravel_preflight_review",
        &check,
        &["REVIEW REQUIRED", "No files written."],
        3,
        None,
    )?;
    ensure!(
        fs::read_to_string(app.join("routes/web.php"))? == routes,
        "Read-only preflight modified custom routes"
    );
    let bare = "<?php\n";
    fs::write(app.join("routes/web.php"), bare)?;
    let patch = home.join("review.patch");
    let mut export = check.to_vec();
    export.extend(["--patch", patch.to_str().context("UTF-8 patch path")?]);
    run_checked(
        &binary,
        &project,
        &home,
        "laravel_review_patch",
        &export,
        &["REVIEW REQUIRED", "SHA-256", "no patch applied"],
        3,
        None,
    )?;
    let diff = fs::read_to_string(patch)?;
    let registration = manifest["registration"].as_str().context("Registration")?;
    ensure!(
        diff.matches("diff --git ").count() == files.len() + 1
            && diff.ends_with(&format!("+{registration}\n")),
        "Unexpected review patch"
    );
    ensure!(
        fs::read_to_string(app.join("routes/web.php"))? == bare,
        "Patch export modified routes"
    );
    fs::write(app.join("routes/web.php"), routes)?;
    for artifact in files {
        let path = artifact["path"].as_str().context("Laravel artifact path")?;
        ensure!(
            diff.contains(&format!("+++ b/{path}\n")),
            "Missing patch file"
        );
        ensure!(!app.join(path).exists(), "Preflight wrote a planned file");
    }
    let collision = app.join("app/Models/TinyBuilder/SmokeNote.php");
    fs::create_dir_all(collision.parent().context("Synthetic model parent")?)?;
    fs::write(&collision, "existing synthetic file")?;
    run_checked(
        &binary,
        &project,
        &home,
        "laravel_preflight_blocked",
        &check,
        &["BLOCKED: destination already exists"],
        1,
        None,
    )?;
    ensure!(
        fs::read_to_string(&collision)? == "existing synthetic file"
            && fs::read_to_string(app.join("composer.json"))? == composer
            && fs::read_to_string(app.join("routes/web.php"))? == routes,
        "Preflight modified a synthetic app file"
    );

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
