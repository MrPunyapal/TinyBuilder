//! Separate compile-time binding. No existing development consent is valid here.
use super::*;
use identity::{digest, lock};
use std::{io::Read, path::PathBuf};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    source: String,
    attempt: String,
    runtime: PathBuf,
    model: PathBuf,
    connected_laravel_v1: bool,
    loader_verified: bool,
    advisories_reviewed: bool,
    license_reviewed: bool,
}

fn validate(bytes: &[u8], expected: &str, source: &str, id: &str) -> Result<Record> {
    ensure!(hash(bytes) == expected, "record");
    let r: Record = serde_json::from_value(smoke::decode(bytes)?)?;
    ensure!(
        source.len() == 40
            && source.bytes().all(|b| b.is_ascii_hexdigit())
            && source == r.source
            && r.attempt == id
            && id.len() == 32
            && id
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
            && r.connected_laravel_v1
            && r.loader_verified
            && r.advisories_reviewed
            && r.license_reviewed,
        "approval"
    );
    Ok(r)
}
pub fn run(args: &[String]) -> Result<Value> {
    let [flag, path, expected_driver, id] = args else {
        anyhow::bail!("arguments")
    };
    ensure!(
        flag == "--laravel-v1" && cfg!(target_arch = "x86_64"),
        "unsupported"
    );
    let (Some(expected), Some(source)) = (
        option_env!("TB_LARAVEL_RECORD_SHA256"),
        option_env!("TB_LARAVEL_SOURCE"),
    ) else {
        anyhow::bail!("unarmed")
    };
    identity::check_elevation(identity::elevation())?;
    let driver_file = lock(&std::env::current_exe()?, 128 << 20)?;
    ensure!(digest(&driver_file)? == *expected_driver, "driver identity");
    let mut bytes = Vec::new();
    lock(Path::new(path), 16384)?.read_to_end(&mut bytes)?;
    let record = validate(&bytes, expected, source, id)?;
    admission::loader(Path::new(
        &std::env::var_os("SystemRoot").ok_or_else(|| anyhow::anyhow!("system root"))?,
    ))?;
    let exe = record.runtime.join("llama-server.exe");
    let server = lock(&exe, 11692544)?;
    let model = lock(&record.model, 1117320768)?;
    artifact(&digest(&server)?, &digest(&model)?)?;
    let entries = record
        .runtime
        .read_dir()?
        .collect::<std::io::Result<Vec<_>>>()?;
    ensure!(
        entries.len() == 1 && entries[0].path() == exe,
        "unexpected runtime files"
    );
    let pins = identity::Pins {
        exe,
        model: record.model,
        build: "b1-03813c5".into(),
        template: "4e9918361c284a93880606d182d64da6a9fe97cdc1f5c5a78c1c8840444246fc".into(),
        prompt: PROMPT.into(),
        tokens: IDS.to_vec(),
        record: expected.into(),
        driver: expected_driver.clone(),
        _locks: vec![driver_file, server, model],
    };
    windows::console()?;
    let _marker = admission::claim(&pins.model, id, expected, expected_driver)?;
    let mut report = driver::run("approved", Some(&pins))?;
    report["kind"] = json!("laravel-trace-v1");
    report["attempt_id"] = json!(id);
    Ok(report)
}
#[test]
fn admission_requires_all_attestations() {
    let source = "a".repeat(40);
    let id = "b".repeat(32);
    let r = json!({"source":source,"attempt":id,"runtime":"test","model":"test","connected_laravel_v1":true,"loader_verified":true,"license_reviewed":true,"advisories_reviewed":true});
    let bytes = serde_json::to_vec(&r).unwrap();
    assert!(validate(&bytes, &hash(&bytes), &source, &id).is_ok());
    assert!(validate(&bytes, &hash(&bytes), &source, &"c".repeat(32)).is_err());
    for field in [
        "loader_verified",
        "connected_laravel_v1",
        "license_reviewed",
        "advisories_reviewed",
    ] {
        let mut bad = r.clone();
        bad[field] = json!(false);
        let data = serde_json::to_vec(&bad).unwrap();
        assert!(validate(&data, &hash(&data), &source, &id).is_err());
    }
}

#[test]
fn ordinary_build_has_no_launch_authority() {
    if option_env!("TB_LARAVEL_RECORD_SHA256").is_none() {
        let args = ["--laravel-v1", "missing", "invalid", "invalid"].map(String::from);
        assert_eq!(run(&args).unwrap_err().to_string(), "unarmed");
    }
}
