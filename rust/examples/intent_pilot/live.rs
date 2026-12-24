//! One compile-pinned Windows attempt; artifacts are locked through cleanup.
use super::{admission, contract, driver, identity, windows};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::atomic::Ordering,
};
const FLAG: &str = "--laravel-intent-pilot-v1";
const SERVER: &str = "3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10";
const MODEL: &str = "29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104";
const MODEL_BYTES: u64 = 986048576;
fn digest(s: &[u8]) -> String {
    format!("{:x}", Sha256::digest(s))
}
fn hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'))
}
fn binding(flag: &str, r: Option<&str>, s: Option<&str>, foreign: bool) -> Result<()> {
    ensure!(
        !foreign && flag == FLAG && r.is_some_and(|r| hex(r, 64)) && s.is_some_and(|s| hex(s, 40)),
        "unarmed or foreign"
    );
    Ok(())
}
fn compiled(flag: &str) -> Result<(&'static str, &'static str)> {
    let r = option_env!("TB_INTENT_PILOT_RECORD_SHA256");
    let s = option_env!("TB_INTENT_PILOT_SOURCE");
    let foreign = [
        option_env!("TB_ANCHORED_PROPOSAL_RECORD_SHA256"),
        option_env!("TB_ANCHORED_PROPOSAL_SOURCE"),
        option_env!("TB_REFERENCE_FACTUAL_RECORD_SHA256"),
        option_env!("TB_REFERENCE_FACTUAL_SOURCE"),
        option_env!("TB_LARAVEL_PAIR_RECORD_SHA256"),
        option_env!("TB_LARAVEL_PAIR_SOURCE"),
        option_env!("TB_LARAVEL_RECORD_SHA256"),
        option_env!("TB_LARAVEL_SOURCE"),
        option_env!("TB_LARAVEL_LABEL_RECORD_SHA256"),
        option_env!("TB_LARAVEL_LABEL_SOURCE"),
        option_env!("TINYBUILDER_DEV_V1_RECORD_SHA256"),
        option_env!("TINYBUILDER_DEV_V1_MANIFEST_SHA256"),
        option_env!("TINYBUILDER_DEV_V1_SOURCE"),
        option_env!("TINYBUILDER_SMOKE_RECORD_SHA256"),
        option_env!("TINYBUILDER_RUNTIME_MANIFEST_SHA256"),
        option_env!("TINYBUILDER_SMOKE_SOURCE"),
    ]
    .iter()
    .any(Option::is_some);
    binding(flag, r, s, foreign)?;
    Ok((r.unwrap(), s.unwrap()))
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    source: String,
    root: PathBuf,
    id: String,
    connected_single_intent: bool,
    loader_verified: bool,
    advisories_reviewed: bool,
    license_reviewed: bool,
    private_copies_verified: bool,
    prompt_sha256: String,
}
fn validate(bytes: &[u8], record: &str, source: &str, id: &str) -> Result<Record> {
    ensure!(
        bytes.len() <= 16384 && digest(bytes) == record,
        "record hash"
    );
    let r: Record = serde_json::from_value(contract::decode(bytes)?)?;
    ensure!(
        r.source == source
            && r.id == id
            && hex(id, 32)
            && id.starts_with("ca14")
            && r.prompt_sha256 == contract::PROMPT
            && r.connected_single_intent
            && r.loader_verified
            && r.advisories_reviewed
            && r.license_reviewed
            && r.private_copies_verified,
        "record scope"
    );
    Ok(r)
}
fn lock(path: &Path, limit: u64) -> Result<File> {
    use std::{ffi::c_void, os::windows::io::AsRawHandle};
    #[link(name = "kernel32")]
    extern "system" {
        fn GetFileInformationByHandle(handle: *mut c_void, info: *mut u32) -> i32;
    }
    let f = identity::lock(path, limit)?;
    let mut info = [0u32; 13];
    ensure!(
        unsafe { GetFileInformationByHandle(f.as_raw_handle(), info.as_mut_ptr()) } != 0
            && info[10] == 1,
        "single link"
    );
    Ok(f)
}
fn exclusive(path: &Path) -> Result<File> {
    Ok(OpenOptions::new()
        .write(true)
        .create_new(true)
        .share_mode(0)
        .open(path)?)
}
fn persist(mut f: File, bytes: &[u8]) -> Result<()> {
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}
fn require_file(path: &Path, expected: &str) -> Result<File> {
    let mut f = lock(path, 512)?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    ensure!(s == expected, "reservation");
    Ok(f)
}
fn clean(v: &Value) -> bool {
    v["outcome"] == "complete"
        && v["accepted"] == true
        && v["joined"] == true
        && v["cleanup"]["closed"] == true
        && v["cleanup"]["remaining"] == 0
        && v["cleanup"]["listener_released"] == true
        && v["cleanup"]["exited"] == true
        && v["cleanup"]["deadline_exceeded"] == false
}
pub fn run(args: &[String]) -> Result<()> {
    let [flag, path, driver_sha, id] = args else {
        anyhow::bail!("arguments")
    };
    let (record, source) = compiled(flag)?;
    ensure!(cfg!(target_arch = "x86_64") && hex(driver_sha, 64), "host");
    identity::check_elevation(identity::elevation())?;
    let driver_file = lock(&std::env::current_exe()?, 128 << 20)?;
    ensure!(
        identity::digest(&driver_file)? == *driver_sha,
        "driver hash"
    );
    let mut manifest = lock(Path::new(path), 16384)?;
    let mut bytes = Vec::new();
    manifest.read_to_end(&mut bytes)?;
    let r = validate(&bytes, record, source, id)?;
    let root = &r.root;
    identity::plain(root)?;
    ensure!(
        Path::new(path) == root.join("record.json") && std::env::current_dir()? == *root,
        "root"
    );
    let ticket = format!("{id} {record} {driver_sha}");
    let reservation = require_file(&root.join(format!("{id}.reserved")), &ticket)?;
    let metrics = exclusive(&root.join(format!("{id}.json")))?;
    let execute = || -> Result<Value> {
        let input = contract::prepare()?;
        admission::loader(Path::new(
            &std::env::var_os("SystemRoot").context("system root")?,
        ))?;
        let runtime = root.join("runtime");
        identity::plain(&runtime)?;
        let exe = runtime.join("llama-server.exe");
        let entries = runtime.read_dir()?.collect::<std::io::Result<Vec<_>>>()?;
        ensure!(
            entries.len() == 1 && entries[0].path() == exe,
            "runtime inventory"
        );
        let model_path = root.join("models").join("1.5b.gguf");
        let server = lock(&exe, 11692544)?;
        let weights = lock(&model_path, MODEL_BYTES)?;
        ensure!(
            identity::digest(&server)? == SERVER && identity::digest(&weights)? == MODEL,
            "artifact"
        );
        let pins = identity::Pins {
            exe,
            model: model_path,
            build: contract::BUILD.into(),
            template: contract::TEMPLATE.into(),
            prompt: contract::PROMPT.into(),
            tokens: input.ids.clone(),
            record: record.into(),
            driver: driver_sha.clone(),
            _locks: vec![driver_file, manifest, reservation, server, weights],
        };
        contract::INPUT
            .set(input)
            .map_err(|_| anyhow::anyhow!("already prepared"))?;
        windows::console()?;
        ensure!(windows::available_memory()? >= 6u64 << 30, "memory gate");
        let _marker = admission::claim(&pins.model, id, record, driver_sha)?;
        driver::run("approved", Some(&pins))
    };
    let mut report = execute()
        .unwrap_or_else(|_| json!({"accepted":false,"outcome":"admission_or_driver_failure"}));
    report["kind"] = json!("laravel-intent-pilot-v1");
    report["attempt_id"] = json!(id);
    report["semantic_status"] = json!("not_assessed");
    let accepted = clean(&report) && !super::policy::CANCEL.load(Ordering::SeqCst);
    if accepted {
        let status = report["completion"]["proposal_status"]
            .as_str()
            .unwrap_or("")
            .to_owned();
        if status == "admitted_inert" {
            let Some(p) = contract::PROPOSAL.get() else {
                persist(metrics, &serde_json::to_vec(&report)?)?;
                anyhow::bail!("missing proposal")
            };
            ensure!(
                report["completion"]["proposal_sha256"] == digest(p.as_bytes())
                    && report["completion"]["proposal_bytes"] == p.len(),
                "proposal integrity"
            );
            let grade = contract::grade(p)?;
            report["semantic_status"] = json!(if grade["exact"] == true {
                "exact"
            } else {
                "mismatch"
            });
            report["grade"] = grade;
            persist(
                exclusive(&root.join(format!("{id}.private.json")))?,
                p.as_bytes(),
            )?;
        } else {
            ensure!(
                matches!(status.as_str(), "truncated" | "rejected" | "abstained")
                    && contract::PROPOSAL.get().is_none(),
                "status"
            );
            report["semantic_status"] = json!("not_solved");
        }
    }
    persist(metrics, &serde_json::to_vec(&report)?)?;
    ensure!(
        accepted && !super::policy::CANCEL.load(Ordering::SeqCst),
        "cleanup or admission failed"
    );
    persist(
        exclusive(&root.join(format!("{id}.done")))?,
        ticket.as_bytes(),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_unarmed() {
        assert!(compiled(FLAG).is_err());
        assert!(binding(FLAG, Some(&"a".repeat(64)), Some(&"b".repeat(40)), false).is_ok());
        assert!(binding(FLAG, Some(&"a".repeat(64)), Some(&"b".repeat(40)), true).is_err());
    }
}
