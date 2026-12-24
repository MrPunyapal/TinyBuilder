//! One new compile-pinned campaign, one externally reserved cell per invocation.
use super::{admission, baseline, contract, digest, driver, identity, windows};
use anyhow::{ensure, Result};
use serde_json::{json, Value};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};
const SERVER: &str = "3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10";
const MODEL: &str = "29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104";
const MODEL_BYTES: u64 = 986048576;
const FLAG: &str = "--laravel-reference-factual-v1";
const ORDER: [usize; 8] = [0, 1, 3, 2, 4, 5, 7, 6];
fn hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f'))
}
fn binding<'a>(
    flag: &str,
    record: Option<&'a str>,
    source: Option<&'a str>,
    foreign: bool,
) -> Result<(&'a str, &'a str)> {
    let (Some(r), Some(s)) = (record, source) else {
        anyhow::bail!("unarmed")
    };
    ensure!(
        !foreign && flag == FLAG && hex(r, 64) && hex(s, 40),
        "binding"
    );
    Ok((r, s))
}
fn compiled(flag: &str) -> Result<(&'static str, &'static str)> {
    binding(
        flag,
        option_env!("TB_REFERENCE_FACTUAL_RECORD_SHA256"),
        option_env!("TB_REFERENCE_FACTUAL_SOURCE"),
        [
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
        .any(Option::is_some),
    )
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    source: String,
    root: PathBuf,
    connected_reference_factual_v1: bool,
    loader_verified: bool,
    advisories_reviewed: bool,
    license_reviewed: bool,
    private_copies_verified: bool,
    cells: [Value; 8],
}
fn cell(id: &str, index: usize, rows: &[super::preview::Row]) -> Result<Value> {
    let row = ORDER[index];
    let i = contract::prepare(row, &rows[row])?;
    Ok(
        json!({"id":id,"model":"1.5b","model_sha256":MODEL,"task":rows[row].task,"arm":rows[row].arm,"prompt_sha256":i.pins.rendered_sha256}),
    )
}
fn validate(
    bytes: &[u8],
    record: &str,
    source: &str,
    id: &str,
    rows: &[super::preview::Row],
) -> Result<(Record, usize)> {
    ensure!(
        bytes.len() <= 16384 && digest(std::str::from_utf8(bytes)?) == record,
        "record"
    );
    let r: Record = serde_json::from_value(contract::decode(bytes)?)?;
    ensure!(
        r.source == source
            && r.connected_reference_factual_v1
            && r.loader_verified
            && r.advisories_reviewed
            && r.license_reviewed
            && r.private_copies_verified,
        "attestation"
    );
    let mut ids = Vec::new();
    for (i, v) in r.cells.iter().enumerate() {
        let key = v["id"].as_str().unwrap_or("");
        ensure!(
            hex(key, 32)
                && key.starts_with("ca12")
                && !ids.contains(&key)
                && *v == cell(key, i, rows)?,
            "cell"
        );
        ids.push(key);
    }
    let index = ids
        .iter()
        .position(|s| *s == id)
        .ok_or_else(|| anyhow::anyhow!("id"))?;
    Ok((r, index))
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
fn create(path: &Path) -> Result<File> {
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
fn proof(id: &str, record: &str, driver: &str) -> String {
    format!("{id} {record} {driver}")
}
fn require_file(path: &Path, expected: &str) -> Result<File> {
    let mut f = lock(path, 512)?;
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    ensure!(s == expected, "sequence");
    Ok(f)
}
fn finalize(report: &Value) -> Result<&str> {
    ensure!(
        report["outcome"] == "complete"
            && report["accepted"] == true
            && report["joined"] == true
            && report["cleanup"]["closed"] == true
            && report["cleanup"]["remaining"] == 0
            && report["cleanup"]["listener_released"] == true,
        "halt"
    );
    let c = &report["completion"];
    let allowed = [
        "usage",
        "timings",
        "first_token_ms",
        "ready_ms",
        "request_ms",
        "request_bytes",
        "finish",
        "format_valid",
        "semantic_status",
        "complete_evidence",
        "grounded_success",
        "component_matches",
        "abstained",
    ];
    ensure!(
        c.as_object()
            .is_some_and(|m| m.keys().all(|k| allowed.contains(&k.as_str()))),
        "categorical fields"
    );
    let format = c["format_valid"]
        .as_bool()
        .ok_or_else(|| anyhow::anyhow!("format"))?;
    let evidence = c["complete_evidence"]
        .as_bool()
        .ok_or_else(|| anyhow::anyhow!("evidence"))?;
    let grounded = c["grounded_success"]
        .as_bool()
        .ok_or_else(|| anyhow::anyhow!("grounded"))?;
    let abstained = c["abstained"]
        .as_bool()
        .ok_or_else(|| anyhow::anyhow!("abstained"))?;
    let finish = c["finish"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("finish"))?;
    ensure!(matches!(finish, "stop" | "length"), "finish");
    let status = c["semantic_status"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("status"))?;
    match status {
        "correct" | "incorrect" => {
            let m = c["component_matches"]
                .as_array()
                .ok_or_else(|| anyhow::anyhow!("components"))?;
            ensure!(
                format
                    && finish == "stop"
                    && !abstained
                    && m.len() == 3
                    && m.iter().all(Value::is_boolean),
                "components"
            );
            let correct = m.iter().all(|x| x == true);
            ensure!(
                correct == (status == "correct") && grounded == (correct && evidence),
                "inconsistent grade"
            );
        }
        "appropriate_abstention" | "missed_abstention" => {
            ensure!(
                format
                    && finish == "stop"
                    && abstained
                    && !grounded
                    && c["component_matches"].is_null()
                    && evidence == (status == "missed_abstention"),
                "inconsistent abstention"
            );
        }
        "unassessable" => {
            ensure!(
                (!format || finish == "length")
                    && !abstained
                    && !grounded
                    && c["component_matches"].is_null(),
                "inconsistent unknown"
            );
        }
        _ => anyhow::bail!("status"),
    }
    Ok(status)
}
fn persist_result(
    root: &Path,
    id: &str,
    ticket: &str,
    metrics: File,
    mut report: Value,
) -> Result<()> {
    report["kind"] = json!("laravel-reference-factual-v1");
    report["attempt_id"] = json!(id);
    let result = finalize(&report).map(str::to_owned);
    report["review_eligible"] = json!(false);
    report["semantic_status"] = json!(result.as_deref().unwrap_or("not_assessed"));
    // Any failed final gate discards the entire completion, not just known text fields.
    if result.is_err() {
        report.as_object_mut().unwrap().remove("completion");
    }
    persist(metrics, &serde_json::to_vec(&report)?)?;
    result?;
    ensure!(
        !root.join(format!("{id}.private")).try_exists()?,
        "unexpected private output"
    );
    ensure!(
        !super::policy::CANCEL.load(std::sync::atomic::Ordering::SeqCst),
        "cancelled"
    );
    persist(create(&root.join(format!("{id}.done")))?, ticket.as_bytes())
}
pub fn run(args: &[String]) -> Result<()> {
    let [flag, path, driver_sha, id] = args else {
        anyhow::bail!("arguments")
    };
    let (record, source) = compiled(flag)?;
    ensure!(cfg!(target_arch = "x86_64") && hex(driver_sha, 64), "host");
    identity::check_elevation(identity::elevation())?;
    let driver_file = lock(&std::env::current_exe()?, 128 << 20)?;
    ensure!(identity::digest(&driver_file)? == *driver_sha, "driver");
    let mut manifest = lock(Path::new(path), 16384)?;
    let mut bytes = Vec::new();
    manifest.read_to_end(&mut bytes)?;
    let rows = baseline()?;
    let (r, index) = validate(&bytes, record, source, id, &rows)?;
    let root = &r.root;
    identity::plain(root)?;
    ensure!(
        Path::new(path) == root.join("record.json") && std::env::current_dir()? == *root,
        "root"
    );
    let row = ORDER[index];
    let mut locks = vec![driver_file, manifest];
    let ticket = proof(id, record, driver_sha);
    locks.push(require_file(&root.join(format!("{id}.reserved")), &ticket)?);
    let metrics = create(&root.join(format!("{id}.json")))?;
    let execute = || -> Result<Value> {
        for prior in &r.cells[..index] {
            let prev = prior["id"].as_str().unwrap();
            locks.push(require_file(
                &root.join(format!("{prev}.done")),
                &proof(prev, record, driver_sha),
            )?);
        }
        let input = contract::prepare(row, &rows[row])?;
        admission::loader(Path::new(
            &std::env::var_os("SystemRoot").ok_or_else(|| anyhow::anyhow!("root"))?,
        ))?;
        let runtime = root.join("runtime");
        identity::plain(&runtime)?;
        let exe = runtime.join("llama-server.exe");
        let entries = runtime.read_dir()?.collect::<std::io::Result<Vec<_>>>()?;
        ensure!(entries.len() == 1 && entries[0].path() == exe, "runtime");
        let model_path = root.join("models").join("1.5b.gguf");
        let server = lock(&exe, 11692544)?;
        let weights = lock(&model_path, MODEL_BYTES)?;
        ensure!(
            identity::digest(&server)? == SERVER && identity::digest(&weights)? == MODEL,
            "artifact"
        );
        locks.extend([server, weights]);
        let pins = identity::Pins {
            exe,
            model: model_path,
            build: contract::BUILD.into(),
            template: contract::TEMPLATE.into(),
            prompt: input.pins.rendered_sha256.clone(),
            tokens: input.pins.ids.clone(),
            record: record.into(),
            driver: driver_sha.clone(),
            _locks: locks,
        };
        contract::INPUT
            .set(input)
            .map_err(|_| anyhow::anyhow!("already selected"))?;
        windows::console()?;
        ensure!(windows::available_memory()? >= 6u64 << 30, "memory");
        let _marker = admission::claim(&pins.model, id, record, driver_sha)?;
        driver::run("approved", Some(&pins))
    };
    let report = execute()
        .unwrap_or_else(|_| json!({"accepted":false,"outcome":"admission_or_driver_failure"}));
    persist_result(root, id, &ticket, metrics, report)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_unarmed_and_foreign_modes_rejected() {
        assert!(compiled(FLAG).is_err());
        let r = "a".repeat(64);
        let s = "b".repeat(40);
        assert!(binding(FLAG, Some(&r), Some(&s), false).is_ok());
        assert!(binding(FLAG, Some(&r), Some(&s), true).is_err());
        assert!(binding("--laravel-pair-v1", Some(&r), Some(&s), false).is_err());
        assert!(binding(FLAG, None, Some(&s), false).is_err());
    }
    #[test]
    fn exact_new_cells_no_reuse() -> Result<()> {
        let rows = baseline()?;
        let source = "a".repeat(40);
        let ids = (0..8).map(|i| format!("ca12{i:028x}")).collect::<Vec<_>>();
        let cells = (0..8)
            .map(|i| cell(&ids[i], i, &rows))
            .collect::<Result<Vec<_>>>()?;
        let v = json!({"source":source,"root":"test-only","connected_reference_factual_v1":true,"loader_verified":true,"advisories_reviewed":true,"license_reviewed":true,"private_copies_verified":true,"cells":cells});
        let check = |v: &Value, id: &str| {
            let text = v.to_string();
            validate(text.as_bytes(), &digest(&text), &source, id, &rows).map(|(_, i)| i)
        };
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(check(&v, id)?, i);
        }
        assert!(check(&v, "ca11b921bc6315fa48f63c86ed390599").is_err());
        let mut bad = v.clone();
        bad["cells"].as_array_mut().unwrap().swap(0, 1);
        assert!(check(&bad, &ids[0]).is_err());
        let mut bad = v.clone();
        bad["cells"][1]["id"] = json!(ids[0]);
        assert!(check(&bad, &ids[0]).is_err());
        let mut bad = v.clone();
        bad["cells"][0]["model_sha256"] = json!("other");
        assert!(check(&bad, &ids[0]).is_err());
        Ok(())
    }
    #[test]
    fn unknown_completed_without_raw_output_and_failed_gate_stops() -> Result<()> {
        let good = json!({"outcome":"complete","accepted":true,"joined":true,"cleanup":{"closed":true,"remaining":0,"listener_released":true},
            "completion":{"format_valid":false,"complete_evidence":true,"grounded_success":false,"semantic_status":"unassessable","finish":"stop","component_matches":null,"abstained":false}});
        let d = tempfile::tempdir()?;
        let root = d.path();
        let ticket = proof("t", "r", "d");
        persist_result(
            root,
            "t",
            &ticket,
            create(&root.join("t.json"))?,
            good.clone(),
        )?;
        drop(require_file(&root.join("t.done"), &ticket)?);
        assert!(!root.join("t.private").exists());
        assert!(create(&root.join("t.json")).is_err());
        for (field, val) in [
            ("/accepted", json!(false)),
            ("/cleanup/remaining", json!(1)),
            ("/joined", json!(false)),
            ("/completion/semantic_status", json!("bad")),
        ] {
            let d = tempfile::tempdir()?;
            let mut bad = good.clone();
            *bad.pointer_mut(field).unwrap() = val;
            assert!(persist_result(
                d.path(),
                "t",
                &ticket,
                create(&d.path().join("t.json"))?,
                bad
            )
            .is_err());
            assert!(!d.path().join("t.done").exists());
        }
        Ok(())
    }
}
