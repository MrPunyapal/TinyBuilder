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
const FLAG: &str = "--laravel-anchored-proposal-v1";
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
        option_env!("TB_ANCHORED_PROPOSAL_RECORD_SHA256"),
        option_env!("TB_ANCHORED_PROPOSAL_SOURCE"),
        [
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
        .any(Option::is_some),
    )
}
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    source: String,
    root: PathBuf,
    connected_anchored_proposal_v1: bool,
    loader_verified: bool,
    advisories_reviewed: bool,
    license_reviewed: bool,
    private_copies_verified: bool,
    cells: [Value; 8],
}
fn cell(id: &str, index: usize, rows: &[contract::Pin]) -> Result<Value> {
    let row = ORDER[index];
    let i = contract::prepare(row, rows)?;
    Ok(
        json!({"id":id,"model":"1.5b","model_sha256":MODEL,"task":rows[row].task,"arm":rows[row].arm,"prompt_sha256":i.pins.rendered_sha256}),
    )
}
fn validate(
    bytes: &[u8],
    record: &str,
    source: &str,
    id: &str,
    rows: &[contract::Pin],
) -> Result<(Record, usize)> {
    ensure!(
        bytes.len() <= 16384 && digest(std::str::from_utf8(bytes)?) == record,
        "record"
    );
    let r: Record = serde_json::from_value(contract::decode(bytes)?)?;
    ensure!(
        r.source == source
            && r.connected_anchored_proposal_v1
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
                && key.starts_with("ca13")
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
fn finalize<'a>(
    report: &Value,
    proposal: Option<&'a str>,
) -> Result<(&'static str, Option<&'a str>)> {
    ensure!(
        report["outcome"] == "complete"
            && report["accepted"] == true
            && report["joined"] == true
            && report["cleanup"]["closed"] == true
            && report["cleanup"]["remaining"] == 0
            && report["cleanup"]["listener_released"] == true
            && report["cleanup"]["exited"] == true
            && report["cleanup"]["deadline_exceeded"] == false,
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
        "proposal_status",
        "proposal_sha256",
        "proposal_bytes",
        "semantic_status",
    ];
    ensure!(
        c.as_object().is_some_and(
            |m| m.len() == allowed.len() && m.keys().all(|k| allowed.contains(&k.as_str()))
        ) && c["semantic_status"] == "not_assessed",
        "categorical fields"
    );
    let finish = c["finish"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("finish"))?;
    let status = c["proposal_status"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("status"))?;
    match status {
        "admitted_inert" => {
            let p = proposal.ok_or_else(|| anyhow::anyhow!("proposal missing"))?;
            ensure!(
                finish == "stop"
                    && !p.is_empty()
                    && p.len() <= 4096
                    && c["proposal_sha256"] == digest(p)
                    && c["proposal_bytes"] == p.len(),
                "proposal integrity"
            );
            Ok(("admitted_inert", Some(p)))
        }
        "abstained" | "rejected" | "truncated" => {
            ensure!(
                proposal.is_none()
                    && c["proposal_sha256"].is_null()
                    && c["proposal_bytes"].is_null()
                    && ((status == "truncated" && finish == "length")
                        || (status != "truncated" && finish == "stop")),
                "inconsistent result"
            );
            Ok((
                match status {
                    "abstained" => "abstained",
                    "rejected" => "rejected",
                    _ => "truncated",
                },
                None,
            ))
        }
        _ => anyhow::bail!("status"),
    }
}
fn persist_result(
    root: &Path,
    id: &str,
    ticket: &str,
    metrics: File,
    mut report: Value,
    proposal: Option<&str>,
) -> Result<()> {
    report["kind"] = json!("laravel-anchored-proposal-v1");
    report["attempt_id"] = json!(id);
    report["semantic_status"] = json!("not_assessed");
    let private = root.join(format!("{id}.private"));
    ensure!(!private.try_exists()?, "unexpected private output");
    let result = finalize(&report, proposal);
    report["review_eligible"] = json!(false);
    report["proposal_status"] = json!("not_assessed");
    let (status, inert) = match result {
        Ok(v) => v,
        Err(err) => {
            report["accepted"] = json!(false);
            report["outcome"] = json!("proposal_final_gate");
            report.as_object_mut().unwrap().remove("completion");
            persist(metrics, &serde_json::to_vec(&report)?)?;
            return Err(err);
        }
    };
    ensure!(
        !super::policy::CANCEL.load(std::sync::atomic::Ordering::SeqCst),
        "cancelled"
    );
    // JSON only, no execution or application to any source. A failed write
    // or cancelled final gate leaves the attempt consumed and no done receipt.
    if let Some(p) = inert {
        persist(create(&private)?, p.as_bytes())?;
        report["review_eligible"] = json!(true);
    }
    report["proposal_status"] = json!(status);
    persist(metrics, &serde_json::to_vec(&report)?)?;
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
        let input = contract::prepare(row, &rows)?;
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
    persist_result(
        root,
        id,
        &ticket,
        metrics,
        report,
        contract::PROPOSAL.get().map(String::as_str),
    )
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
        let ids = (0..8).map(|i| format!("ca13{i:028x}")).collect::<Vec<_>>();
        let cells = (0..8)
            .map(|i| cell(&ids[i], i, &rows))
            .collect::<Result<Vec<_>>>()?;
        let v = json!({"source":source,"root":"test-only","connected_anchored_proposal_v1":true,"loader_verified":true,"advisories_reviewed":true,"license_reviewed":true,"private_copies_verified":true,"cells":cells});
        let check = |v: &Value, id: &str| {
            let text = v.to_string();
            validate(text.as_bytes(), &digest(&text), &source, id, &rows).map(|(_, i)| i)
        };
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(check(&v, id)?, i);
        }
        assert!(check(&v, "ca11b921bc6315fa48f63c86ed390599").is_err());
        assert!(check(&v, "ca12b921bc6315fa48f63c86ed390599").is_err());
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
    fn completion_report(status: &str, proposal: Option<&str>) -> Value {
        json!({"outcome":"complete","accepted":true,"joined":true,"cleanup":{"closed":true,"remaining":0,"listener_released":true,"exited":true,"deadline_exceeded":false},
            "completion":{"usage":{},"timings":{},"first_token_ms":null,"ready_ms":1,"request_ms":1,"request_bytes":1,"finish":"stop","proposal_status":status,
            "proposal_sha256":proposal.map(digest),"proposal_bytes":proposal.map(str::len),"semantic_status":"not_assessed"}})
    }
    #[test]
    fn inert_private_output_only_after_confirmed_clean_finish() -> Result<()> {
        let p = r#"{"path":"public.php","old":"old","new":"INERT_TEST_MARKER"}"#;
        let d = tempfile::tempdir()?;
        let root = d.path();
        let ticket = proof("t", "r", "d");
        persist_result(
            root,
            "t",
            &ticket,
            create(&root.join("t.json"))?,
            completion_report("admitted_inert", Some(p)),
            Some(p),
        )?;
        assert_eq!(std::fs::read_to_string(root.join("t.private"))?, p);
        let report = std::fs::read_to_string(root.join("t.json"))?;
        assert!(!report.contains("INERT_TEST_MARKER"));
        assert_eq!(
            contract::decode(report.as_bytes())?["review_eligible"],
            true
        );
        drop(require_file(&root.join("t.done"), &ticket)?);
        assert!(create(&root.join("t.json")).is_err());
        for (field, val) in [
            ("/accepted", json!(false)),
            ("/cleanup/remaining", json!(1)),
            ("/joined", json!(false)),
            ("/completion/proposal_sha256", json!("bad")),
            ("/cleanup/deadline_exceeded", json!(true)),
        ] {
            let d = tempfile::tempdir()?;
            let mut bad = completion_report("admitted_inert", Some(p));
            *bad.pointer_mut(field).unwrap() = val;
            assert!(persist_result(
                d.path(),
                "t",
                &ticket,
                create(&d.path().join("t.json"))?,
                bad,
                Some(p)
            )
            .is_err());
            assert!(!d.path().join("t.private").exists());
            assert!(!d.path().join("t.done").exists());
            assert!(
                !std::fs::read_to_string(d.path().join("t.json"))?.contains("INERT_TEST_MARKER")
            );
        }
        let d = tempfile::tempdir()?;
        persist_result(
            d.path(),
            "t",
            &ticket,
            create(&d.path().join("t.json"))?,
            completion_report("rejected", None),
            None,
        )?;
        assert!(!d.path().join("t.private").exists());
        assert!(d.path().join("t.done").exists());
        Ok(())
    }
}
