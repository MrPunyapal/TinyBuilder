//! Current Rust-only regression evidence. Never upgrade or reinterpret the
//! historical combined qualification reports as results on this checkout.
use crate::{
    archive::{file_hash, hash},
    audit,
    evidence::{self, git, object},
    package::command,
    repo,
    runtime::{create, json_bytes},
};
use anyhow::{ensure, Context, Result};
use regex::Regex;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, process::Command};
const ORIGINAL: &str = "c08a391f1693115fa943dd852f5f651faf8e9617";
const TREE: &str = "3da6aa3a685c6013712510ff5f43106b44d69d21";
const LOCK: &str = "3bb801a87d591d02a3583e90ad7ae670272160c0fea7e2e7ed1f1dd128fee1c4";
const MAX_LOG: usize = 16 << 20;

fn rev(name: &str) -> Result<String> {
    Ok(String::from_utf8(git(&["rev-parse", name])?)?.trim().into())
}
fn preflight() -> Result<Value> {
    ensure!(
        git(&["status", "--porcelain", "--untracked-files=all"])?.is_empty(),
        "Clean committed checkout required"
    );
    for ancestor in [
        ORIGINAL,
        "87701b1004f2b4e7cd0300352120683dbb8b303b",
        "cc0493af8d9899eaf9585473423197adfc9f62ca",
        "59a9cd9623fdea507769987ac5a656dc7c39b816",
        "1be3d217454f68dd8ee063a8faa5fcbeac50bdba",
        "689189732de18e440af79f28f2532bac3e86c6fb",
    ] {
        git(&["merge-base", "--is-ancestor", ancestor, "HEAD"])?;
    }
    ensure!(
        rev(&format!("{ORIGINAL}^{{tree}}"))? == "d9e9b0a73ddb5c999c279e19f5d9c5d62873b25d"
            && rev("HEAD:rust")? == TREE
            && rev("HEAD:rust/vendor/crossterm")? == "17204b56127021b7a0e3becff1eace257fa6ac7f"
            && rev("HEAD:rust/src/process_windows.rs")?
                == "7ea863b8a64d2b1f17c7805f60c40b84979de989",
        "Unexpected source tree"
    );
    let lock = object("HEAD", "rust/Cargo.lock")?;
    let checkout = fs::read(repo().join("rust/Cargo.lock"))?;
    ensure!(
        hash(&lock) == LOCK
            && (checkout == lock
                || checkout == std::str::from_utf8(&lock)?.replace('\n', "\r\n").as_bytes()),
        "Lock differs"
    );
    audit::verify_vendor()?;
    evidence::verify(None)?;
    Ok(
        json!({"source":rev("HEAD")?,"tree":rev("HEAD^{tree}")?,"rust_tree":TREE,"lock_git_sha256":LOCK,
        "lock_checkout_sha256":hash(&checkout),"tooling_lock_sha256":file_hash(&repo().join("tooling/Cargo.lock"))?,
        "os":std::env::consts::OS,"arch":std::env::consts::ARCH}),
    )
}

fn inspect(raw: &[u8], required: &[String], floor: usize, focused: bool) -> Result<Value> {
    ensure!(!raw.is_empty() && raw.len() <= MAX_LOG, "Invalid log size");
    let log = std::str::from_utf8(raw)?;
    let summary = Regex::new(
        r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; (\d+) filtered out; finished in .+$",
    )?;
    let mut seen = Vec::new();
    let mut passed = 0;
    let mut ignored = 0;
    let mut count = None;
    let mut sums = (0, 0);
    for line in log.lines() {
        if let Some(n) = line.strip_prefix("running ") {
            ensure!(count.is_none(), "Missing summary");
            count = Some(
                n.split_once(' ')
                    .context("Test count")?
                    .0
                    .parse::<usize>()?,
            );
        } else if line.starts_with("test result:") {
            let row = summary
                .captures(line)
                .context("Failed or malformed result")?;
            ensure!(
                count.take() == Some(sums.0 + sums.1)
                    && row[1].parse::<usize>()? == sums.0
                    && row[2].parse::<usize>()? == sums.1
                    && (focused || &row[3] == "0"),
                "Incomplete discovery"
            );
            passed += sums.0;
            ignored += sums.1;
            sums = (0, 0);
        } else if let Some(test) = line.strip_prefix("test ") {
            let (name, state) = test.split_once(" ... ").context("Test row")?;
            ensure!(count.is_some(), "Unexpected test");
            if state == "ok" {
                seen.push(name);
                sums.0 += 1;
            } else {
                ensure!(
                    state == "ignored" || state.starts_with("ignored, "),
                    "Unexpected test outcome"
                );
                sums.1 += 1;
            }
        }
    }
    ensure!(
        passed >= floor
            && count.is_none()
            && (!focused || (passed == required.len() && ignored == 0)),
        "Incomplete suite"
    );
    for name in required {
        ensure!(
            seen.iter().filter(|&&n| n == name).count() == 1,
            "Missing or duplicate control {name}"
        );
    }
    Ok(json!({"sha256":hash(raw),"passed":passed,"ignored":ignored,"exit":0,"required":required}))
}

fn jobs() -> Result<BTreeMap<&'static str, Vec<String>>> {
    let mut names: BTreeMap<String, Vec<String>> =
        serde_json::from_str(include_str!("../controls.json"))?;
    let mut protocol = names.remove("native").context("Native controls")?;
    if cfg!(windows) {
        protocol.extend(names.remove("windows").context("Windows controls")?);
    }
    let mut all = names.remove("tui").context("TUI controls")?;
    all.extend([
        "tests::preserves_vendor_and_registry_notice_metadata".into(),
        "tests::rejects_modified_extra_and_missing_files".into(),
    ]);
    Ok(BTreeMap::from([
        ("focused", protocol),
        ("all", all),
        (
            "tools",
            vec![
                "audit::both_inventories_and_source_pins".into(),
                "evidence::reject_accounting_drift_and_duplicate_keys".into(),
                "oracle::require_genuine_read_and_exact_two_facts".into(),
                "verify::independently_bound_archive_and_report".into(),
                "controls::reject_incomplete_logs".into(),
                "controls::mock_contract".into(),
            ],
        ),
        ("guidance", vec![]),
    ]))
}

fn run_job(name: &str, required: &[String]) -> Result<Vec<u8>> {
    if name == "guidance" {
        let dir = tempfile::tempdir()?;
        let exe = |name: &str| {
            dir.path()
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
        };
        for label in ["checker", "tests"] {
            let mut rustc = Command::new("rustc");
            if label == "tests" {
                rustc.arg("--test");
            }
            command(
                rustc
                    .current_dir(repo())
                    .args([
                        "--edition=2021",
                        "-D",
                        "warnings",
                        ".agents/check_guidance.rs",
                        "-o",
                    ])
                    .arg(exe(label)),
                &[],
                120,
                false,
            )?;
        }
        let result = command(Command::new(exe("checker")).arg(repo()), &[], 30, false)?;
        ensure!(
            std::str::from_utf8(&result)?.trim()
                == "Agent guidance metadata, index and relative links: pass",
            "Guidance failed"
        );
        let mut out = command(&mut Command::new(exe("tests")), &[], 60, false)?;
        out.extend(result);
        return Ok(out);
    }
    let mut cargo = Command::new("cargo");
    cargo.current_dir(repo()).args([
        "test",
        "--locked",
        "--offline",
        "--color",
        "never",
        "--manifest-path",
    ]);
    cargo.arg(if name == "tools" {
        "tooling/Cargo.toml"
    } else {
        "rust/Cargo.toml"
    });
    if name == "focused" {
        cargo
            .args(["--lib", "--example", "runtime_smoke", "--", "--exact"])
            .args(required);
    } else {
        cargo.arg("--all-targets");
    }
    command(&mut cargo, &[], 600, false)
}

pub fn check(mode: &str, name: &str) -> Result<()> {
    ensure!(
        matches!(mode, "run" | "validate")
            && !name.is_empty()
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)),
        "Use run or validate and a fresh simple name"
    );
    let identity = preflight()?;
    let build = repo().join("build");
    if mode == "run" {
        fs::create_dir_all(&build)?;
    }
    ensure!(
        build.canonicalize()? == repo().canonicalize()?.join("build"),
        "Linked build directory"
    );
    let dir = build.join(name);
    if mode == "run" {
        fs::create_dir(&dir)?;
    }
    ensure!(
        dir.canonicalize()? == build.canonicalize()?.join(name),
        "Linked report directory"
    );
    let mut results = BTreeMap::new();
    for (job, required) in jobs()? {
        let path = dir.join(format!("{job}.log"));
        if mode == "run" {
            let output = run_job(job, &required).with_context(|| format!("Job {job} failed"))?;
            create(&path, &output, false)?;
        }
        let meta = path.symlink_metadata()?;
        ensure!(meta.is_file() && meta.len() <= MAX_LOG as u64, "Bad log");
        let raw = fs::read(path)?;
        let floor = match job {
            "all" => 100,
            "tools" => 14,
            "guidance" => 6,
            _ => required.len(),
        };
        if job == "guidance" {
            ensure!(
                raw.ends_with(b"Agent guidance metadata, index and relative links: pass\n"),
                "Guidance evidence missing"
            );
        }
        results.insert(
            job,
            inspect(&raw, &required, floor, job == "focused")
                .with_context(|| format!("Check {job} log"))?,
        );
    }
    ensure!(identity == preflight()?, "Checkout changed");
    let report = json_bytes(
        &json!({"schema":"native-regression-v1","identity":identity,"jobs":results,"launch_authorized":false,
        "runtime_evidence":null,"model_evidence":null,"semantic_correctness":null}),
    )?;
    let path = dir.join("report.json");
    if mode == "run" {
        create(&path, &report, false)?;
    }
    let meta = path.symlink_metadata()?;
    ensure!(
        meta.is_file() && meta.len() == report.len() as u64 && fs::read(path)? == report,
        "Report does not match this source, host and logs"
    );
    println!(
        "Verified local model-free controls for {}. No qualification or launch approval.",
        identity["source"]
    );
    Ok(())
}

#[test]
fn reject_incomplete_logs() {
    let log="running 1 test\ntest named ... ok\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n";
    let check = |s: &str| inspect(s.as_bytes(), &["named".to_owned()], 1, false);
    assert!(check(log).is_ok());
    for bad in [
        log.replace("named", "other"),
        log.replace("... ok", "... FAILED"),
        log.replace("running 1", "running 2"),
        log.replace("0 filtered", "1 filtered"),
        log.repeat(2),
        log.replace("test named ... ok\n", ""),
    ] {
        assert!(check(&bad).is_err());
    }
}

#[test]
fn mock_contract() -> Result<()> {
    let fixture = json!({"scope":"synthetic-v1","source":"d509cc202b163d0cee3ded35c600c08865c65733","platform":"windows-x64",
    "tinybuilder":hash(b"test app"),"runtime":"b12359","runtime_source":crate::runtime::UPSTREAM,"server":hash(b"test server"),
    "manifest":hash(b"test manifest"),"libraries":{"fixture.lib":hash(b"fixture.lib")},"publisher":"fixture","revision":"1".repeat(40),
    "quantization":"Q4_K_M","license":"Apache-2.0","license_reviewed":true,"model":hash(b"mock"),"bytes":4,"tokenizer":hash(b"mock tokenizer"),"template":hash(b"mock template")});
    assert_eq!(
        hash(&serde_json::to_vec(&fixture)?),
        "0fa765bf3452603250e13e59cfe6d64b473e6e42efaca2009f471bf33134690f"
    );
    let request = json!({"messages":[{"role":"user","content":"Reply with exactly OK."}],"model":"fixture-alias","stream":false,"max_tokens":16,"temperature":0.0,"seed":1});
    assert_eq!(
        hash(&serde_json::to_vec(&request)?),
        "c5cb4322f2cdc1c899f71b8c77c6e13fc3c2ed91e7c73c8540b325faba063395"
    );
    Ok(())
}
