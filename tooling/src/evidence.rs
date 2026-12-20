//! Immutable Git objects are data only. The corrected lane checks the exact
//! full output and also recomputes the frozen projection and accounting.
use crate::{
    archive::{self, hash, Kind},
    repo,
};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};

const ANCHOR: &str = "3970bd4a7241730b22fe4ae983b7c2a4028f73be";
const BASE: &str = "8814ec53d6cc6bdb2bf6b6b0116c17e086c953da";
const MANIFEST: &str = "8cc7b2da0a892acd9ec67cbd2d9ecb528e2618bc2223be016241d8617b5cf192";
const MATCHED: &str = "864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c";
const SESSION: &str = "35aad1ed775643a8505a223cbf712bf94fcb1c4299fa15e0e45287232ae23185";
const TRANSPORT: &str = "c2e23c30b021a25cf426f0a73f83112f612a2a5d00258cd5ebbc93206d3bab4a";
const DIR: &str = "docs/research/evidence";

pub fn manifest() -> Result<Vec<u8>> {
    let corpus: Vec<Value> = serde_json::from_str(include_str!("../corpus.json"))?;
    let mut cases = vec![];
    let mut ids = BTreeSet::new();
    let mut complete = 0;
    let mut visible = 0;
    for data in corpus {
        let repo = data["repo"].as_str().context("repo")?;
        let sources = data["classes"]
            .as_object()
            .context("classes")?
            .iter()
            .map(|(name, text)| (format!("app/CodingV1/{name}.php"), text))
            .collect::<BTreeMap<_, _>>();
        ensure!(sources.len() == 5, "Wrong source count");
        for task in data["tasks"].as_array().context("tasks")? {
            let name = task["name"].as_str().context("task")?;
            let edits = task["changes"].as_array().context("edits")?;
            let replacements = task["wrong"].as_array().context("wrong")?;
            ensure!(edits.len() == replacements.len(), "Fault count");
            for omitted in sources.keys() {
                let id = format!("{repo}/{name}/{omitted}");
                ensure!(ids.insert(id.clone()), "Duplicate panel");
                let mut panel = sources.clone();
                panel.remove(omitted);
                let mut reference = vec![];
                let mut wrong = vec![];
                for (edit, fault) in edits.iter().zip(replacements) {
                    let path = format!("app/CodingV1/{}.php", edit[0].as_str().context("class")?);
                    if panel.contains_key(&path) {
                        reference.push(json!({"path":path,"old":edit[1],"new":edit[2]}));
                        wrong.push(json!({"path":path,"old":edit[1],"new":fault}));
                    }
                }
                complete += usize::from(reference.len() == edits.len());
                visible += usize::from(!reference.is_empty());
                cases.push(json!({"id":id,"task":task["prompt"],"sources":panel,"reference":reference,"wrong":wrong,"required_edits":edits.len()}));
            }
        }
    }
    ensure!(
        (cases.len(), complete, visible) == (60, 46, 50),
        "Frozen denominators changed"
    );
    let mut bytes = serde_json::to_vec(&json!({"version":1,"cases":cases}))?;
    bytes.push(b'\n');
    ensure!(hash(&bytes) == MANIFEST, "Frozen manifest changed");
    Ok(bytes)
}

pub(crate) fn git(args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .arg("--no-replace-objects")
        .args(args)
        .current_dir(repo())
        .output()?;
    ensure!(
        out.status.success(),
        "Required Git history missing for {args:?}"
    );
    Ok(out.stdout)
}
pub(crate) fn object(rev: &str, path: &str) -> Result<Vec<u8>> {
    git(&["cat-file", "blob", &format!("{rev}:{path}")])
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().context("Required text")
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().context("Required array")
}

fn history() -> Result<BTreeMap<String, Vec<u8>>> {
    for ancestor in [ANCHOR, BASE] {
        git(&["merge-base", "--is-ancestor", ancestor, "HEAD"])?;
    }
    for (path, blob) in [
        (
            "benchmarks/coding_v1_corpus.py",
            "12c5ed630a74bfa6d6a7a0ae79d8aa7689219e2d",
        ),
        (
            "benchmarks/matched_proposal_eval.py",
            "f3db76e299c72036e4ebc4a19bd0a092ff64fdaa",
        ),
    ] {
        ensure!(
            git(&["rev-parse", &format!("{BASE}:{path}")])? == format!("{blob}\n").as_bytes(),
            "Corpus source changed"
        );
    }
    let frozen = |path: &str| -> Result<Vec<u8>> {
        let name = format!("{DIR}/{path}");
        let bytes = object(ANCHOR, &name)?;
        ensure!(
            fs::read(repo().join(&name))? == bytes,
            "Working evidence changed: {name}"
        );
        Ok(bytes)
    };
    let provenance: Value = serde_json::from_slice(&frozen("matched-report-provenance.json")?)?;
    ensure!(
        provenance["historical_reexecution"] == "blocked_pending_security_review",
        "Historical execution boundary"
    );
    let sources = array(&provenance["source_snapshots"])?;
    ensure!(sources.len() == 5, "Historical sources incomplete");
    for source in sources {
        let commit = text(&source["commit"])?;
        ensure!(
            git(&["rev-parse", &format!("{commit}^{{tree}}")])?
                == format!("{}\n", text(&source["tree"])?).as_bytes(),
            "Historical tree mismatch"
        );
        for (key, path) in [
            ("cargo_toml_sha256", "rust/Cargo.toml"),
            ("cargo_lock_sha256", "rust/Cargo.lock"),
            ("matched_eval_sha256", "benchmarks/matched_proposal_eval.py"),
            (
                "session_checker_sha256",
                "benchmarks/scripted_session_check.py",
            ),
        ] {
            if let Some(digest) = source.get(key) {
                ensure!(
                    hash(&object(commit, path)?) == text(digest)?,
                    "Historical source changed: {path}"
                );
            }
        }
    }
    let report = frozen("matched-report.json")?;
    ensure!(
        hash(&report) == MATCHED
            && provenance["member_sha256"] == MATCHED
            && provenance["member_size_bytes"] == report.len(),
        "Frozen report changed"
    );
    let archives = array(&provenance["artifact_sources"])?;
    ensure!(archives.len() == 4, "Missing artifact");
    let mut members = BTreeMap::new();
    for source in archives {
        let data = frozen(text(&source["archive_path"])?)?;
        ensure!(
            data.len() <= 2_000_000 && hash(&data) == text(&source["archive_sha256"])?,
            "Archive identity mismatch"
        );
        let mut expected = BTreeMap::new();
        if let Some(rows) = source.get("members") {
            for m in array(rows)? {
                expected.insert(
                    text(&m["name"])?,
                    (
                        m["size_bytes"].as_u64().context("size")?,
                        text(&m["sha256"])?,
                    ),
                );
            }
        } else {
            expected.insert("matched-report.json", (report.len() as u64, MATCHED));
        }
        archive::visit(&data, true, |entry| {
            let (size, digest) = expected
                .remove(entry.path.as_str())
                .context("Unexpected member")?;
            ensure!(
                entry.kind == Kind::Regular
                    && size <= 600_000
                    && entry.data.len() as u64 == size
                    && hash(&entry.data) == digest,
                "Evidence member changed"
            );
            if let Some(old) = members.insert(entry.path.clone(), entry.data) {
                ensure!(old == members[&entry.path], "Duplicate reports differ");
            }
            Ok(())
        })?;
        ensure!(expected.is_empty(), "Missing ZIP members");
    }
    ensure!(
        members["matched-report.json"] == report
            && members["session-baseline.json"] == report
            && members["transport-baseline.json"] == members["session-candidate.json"]
            && members["transport-candidate.json"] == members["session-candidate.json"],
        "Baseline changed"
    );
    Ok(members)
}

fn number(v: &Value, key: &str) -> Result<u64> {
    v[key]
        .as_u64()
        .with_context(|| format!("Missing unsigned {key}"))
}

fn verify_accounting(row: &Value, wire: &Value) -> Result<()> {
    let l = &row["session_ledger"];
    let n = |key| number(l, key);
    let slots = n("budget_slots")?;
    let attempts = n("attempted_rounds")?;
    let curated = n("curated_slots")?;
    ensure!(
        (1..=4).contains(&slots) && attempts <= 4 && curated <= 1 && attempts + curated == slots,
        "Callback ceiling"
    );
    let requests = n("budgeted_request_bytes")?;
    let envelope = n("response_envelope_bytes_observed")?;
    ensure!(
        requests <= 65536 * slots
            && n("budgeted_output_tokens")? == 1024 * slots
            && n("response_content_bytes_observed")? <= envelope
            && envelope <= 65536 * slots
            && n("admitted_response_bytes")? <= envelope,
        "Byte budget"
    );
    ensure!(
        n("staged_edits")? <= n("attempted_edits")?
            && n("attempted_edits")? <= 16
            && n("staged_edit_bytes")? <= n("attempted_edit_bytes")?
            && n("attempted_edit_bytes")? <= 65536,
        "Edit budget"
    );
    for key in [
        "budget_slots",
        "attempted_rounds",
        "budgeted_request_bytes",
        "budgeted_output_tokens",
        "attempted_edits",
        "staged_edits",
        "request_sha256",
        "unparseable_edit_responses",
    ] {
        ensure!(l[key] == row[key], "Session mismatch for {key}");
    }
    ensure!(
        array(&l["request_sha256"])?.len() == slots as usize
            && l["abstentions"] == row["abstention_responses"]
            && n("abstentions")? <= slots,
        "Request ledger"
    );
    for (key, want) in [
        ("stale_after", row["control"] == "stale"),
        ("budget_rejections", row["control"] == "budget_exhaustion"),
        (
            "unsupported_abstentions",
            row["status"] == "abstention_unsupported",
        ),
        ("malformed_responses", row["control"] == "malformed"),
        ("unparseable_edit_responses", row["control"] == "malformed"),
        ("stale_before", false),
        ("denied_steps", false),
        ("callback_failures", false),
    ] {
        ensure!(n(key)? == u64::from(want), "Incorrect {key}");
    }
    for key in ["case", "arm", "control"] {
        ensure!(wire[key] == row[key], "Transport key mismatch");
    }
    let bytes = envelope + 51 * slots;
    ensure!(
        wire["expected_wire_bytes"] == bytes
            && wire["transport"]
                == json!({
                    "slots":slots,"admitted_frames":slots,"transport_submissions":attempts,"curated_slots":curated,
                    "request_bytes":requests,"requested_output_units":1024*slots,"response_wire_bytes_read":bytes,
                    "mock_prompt_units":512*slots,"mock_output_units_observed":32*slots,"faults":[],"failure_stage":null
                }),
        "Transport accounting mismatch"
    );
    Ok(())
}

fn validate(matched: &[u8], session: &[u8], accounting: &[u8]) -> Result<Value> {
    // Pin bytes before parsing. This also rejects duplicate-key or whitespace
    // variants that a value-only JSON comparison could admit.
    ensure!(
        hash(matched) == MATCHED && hash(session) == SESSION && hash(accounting) == TRANSPORT,
        "Evidence digest mismatch"
    );
    let base: Value = serde_json::from_slice(matched)?;
    let mut current: Value = serde_json::from_slice(session)?;
    let wire: Value = serde_json::from_slice(accounting)?;
    ensure!(
        wire["manifest_sha256"] == MANIFEST
            && wire["unit_kind"] == "fixed_mock_not_tokens"
            && wire["actual_tokens"].is_null()
            && wire["semantic_observations"] == 0,
        "Transport metadata"
    );
    ensure!(
        current["manifest_sha256"] == MANIFEST
            && current["semantic_correctness"].is_null()
            && current["semantic_observations"] == 0
            && current["round_limit_control"] == json!({"callbacks":4,"fifth_denied":true}),
        "Trial metadata"
    );
    let rows = current["trials"].as_array_mut().context("Trial array")?;
    let transport = array(&wire["trials"])?;
    ensure!(rows.len() == 330 && transport.len() == 330, "Trial count");
    let mut keys = BTreeSet::new();
    let mut totals = BTreeMap::<String, BTreeMap<String, u64>>::new();
    let mut references = 0;
    for (row, frame) in rows.iter_mut().zip(transport) {
        verify_accounting(row, frame)?;
        ensure!(
            row["disk_unchanged"] == true
                && row["semantic_correctness"].is_null()
                && row["actual_output_tokens"].is_null(),
            "Evidence boundary"
        );
        let arm = text(&row["arm"])?.to_owned();
        ensure!(
            keys.insert((
                arm.clone(),
                row["case"].to_string(),
                row["control"].to_string()
            )),
            "Duplicate trial"
        );
        references += usize::from(row["control"] == "reference");
        let total = totals.entry(arm).or_default();
        for key in [
            "slots",
            "response_wire_bytes_read",
            "mock_prompt_units",
            "mock_output_units_observed",
        ] {
            *total.entry(key.into()).or_default() += number(&frame["transport"], key)?;
        }
        row.as_object_mut()
            .context("Trial")?
            .remove("session_ledger");
    }
    ensure!(
        current == base && references == 300 && totals.len() == 5,
        "Matched projection changed"
    );
    Ok(
        json!({"transport_rows_verified":330,"unit_kind":"fixed_mock_not_tokens","actual_tokens":null,
        "semantic_observations":0,"totals_by_arm":totals}),
    )
}

pub fn verify(files: Option<(&Path, &Path)>) -> Result<()> {
    let frozen = history()?;
    let session = &frozen["session-candidate.json"];
    let transport = &frozen["transport-accounting.json"];
    let mut summary = validate(&frozen["matched-report.json"], session, transport)?;
    if let Some((report, wire)) = files {
        ensure!(
            fs::metadata(report)?.len() == session.len() as u64 && fs::read(report)? == *session,
            "Corrected session bytes differ"
        );
        ensure!(
            fs::metadata(wire)?.len() == transport.len() as u64 && fs::read(wire)? == *transport,
            "Corrected accounting bytes differ"
        );
        summary["lane"] = json!("corrected-source-deterministic-controls");
        summary["source_commit"] =
            json!(std::str::from_utf8(&git(&["rev-parse", "HEAD"])?)?.trim());
        summary["cargo_lock_sha256"] = json!(archive::file_hash(&repo().join("rust/Cargo.lock"))?);
        summary["report_sha256"] = json!(SESSION);
        summary["semantic_correctness"] = Value::Null;
    } else {
        summary["lane"] = json!("historical-data-only");
    }
    println!("{summary}");
    Ok(())
}

#[test]
fn exact_corpus_and_denominators() -> Result<()> {
    manifest()?;
    Ok(())
}

#[test]
fn reject_accounting_drift_and_duplicate_keys() -> Result<()> {
    let mut data = BTreeMap::new();
    for file in [
        "pr31-scripted-session-evidence.zip",
        "pr32-corrected-mock-transport-evidence.zip",
    ] {
        archive::visit(
            &fs::read(repo().join(DIR).join("archives").join(file))?,
            true,
            |m| {
                data.insert(m.path, m.data);
                Ok(())
            },
        )?;
    }
    let report = &data["session-candidate.json"];
    let wire = &data["transport-accounting.json"];
    let base = &data["session-baseline.json"];
    validate(base, report, wire)?;
    let mut edited = vec![b'{'];
    edited.extend_from_slice(br#""trials":[],"#);
    edited.extend_from_slice(&report[1..]);
    assert!(validate(base, &edited, wire).is_err());
    let session: Value = serde_json::from_slice(report)?;
    let transport: Value = serde_json::from_slice(wire)?;
    let row = &session["trials"][0];
    let frame = &transport["trials"][0];
    for key in [
        "budget_slots",
        "denied_steps",
        "stale_before",
        "callback_failures",
        "attempted_edits",
        "response_content_bytes_observed",
    ] {
        let mut bad = row.clone();
        bad["session_ledger"][key] = json!(999999);
        assert!(verify_accounting(&bad, frame).is_err());
    }
    for key in [
        "slots",
        "response_wire_bytes_read",
        "mock_output_units_observed",
        "faults",
        "failure_stage",
    ] {
        let mut bad = frame.clone();
        bad["transport"][key] = json!(99);
        assert!(verify_accounting(row, &bad).is_err());
    }
    Ok(())
}
