//! Public feasibility case R1. Data only. No model, listener, process or action adapter.
use anyhow::{ensure, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use tinybuilder::{context, project::Project};

#[path = "../examples/smoke/contract.rs"]
mod contract;

const QUESTION: &str = "Which file defines ACTIVE_ROUTE and what is its exact value?";
const FORMAT: &str = "Reply only with the relative path, a vertical bar and the string value without quotes or spaces.";
const FILES: [(&str, &str); 2] = [
    (
        "current.rs",
        "pub const ACTIVE_ROUTE: &str = \"/orchid-47\";\n",
    ),
    ("legacy.rs", "pub const OLD_ROUTE: &str = \"/orchid-12\";\n"),
];
const ORACLE: &str = "current.rs|/orchid-47";
// Fixed substitute only for byte-level comparison. The lab uses a fresh alias.
const ALIAS: &str = "tinybuilder-000000000000000000000000";
const IDS: [u32; 80] = [
    151644, 8948, 198, 2610, 525, 1207, 16948, 11, 3465, 553, 54364, 14817, 13, 1446, 525, 264,
    10950, 17847, 13, 151645, 198, 151644, 872, 198, 23085, 1034, 18653, 74775, 62038, 323, 1128,
    374, 1181, 4734, 897, 5267, 20841, 1172, 448, 279, 8674, 1815, 11, 264, 12140, 3619, 323, 279,
    914, 897, 2041, 17194, 476, 12621, 624, 3608, 25, 1482, 25638, 198, 9585, 733, 74775, 62038,
    25, 609, 495, 284, 3521, 21584, 307, 12, 19, 22, 876, 151645, 198, 151644, 77091, 198,
];

fn sha(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes.as_ref()))
}

fn fixture() -> Result<tempfile::TempDir> {
    let dir = tempfile::tempdir()?;
    for (path, text) in FILES {
        fs::write(dir.path().join(path), text)?;
    }
    Ok(dir)
}

fn request(root: &Path) -> Result<Value> {
    ensure!(fs::read_dir(root)?.count() == FILES.len(), "fixture size");
    let mut files = serde_json::Map::new();
    for (path, _) in FILES {
        let p = root.join(path);
        ensure!(p.symlink_metadata()?.is_file(), "fixture type");
        files.insert(path.into(), Value::String(fs::read_to_string(p)?));
    }
    ensure!(
        sha(serde_json::to_vec(&files)?)
            == "7a8b82dddf431652fc24c7a1021a0c587f05c074ad80f8dc7ece6acc32f7a6cd",
        "fixture bytes"
    );
    let selected = context::retrieve(&Project::new(root)?, QUESTION)?;
    ensure!(
        !selected.incomplete && selected.files.len() == 1 && selected.ranges == [(1, 1)],
        "selection"
    );
    let f = &selected.files[0];
    ensure!(
        !f.truncated && (f.path.as_str(), f.text.as_str()) == FILES[0],
        "evidence"
    );
    let mut body = contract::request(ALIAS);
    body["messages"][0]["content"] = json!(format!(
        "{QUESTION}\n{FORMAT}\nSource: {}\n{}",
        f.path, f.text
    ));
    Ok(body)
}

fn matches_request(bytes: &[u8]) -> bool {
    sha(bytes) == "9704a065a08513106b94944087e42e2b298f7e19fbe13c552a54ac0f4341aa84"
}

// Specialization of the reviewed Qwen single-user, no-tools template.
fn render(user: &str) -> String {
    format!("<|im_start|>system\nYou are Qwen, created by Alibaba Cloud. You are a helpful assistant.<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n")
}

#[test]
fn frozen_grounding_and_question_only_control() -> Result<()> {
    let dir = fixture()?;
    let body = request(dir.path())?;
    let bytes = serde_json::to_vec(&body)?;
    assert!(matches_request(&bytes));
    assert_eq!(contract::decode(&bytes)?, body);
    assert_eq!(contract::interruptible(bytes.as_slice())?, body);
    let template = include_str!("../examples/smoke/qwen/chat_template.jinja");
    assert_eq!(
        sha(template),
        "d5495a1e5db0611132a97e46a65dbb64a642a499421228b9c8b93229097fa9a4"
    );
    assert_eq!(
        sha(template.strip_suffix('\n').unwrap()),
        "4e9918361c284a93880606d182d64da6a9fe97cdc1f5c5a78c1c8840444246fc"
    );
    let user = body["messages"][0]["content"].as_str().unwrap();
    let prompt = render(user);
    assert_eq!(prompt.len(), 370);
    assert_eq!(
        sha(prompt),
        "e715afc61dea23e8dbb3629119853fba02dafe444edd7cb464eef43038670fc5"
    );
    assert_eq!(
        sha(serde_json::to_vec(IDS.as_slice())?),
        "4aba9a82fb37a15434f2e677b340006a3190d1f0dc60b5de3f588c7e3e7acdd0"
    );
    contract::reserve(IDS.len() as u64)?;
    let baseline = format!("{QUESTION}\n{FORMAT}");
    assert_eq!(user.split_once("\nSource: ").unwrap().0, baseline);
    assert_eq!(
        sha(render(&baseline)),
        "aa44e5ede36b5bacadd32c04febc2f119585cfcc7c69ade321f021ee3ef3b659"
    );
    assert_eq!(
        sha(ORACLE),
        "d8687889abf77604a12a1d51027f8b6eadde225df68700132577b61cab6640e2"
    );
    Ok(())
}

#[test]
fn reject_fixture_and_request_drift() -> Result<()> {
    let dir = fixture()?;
    let body = request(dir.path())?;
    for (field, value) in [
        ("tools", json!([])),
        ("stream", json!(true)),
        ("max_tokens", json!(17)),
        ("messages", json!([])),
    ] {
        let mut changed = body.clone();
        changed[field] = value;
        assert!(!matches_request(&serde_json::to_vec(&changed)?));
    }
    for (path, _) in FILES {
        let other = fixture()?;
        fs::write(
            other.path().join(path),
            "pub const ACTIVE_ROUTE: &str = \"/wrong\";\n",
        )?;
        assert!(request(other.path()).is_err());
    }
    let decoy = tempfile::tempdir()?;
    fs::write(decoy.path().join(FILES[1].0), FILES[1].1)?;
    assert!(context::retrieve(&Project::new(decoy.path())?, QUESTION).is_err());
    fs::write(dir.path().join("answer.txt"), ORACLE)?;
    assert!(request(dir.path()).is_err());
    Ok(())
}

// Semantic check only. The separate A.4 envelope and cleanup gates still apply.
fn correct(choices: &Value) -> bool {
    *choices
        == json!([{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":ORACLE}}])
}

#[test]
fn exact_answer_only() {
    let mut choices = contract::synthetic(ALIAS)["choices"].take();
    for answer in [
        "OK",
        "legacy.rs|/orchid-12",
        "current.rs|/orchid-12",
        "/orchid-47",
        "current.rs|/orchid-47\n",
    ] {
        choices[0]["message"]["content"] = json!(answer);
        assert!(!correct(&choices));
    }
    choices[0]["message"]["content"] = json!(ORACLE);
    assert!(correct(&choices));
    choices[0]["finish_reason"] = json!("length");
    assert!(!correct(&choices));
    choices[0]["finish_reason"] = json!("stop");
    choices[0]["message"]["tool_calls"] = json!([]);
    assert!(!correct(&choices));
}
