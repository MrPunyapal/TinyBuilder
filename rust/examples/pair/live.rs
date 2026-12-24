//! Windows only. One compile-pinned campaign, one externally reserved cell per process.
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
const MODELS: [(&str, u64, &str); 2] = [
    (
        "1.5b",
        986048576,
        "29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104",
    ),
    (
        "3b",
        1929903072,
        "4a188102020e9c9530b687fd6400f775c45e90a0d7baafe65bd0a36963fbb7ba",
    ),
];
// (prompt row, model). Never derive order from a directory or CLI model name.
const ORDER: [(usize, usize); 8] = [
    (0, 0),
    (1, 0),
    (3, 0),
    (2, 0),
    (2, 1),
    (3, 1),
    (1, 1),
    (0, 1),
];
const FLAG: &str = "--laravel-pair-v1";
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
        option_env!("TB_LARAVEL_PAIR_RECORD_SHA256"),
        option_env!("TB_LARAVEL_PAIR_SOURCE"),
        [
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
    connected_laravel_pair_v1: bool,
    loader_verified: bool,
    advisories_reviewed: bool,
    license_reviewed: bool,
    private_copies_verified: bool,
    cells: [Value; 8],
}
fn cell(id: &str, index: usize) -> Value {
    let (row, model) = ORDER[index];
    json!({"id":id,"model":MODELS[model].0,"model_sha256":MODELS[model].2,"task":if row<2{"A"}else{"B"},"arm":if row%2==0{"lexical"}else{"tinybuilder"},"prompt_sha256":super::reference::ROWS[row].prompt})
}
fn validate(bytes: &[u8], record: &str, source: &str, id: &str) -> Result<(Record, usize)> {
    ensure!(
        bytes.len() <= 16384 && digest(std::str::from_utf8(bytes)?) == record,
        "record"
    );
    let r: Record = serde_json::from_value(contract::decode(bytes)?)?;
    ensure!(
        r.source == source
            && r.connected_laravel_pair_v1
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
            hex(key, 32) && key.starts_with("ca11") && !ids.contains(&key) && *v == cell(key, i),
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
// As in project::ensure_single_link, check the same handle held through cleanup.
fn lock(path: &Path, limit: u64) -> Result<File> {
    use std::{ffi::c_void, os::windows::io::AsRawHandle};
    #[link(name = "kernel32")]
    extern "system" {
        fn GetFileInformationByHandle(handle: *mut c_void, info: *mut u32) -> i32;
    }
    let file = identity::lock(path, limit)?;
    let mut info = [0u32; 13]; // BY_HANDLE_FILE_INFORMATION, DWORD 10 is nNumberOfLinks.
    let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) };
    ensure!(ok != 0 && info[10] == 1, "single link");
    Ok(file)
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
    check_receipt(&mut f, expected)?;
    Ok(f)
}
fn check_receipt(mut reader: impl Read, expected: &str) -> Result<()> {
    let mut value = String::new();
    reader.read_to_string(&mut value)?;
    ensure!(value == expected, "sequence");
    Ok(())
}
fn artifact(model: usize, server: &str, sha: &str) -> Result<()> {
    ensure!(server == SERVER && sha == MODELS[model].2, "artifact");
    Ok(())
}
fn finalize(report: &mut Value) -> Result<Option<String>> {
    // Never serialize grading text into metrics, even on a failed gate.
    let review = report
        .get_mut("completion")
        .and_then(Value::as_object_mut)
        .and_then(|m| m.remove("review"));
    ensure!(
        report["outcome"] == "complete"
            && report["accepted"] == true
            && report["joined"] == true
            && report["cleanup"]["closed"] == true
            && report["cleanup"]["remaining"] == 0
            && report["cleanup"]["listener_released"] == true,
        "halt"
    );
    match (report["completion"]["screened"].as_bool(), review) {
        (Some(true), Some(Value::String(text))) => Ok(Some(text)),
        (Some(false), None) => Ok(None),
        _ => anyhow::bail!("inconsistent screening"),
    }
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
    let (r, index) = validate(&bytes, record, source, id)?;
    let root = &r.root;
    identity::plain(root)?;
    ensure!(
        Path::new(path) == root.join("record.json") && std::env::current_dir()? == *root,
        "root"
    );
    let (row, model) = ORDER[index];
    let mut locks = vec![driver_file, manifest];
    let ticket = proof(id, record, driver_sha);
    locks.push(require_file(&root.join(format!("{id}.reserved")), &ticket)?);
    // Exclusive before preflight. Even a crash leaves this cell spent.
    let metrics = create(&root.join(format!("{id}.json")))?;
    let execute = || -> Result<Value> {
        for prior in &r.cells[..index] {
            let prev = prior["id"].as_str().unwrap();
            locks.push(require_file(
                &root.join(format!("{prev}.done")),
                &proof(prev, record, driver_sha),
            )?);
        }
        let input = contract::prepare(row, &baseline()?[row])?;
        admission::loader(Path::new(
            &std::env::var_os("SystemRoot").ok_or_else(|| anyhow::anyhow!("root"))?,
        ))?;
        let runtime = root.join("runtime");
        identity::plain(&runtime)?;
        let exe = runtime.join("llama-server.exe");
        let entries = runtime.read_dir()?.collect::<std::io::Result<Vec<_>>>()?;
        ensure!(entries.len() == 1 && entries[0].path() == exe, "runtime");
        let (name, size, _) = MODELS[model];
        let model_path = root.join("models").join(format!("{name}.gguf"));
        let server = lock(&exe, 11692544)?;
        let weights = lock(&model_path, size)?;
        artifact(
            model,
            &identity::digest(&server)?,
            &identity::digest(&weights)?,
        )?;
        locks.extend([server, weights]);
        let pins = identity::Pins {
            exe,
            model: model_path,
            build: contract::BUILD.into(),
            template: contract::TEMPLATE.into(),
            prompt: input.pins.prompt.into(),
            tokens: input.pins.ids.to_vec(),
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

fn persist_result(
    root: &Path,
    id: &str,
    ticket: &str,
    metrics: File,
    mut report: Value,
) -> Result<()> {
    report["kind"] = json!("laravel-pair-v1");
    report["attempt_id"] = json!(id);
    let result = finalize(&mut report);
    report["review_eligible"] = json!(matches!(&result, Ok(Some(_))));
    report["semantic_status"] = json!(match &result {
        Ok(Some(_)) => "pending_review",
        Ok(None) => "withheld_unknown",
        Err(_) => "not_assessed",
    });
    persist(metrics, &serde_json::to_vec(&report)?)?;
    let private = root.join(format!("{id}.private"));
    if let Some(review) = result? {
        persist(create(&private)?, review.as_bytes())?;
    } else {
        ensure!(!private.try_exists()?, "unexpected private output");
    }
    ensure!(
        !super::policy::CANCEL.load(std::sync::atomic::Ordering::SeqCst),
        "cancelled"
    );
    persist(create(&root.join(format!("{id}.done")))?, ticket.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipts_are_exact_and_single_linked() -> Result<()> {
        let p = proof("prior", "record", "driver");
        check_receipt(p.as_bytes(), &p)?;
        for s in [
            "",
            "next record driver",
            "prior other driver",
            "prior record different",
            "prior record driver\n",
        ] {
            assert!(check_receipt(s.as_bytes(), &p).is_err());
        }
        let tmp = tempfile::tempdir()?;
        let path = tmp.path().join("synthetic.txt");
        assert!(require_file(&path, &p).is_err());
        std::fs::write(&path, &p)?;
        drop(require_file(&path, &p)?);
        std::fs::hard_link(&path, tmp.path().join("other.txt"))?;
        assert!(require_file(&path, &p).is_err());
        Ok(())
    }
    #[test]
    fn only_pair_pins() {
        let r = "a".repeat(64);
        let s = "b".repeat(40);
        assert!(compiled(FLAG).is_err());
        assert!(run(&[FLAG.into(), "absent".into(), r.clone(), "invalid".into()]).is_err());
        assert!(binding(FLAG, Some(&r), Some(&s), false).is_ok());
        for flag in [
            "--laravel-labels-v1",
            "--laravel-v1",
            "--development-v1",
            "--approved",
        ] {
            assert!(binding(flag, Some(&r), Some(&s), false).is_err());
        }
        assert!(binding(FLAG, Some(&r), Some(&s), true).is_err());
        assert!(binding(FLAG, None, Some(&s), false).is_err());
        assert!(binding(FLAG, Some(&r), None, false).is_err());
        assert!(binding(FLAG, Some("old"), Some(&s), false).is_err());
    }
    #[test]
    fn frozen_cells_in_memory() -> Result<()> {
        let src = "a".repeat(40);
        let ids: Vec<_> = (0..8).map(|i| format!("ca11{i:028x}")).collect();
        let rows = baseline()?;
        let mut cells = Vec::new();
        for (i, (row, model)) in [
            (0, 0),
            (1, 0),
            (3, 0),
            (2, 0),
            (2, 1),
            (3, 1),
            (1, 1),
            (0, 1),
        ]
        .into_iter()
        .enumerate()
        {
            let input = contract::prepare(row, &rows[row])?;
            let (name, _, sha) = MODELS[model];
            cells.push(json!({"task":rows[row].task,"arm":rows[row].arm,"id":ids[i],"model":name,"model_sha256":sha,"prompt_sha256":input.pins.prompt}));
            artifact(model, SERVER, sha)?;
            assert!(artifact(model, SERVER, MODELS[1 - model].2).is_err());
            assert!(artifact(model, "old", sha).is_err());
        }
        let v = json!({"source":src,"root":"test-only","connected_laravel_pair_v1":true,"loader_verified":true,"license_reviewed":true,"advisories_reviewed":true,"private_copies_verified":true,"cells":cells});
        let check = |v: &Value, id: &str| {
            let text = v.to_string();
            validate(text.as_bytes(), &digest(&text), &src, id).map(|(_, i)| i)
        };
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(check(&v, id)?, i);
        }
        assert!(check(&v, "7b546960c2a0452280f267467bab0039").is_err());
        assert!(validate(v.to_string().as_bytes(), &"b".repeat(64), &src, &ids[0]).is_err());
        for k in [
            "source",
            "connected_laravel_pair_v1",
            "loader_verified",
            "license_reviewed",
            "private_copies_verified",
            "advisories_reviewed",
        ] {
            let mut bad = v.clone();
            bad[k] = json!(false);
            assert!(check(&bad, &ids[0]).is_err());
        }
        let mut bad = v.clone();
        bad["connected_laravel_v1"] = json!(true);
        assert!(check(&bad, &ids[0]).is_err());
        for k in [
            "arm",
            "task",
            "model",
            "model_sha256",
            "prompt_sha256",
            "id",
        ] {
            let mut bad = v.clone();
            bad["cells"][7][k] = json!("old");
            assert!(check(&bad, &ids[0]).is_err());
        }
        let mut bad = v.clone();
        bad["cells"][7]["id"] = json!(ids[0]);
        assert!(check(&bad, &ids[0]).is_err());
        let mut bad = v.clone();
        bad["cells"].as_array_mut().unwrap().swap(0, 1);
        assert!(check(&bad, &ids[0]).is_err());
        let mut bad = v.clone();
        bad["cells"].as_array_mut().unwrap().pop();
        assert!(check(&bad, &ids[0]).is_err());
        Ok(())
    }
    #[test]
    fn withheld_is_complete_only_after_clean_transport_and_cleanup() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let ticket = proof("prior", "record", "driver");
        let metrics = root.join("prior.json");
        let receipt = root.join("prior.done");
        let private = root.join("prior.private");
        let withheld = "The queue is configurable";
        let good = json!({"accepted":true,"outcome":"complete","joined":true,
            "cleanup":{"closed":true,"remaining":0,"listener_released":true},
            "completion":contract::tests::withheld_completion(withheld)?});
        persist_result(root, "prior", &ticket, create(&metrics)?, good.clone())?;
        let saved = contract::decode(&std::fs::read(&metrics)?)?;
        assert_eq!(saved["semantic_status"], "withheld_unknown");
        assert_eq!(saved["review_eligible"], false);
        assert_eq!(saved["completion"]["finish"], "length");
        assert_eq!(saved["completion"]["format_valid"], false);
        assert!(!saved.to_string().contains(withheld));
        assert!(saved["completion"].get("review").is_none());
        assert!(!private.exists());
        // The next invocation checks this exact proof. Reusing the cell fails.
        drop(require_file(&receipt, &ticket)?);
        assert!(create(&metrics).is_err());

        for (field, value) in [
            ("/outcome", json!("resource_stop")),
            ("/outcome", json!("response_rejected")),
            ("/accepted", json!(false)),
            ("/joined", json!(false)),
            ("/cleanup/closed", json!(false)),
            ("/cleanup/remaining", json!(1)),
            ("/cleanup/listener_released", json!(false)),
            ("/completion/screened", Value::Null),
            ("/completion/screened", json!(true)),
        ] {
            let dir = tempfile::tempdir()?;
            let path = dir.path();
            let mut bad = good.clone();
            *bad.pointer_mut(field).unwrap() = value;
            let file = create(&path.join("test.json"))?;
            assert!(persist_result(path, "test", &ticket, file, bad).is_err());
            assert!(!path.join("test.done").exists() && !path.join("test.private").exists());
        }
        Ok(())
    }

    #[test]
    fn review_requires_verified_cleanup() -> Result<()> {
        let good = json!({"outcome":"complete","accepted":true,"joined":true,"cleanup":{"closed":true,"remaining":0,"listener_released":true},"completion":{"screened":true,"review":"500 rows"}});
        for field in [
            "/accepted",
            "/joined",
            "/outcome",
            "/cleanup/closed",
            "/cleanup/remaining",
            "/cleanup/listener_released",
            "/completion/screened",
        ] {
            let mut bad = good.clone();
            *bad.pointer_mut(field).unwrap() = Value::Null;
            assert!(finalize(&mut bad).is_err());
        }
        let mut out = good;
        assert_eq!(finalize(&mut out)?.as_deref(), Some("500 rows"));
        assert!(!out.to_string().contains("500 rows"));
        Ok(())
    }
}
