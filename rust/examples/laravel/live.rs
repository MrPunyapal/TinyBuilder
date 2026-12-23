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
    #[serde(alias = "connected_laravel_labels_v1")]
    connected_laravel_v1: bool,
    loader_verified: bool,
    advisories_reviewed: bool,
    license_reviewed: bool,
}

fn validate(case: Case, bytes: &[u8], expected: &str, source: &str, id: &str) -> Result<Record> {
    ensure!(hash(bytes) == expected, "record");
    let object = smoke::decode(bytes)?;
    let field = match case {
        Case::Numeric => "connected_laravel_v1",
        Case::Labels => "connected_laravel_labels_v1",
    };
    ensure!(object[field] == true, "wrong case");
    let r: Record = serde_json::from_value(object)?;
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
// No missing, mixed, or historical build pins may select a live case.
type Pair<'a> = (Option<&'a str>, Option<&'a str>);
fn binding<'a>(
    case: Case,
    flag: &str,
    numeric: Pair<'a>,
    labels: Pair<'a>,
    historical: bool,
) -> Result<(&'a str, &'a str)> {
    ensure!(!historical, "foreign binding");
    let pair = match (case, flag, numeric, labels) {
        (Case::Numeric, "--laravel-v1", pair, (None, None)) => pair,
        (Case::Labels, "--laravel-labels-v1", (None, None), pair) => pair,
        _ => anyhow::bail!("unsupported binding"),
    };
    let (Some(digest), Some(source)) = pair else {
        anyhow::bail!("unarmed")
    };
    ensure!(
        digest.len() == 64
            && digest.bytes().all(|x| x.is_ascii_hexdigit())
            && source.len() == 40
            && source.bytes().all(|x| x.is_ascii_hexdigit()),
        "invalid binding"
    );
    Ok((digest, source))
}
pub fn run(args: &[String], numeric: &str) -> Result<Value> {
    let [flag, path, expected_driver, id] = args else {
        anyhow::bail!("arguments")
    };
    ensure!(cfg!(target_arch = "x86_64"), "unsupported");
    let (expected, source) = binding(
        ACTIVE,
        flag,
        (
            option_env!("TB_LARAVEL_RECORD_SHA256"),
            option_env!("TB_LARAVEL_SOURCE"),
        ),
        (
            option_env!("TB_LARAVEL_LABEL_RECORD_SHA256"),
            option_env!("TB_LARAVEL_LABEL_SOURCE"),
        ),
        [
            option_env!("TINYBUILDER_DEV_V1_RECORD_SHA256"),
            option_env!("TINYBUILDER_DEV_V1_MANIFEST_SHA256"),
            option_env!("TINYBUILDER_DEV_V1_SOURCE"),
            option_env!("TINYBUILDER_SMOKE_RECORD_SHA256"),
            option_env!("TINYBUILDER_RUNTIME_MANIFEST_SHA256"),
            option_env!("TINYBUILDER_SMOKE_SOURCE"),
        ]
        .iter()
        .any(Option::is_some),
    )?;
    identity::check_elevation(identity::elevation())?;
    let driver_file = lock(&std::env::current_exe()?, 128 << 20)?;
    ensure!(digest(&driver_file)? == *expected_driver, "driver identity");
    let mut bytes = Vec::new();
    lock(Path::new(path), 16384)?.read_to_end(&mut bytes)?;
    let record = validate(ACTIVE, &bytes, expected, source, id)?;
    let (text, prompt, tokens) = ACTIVE.prepare(numeric)?;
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
        prompt: prompt.into(),
        tokens: tokens.to_vec(),
        record: expected.into(),
        driver: expected_driver.clone(),
        _locks: vec![driver_file, server, model],
    };
    INPUT
        .set(text)
        .map_err(|_| anyhow::anyhow!("input already set"))?;
    windows::console()?;
    let _marker = admission::claim(&pins.model, id, expected, expected_driver)?;
    let mut report = driver::run("approved", Some(&pins))?;
    report["kind"] = json!(match ACTIVE {
        Case::Numeric => "laravel-trace-v1",
        Case::Labels => "laravel-labels-v1",
    });
    report["attempt_id"] = json!(id);
    Ok(report)
}
#[test]
fn admission_requires_all_attestations() {
    let source = "a".repeat(40);
    let id = "b".repeat(32);
    let r = json!({"source":source,"attempt":id,"runtime":"test","model":"test","connected_laravel_v1":true,"loader_verified":true,"license_reviewed":true,"advisories_reviewed":true});
    let bytes = serde_json::to_vec(&r).unwrap();
    assert!(validate(Case::Numeric, &bytes, &hash(&bytes), &source, &id).is_ok());
    assert!(validate(
        Case::Numeric,
        &bytes,
        &hash(&bytes),
        &source,
        &"c".repeat(32)
    )
    .is_err());
    for field in [
        "loader_verified",
        "connected_laravel_v1",
        "license_reviewed",
        "advisories_reviewed",
    ] {
        let mut bad = r.clone();
        bad[field] = json!(false);
        let data = serde_json::to_vec(&bad).unwrap();
        assert!(validate(Case::Numeric, &data, &hash(&data), &source, &id).is_err());
    }
}

#[test]
fn ordinary_build_has_no_launch_authority() {
    if option_env!("TB_LARAVEL_RECORD_SHA256").is_none() {
        let args = ["--laravel-v1", "missing", "invalid", "invalid"].map(String::from);
        assert_eq!(run(&args, "").unwrap_err().to_string(), "unarmed");
        let label_args = ["--laravel-labels-v1", "missing", "invalid", "invalid"].map(String::from);
        assert!(run(&label_args, "").is_err());
    }
}

#[test]
fn disjoint_live_authority() {
    // Synthetic constants only, never compile or persist a private binding in tests.
    let empty = (None, None);
    let pair = (Some("a".repeat(64)), Some("b".repeat(40)));
    let valid = (pair.0.as_deref(), pair.1.as_deref());
    let numeric = "--laravel-v1";
    let labels = "--laravel-labels-v1";
    assert!(binding(Case::Labels, labels, empty, valid, false).is_ok());
    assert!(binding(Case::Numeric, numeric, valid, empty, false).is_ok());
    for (case, flag) in [(Case::Labels, labels), (Case::Numeric, numeric)] {
        assert!(binding(case, flag, empty, empty, false).is_err());
        assert!(binding(case, flag, valid, valid, false).is_err());
        assert!(binding(case, flag, empty, valid, true).is_err());
        assert!(binding(case, flag, valid, empty, true).is_err());
        assert!(binding(case, "--development-v1", empty, valid, false).is_err());
    }
    assert!(binding(Case::Labels, labels, valid, empty, false).is_err());
    assert!(binding(Case::Numeric, numeric, empty, valid, false).is_err());
    assert!(binding(Case::Labels, numeric, empty, valid, false).is_err());
    assert!(binding(Case::Numeric, labels, valid, empty, false).is_err());
    assert!(binding(Case::Labels, labels, empty, (valid.0, None), false).is_err());
    assert!(binding(Case::Labels, labels, empty, (None, valid.1), false).is_err());
}

#[test]
fn label_record_is_not_interchangeable() {
    let source = "b".repeat(40);
    let id = "d".repeat(32);
    let record = json!({"source":source,"attempt":id,"runtime":"fixture","model":"fixture",
        "connected_laravel_labels_v1":true,"loader_verified":true,"license_reviewed":true,"advisories_reviewed":true});
    let check = |case, value: &Value| {
        let bytes = serde_json::to_vec(value).unwrap();
        validate(case, &bytes, &hash(&bytes), &source, &id)
    };
    assert!(check(Case::Labels, &record).is_ok());
    assert!(check(Case::Numeric, &record).is_err());
    for field in [
        "loader_verified",
        "license_reviewed",
        "advisories_reviewed",
        "connected_laravel_labels_v1",
        "source",
        "attempt",
    ] {
        let mut invalid = record.clone();
        invalid[field] = json!(false);
        assert!(check(Case::Labels, &invalid).is_err());
    }
    let mut mixed = record.clone();
    mixed["connected_laravel_v1"] = json!(true);
    for case in [Case::Numeric, Case::Labels] {
        assert!(check(case, &mixed).is_err());
    }
    mixed
        .as_object_mut()
        .unwrap()
        .remove("connected_laravel_labels_v1");
    assert!(check(Case::Labels, &mixed).is_err());
    assert!(check(Case::Numeric, &mixed).is_ok());
    let bytes = serde_json::to_vec(&record).unwrap();
    assert!(validate(Case::Labels, &bytes, &hash("changed"), &source, &id).is_err());
    assert!(validate(
        Case::Labels,
        &bytes,
        &hash(&bytes),
        &source,
        &"a".repeat(32)
    )
    .is_err());
}
