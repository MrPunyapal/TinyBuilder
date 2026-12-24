//! Existing Windows profile only, no runtime discovery/download or app execution.
use crate::{admission, contract, driver, identity, policy, windows};
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::{fs::File, path::Path, sync::atomic::Ordering};
const SERVER: &str = "3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10";
const MODEL: &str = "29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104";
const MODEL_BYTES: u64 = 986048576;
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
        "single-link file required"
    );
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
/// Standard Laravel timestamp, UTC. A collision is still checked during review.
pub fn utc_migration_timestamp() -> String {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemTime(t: *mut SystemTime);
    }
    let mut t = SystemTime::default();
    unsafe { GetSystemTime(&mut t) };
    format!(
        "{:04}_{:02}_{:02}_{:02}{:02}{:02}",
        t.year, t.month, t.day, t.hour, t.minute, t.second
    )
}

/// Exactly one local request, no model discovery, no fallback and no edits.
pub fn run(
    prompt: &str,
    migration: &str,
    runtime: &Path,
    model: &Path,
    consent: bool,
) -> Result<Value> {
    ensure!(consent,"Use --confirm-local to explicitly permit the pinned local CPU runtime. It is not an OS sandbox.");
    ensure!(
        cfg!(target_arch = "x86_64"),
        "Windows x86-64 local profile required"
    );
    let input = contract::prepare(prompt, migration)?;
    identity::check_elevation(identity::elevation())?;
    admission::loader(Path::new(
        &std::env::var_os("SystemRoot").context("system root")?,
    ))?;
    identity::plain(runtime)?;
    let exe = runtime.join("llama-server.exe");
    let entries = runtime.read_dir()?.collect::<std::io::Result<Vec<_>>>()?;
    ensure!(
        entries.len() == 1 && entries[0].path() == exe,
        "Select a trusted runtime directory containing only the pinned CPU llama-server.exe"
    );
    ensure!(
        model
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gguf")),
        "Expected a local GGUF path"
    );
    let server = lock(&exe, 11692544)?;
    let weights = lock(model, MODEL_BYTES)?;
    ensure!(
        identity::digest(&server)? == SERVER && identity::digest(&weights)? == MODEL,
        "Runtime or model SHA-256 does not match the supported profile"
    );
    let this = lock(&std::env::current_exe()?, 128 << 20)?;
    let binary_hash = identity::digest(&this)?;
    let hash = input.prompt_hash();
    let pins = identity::Pins {
        exe,
        model: model.to_owned(),
        build: contract::BUILD.to_owned(),
        template: contract::TEMPLATE.to_owned(),
        prompt: hash.clone(),
        tokens: Vec::new(),
        record: hash,
        driver: binary_hash,
        _locks: vec![server, weights, this],
    };
    windows::console()?;
    ensure!(
        windows::available_memory()? >= 6u64 << 30,
        "At least 6 GiB available RAM required before starting the local runtime"
    );
    contract::INPUT
        .set(input)
        .map_err(|_| anyhow::anyhow!("only one local request per process"))?;
    let report = driver::run("approved", Some(&pins))?;
    // Structured summary on stderr; stdout remains the canonical reviewed spec.
    eprintln!(
        "Local inference metrics: {}",
        serde_json::json!({
            "outcome":report["outcome"],"accepted":report["accepted"],
            "elapsed_ms":report["elapsed_ms"],"peak_tree_ws_bytes":report["monitor"]["peak_tree_ws"],
            "min_available_bytes":report["monitor"]["min_available"],
            "usage":report["completion"]["usage"],"finish":report["completion"]["finish"],
            "proposal_status":report["completion"]["proposal_status"],
            "cleanup_verified":clean(&report)
        })
    );
    ensure!(
        clean(&report) && !policy::CANCEL.load(Ordering::SeqCst),
        "Local runtime failed or cleanup was not verified ({})",
        report["outcome"].as_str().unwrap_or("unknown")
    );
    match report["completion"]["proposal_status"].as_str(){
   Some("admitted_inert")=>Ok(contract::SPEC.get().context("validated proposal missing")?.clone()),
   Some("unsupported")=>anyhow::bail!("The local model reported an unsupported feature. Use a single owner-scoped Laravel CRUD resource with supported field types."),
   Some("truncated")=>anyhow::bail!("The model response was incomplete; no bundle exported."),
   _=>anyhow::bail!("The model proposal did not pass validation; no bundle exported."),
 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_consent_never_checks_runtime() {
        assert!(run(
            "notes",
            "2026_12_23_193000",
            Path::new("missing"),
            Path::new("missing"),
            false
        )
        .unwrap_err()
        .to_string()
        .contains("--confirm-local"));
    }
    #[test]
    fn cleanup_gate() {
        let v = serde_json::json!({"outcome":"complete","accepted":true,"joined":true,"cleanup":{"closed":true,"remaining":0,"listener_released":true,"exited":true,"deadline_exceeded":false}});
        assert!(clean(&v));
        let mut bad = v;
        bad["cleanup"]["remaining"] = serde_json::json!(1);
        assert!(!clean(&bad));
    }
}
