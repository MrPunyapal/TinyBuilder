//! Finite grammar and categorical response contract. No generated text is retained.
use super::{digest, preview::Row, smoke, wire};
use anyhow::{ensure, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::OnceLock;

pub const CHAT_LIMIT: usize = 1872;
pub const TEMPLATE: &str = "55b2f4a26ac9ee719330a61a0c39d9e538b0e9322212f048326318cff4f8674a";
pub const BUILD: &str = "b1-03813c5";
pub const GRAMMAR:&str="root ::= \"unknown\" | decision \" \" operator \" \" helper\ndecision ::= \"allow\" | \"deny\"\noperator ::= \"both\" | \"either\"\nhelper ::= \"true\" | \"false\"\n";
const GRAMMAR_SHA: &str = "00531fbdc0a445d78fe42185ce60d0ed81bf655fb4029dbeae03b1bd2c3b5067";
const ALIAS: &str = "tinybuilder-AAAAAAAAAAAAAAAAAAAAAAAA";
const OUTPUT: u64 = 16;
#[allow(unused_imports)]
pub use smoke::{decode, interruptible, synthetic, CONTEXT, LIMIT};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    task: String,
    arm: String,
    paths: Vec<String>,
    source_bytes: usize,
    source_sha256: String,
    user_sha256: String,
    pub rendered_sha256: String,
    retrieval_neutral: bool,
    pub ids: Vec<u32>,
    ids_sha256: String,
    chat: (usize, String),
    tokenize: (usize, String),
    complete_evidence: bool,
}
#[derive(Deserialize)]
struct Oracle {
    tasks: Vec<AnswerKey>,
}
#[derive(Deserialize)]
struct AnswerKey {
    id: String,
    expected: [String; 3],
    required: Vec<String>,
}
const REF: &str = include_str!("pins.json");
const ORACLE: &str =
    include_str!("../../../docs/research/2026-12-23-reference-factual-oracle.json");
pub struct Input {
    pub pins: Reference,
    user: String,
    expected: [String; 3],
}
pub static INPUT: OnceLock<Input> = OnceLock::new();

pub fn reserve(n: u64) -> Result<()> {
    ensure!((1..=CONTEXT - OUTPUT).contains(&n), "prompt budget");
    Ok(())
}
fn render(user: &str) -> String {
    format!("<|im_start|>system\nYou are Qwen, created by Alibaba Cloud. You are a helpful assistant.<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n")
}
pub fn prepare(index: usize, row: &Row) -> Result<Input> {
    let refs: Vec<Reference> = serde_json::from_str(REF)?;
    ensure!(refs.len() == 8, "reference rows");
    let pins = refs
        .into_iter()
        .nth(index)
        .ok_or_else(|| anyhow::anyhow!("cell"))?;
    let rendered = render(&row.user);
    ensure!(
        pins.task == row.task
            && pins.arm == row.arm
            && pins.paths == row.paths
            && pins.source_bytes == row.source_bytes
            && pins.source_sha256 == row.source_sha256
            && pins.user_sha256 == row.user_sha256
            && pins.rendered_sha256 == row.rendered_sha256
            && !pins.retrieval_neutral
            && !row.retrieval_neutral
            && digest(&rendered) == pins.rendered_sha256
            && digest(&row.user) == pins.user_sha256
            && digest(&serde_json::to_string(&pins.ids)?) == pins.ids_sha256
            && digest(GRAMMAR) == GRAMMAR_SHA,
        "frozen cell drift"
    );
    reserve(pins.ids.len() as u64)?;
    let oracle: Oracle = serde_json::from_str(ORACLE)?;
    ensure!(oracle.tasks.len() == 4, "oracle");
    let entry = oracle
        .tasks
        .into_iter()
        .find(|t| t.id == row.task)
        .ok_or_else(|| anyhow::anyhow!("oracle task"))?;
    ensure!(
        entry.required.len() == 2
            && pins.complete_evidence == entry.required.iter().all(|r| row.paths.contains(r)),
        "evidence"
    );
    ensure!(
        matches!(&entry.expected[0][..], "allow" | "deny")
            && matches!(&entry.expected[1][..], "both" | "either")
            && matches!(&entry.expected[2][..], "true" | "false"),
        "expected labels"
    );
    let input = Input {
        pins,
        user: row.user.clone(),
        expected: entry.expected,
    };
    let body = input.request(ALIAS);
    for path in [wire::CHAT, wire::COUNT, "/apply-template"] {
        input.outgoing(ALIAS, path, Some(&body))?;
    }
    input.outgoing(
        ALIAS,
        "/tokenize",
        Some(&json!({"content":rendered,"add_special":true,"parse_special":true})),
    )?;
    Ok(input)
}
impl Input {
    fn request(&self, alias: &str) -> Value {
        let mut v = smoke::request(alias);
        v["messages"][0]["content"] = json!(self.user);
        v["max_tokens"] = json!(OUTPUT);
        v["grammar"] = json!(GRAMMAR);
        v
    }
    fn outgoing(&self, alias: &str, path: &str, payload: Option<&Value>) -> Result<String> {
        let body = wire::request_body(path, payload)?;
        match (path, payload) {
            ("/health" | "/props" | "/v1/models", None) => (),
            ("/tokenize", Some(_)) => ensure!(
                body.len() == self.pins.tokenize.0 && digest(&body) == self.pins.tokenize.1,
                "tokenize pin"
            ),
            (wire::CHAT | wire::COUNT | "/apply-template", Some(chat)) => {
                ensure!(
                    alias.strip_prefix("tinybuilder-").is_some_and(
                        |s| s.len() == 24 && s.bytes().all(|b| b.is_ascii_alphanumeric())
                    ) && chat["model"] == alias,
                    "alias"
                );
                let mut normalized = chat.clone();
                normalized["model"] = json!(ALIAS);
                ensure!(
                    body.len() == self.pins.chat.0
                        && digest(&normalized.to_string()) == self.pins.chat.1,
                    "chat pin"
                );
            }
            _ => anyhow::bail!("request"),
        }
        Ok(body)
    }
    fn completion(&self, v: &Value, alias: &str, build: &str, n: u64) -> Result<Value> {
        ensure!(
            build == BUILD && n == self.pins.ids.len() as u64,
            "identity"
        );
        smoke::identity(v, alias, build)?;
        let mut out = smoke::accounting(v, n, OUTPUT)?;
        let ch = &v["choices"][0];
        let text = ch["message"]["content"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("choice content"))?;
        let finish = ch["finish_reason"].as_str().unwrap_or("");
        ensure!(
            matches!(finish, "stop" | "length")
                && text.len() <= 1024
                && v["choices"]
                    == json!([{"index":0,"finish_reason":finish,"message":{"role":"assistant","content":text}}]),
            "choice"
        );
        ensure!(
            finish != "length" || v["usage"]["completion_tokens"] == OUTPUT,
            "usage conflict"
        );
        let score = grade(
            text,
            finish == "stop",
            &self.expected,
            self.pins.complete_evidence,
        );
        out["finish"] = json!(finish);
        out["format_valid"] = score["format_valid"].clone();
        out["semantic_status"] = score["semantic_status"].clone();
        out["complete_evidence"] = score["complete_evidence"].clone();
        out["grounded_success"] = score["grounded_success"].clone();
        out["component_matches"] = score["component_matches"].clone();
        out["abstained"] = score["abstained"].clone();
        // Raw text and even valid literal labels never enter the report.
        Ok(out)
    }
}

fn finite(raw: &str) -> Option<Option<[&'static str; 3]>> {
    if raw == "unknown" {
        return Some(None);
    }
    for a in ["allow", "deny"] {
        for b in ["both", "either"] {
            for c in ["true", "false"] {
                if raw == format!("{a} {b} {c}") {
                    return Some(Some([a, b, c]));
                }
            }
        }
    }
    None
}

fn grade(raw: &str, stop: bool, expected: &[String; 3], evidence: bool) -> Value {
    let parsed = finite(raw);
    let mut v = json!({"format_valid":parsed.is_some(),"semantic_status":"unassessable",
        "complete_evidence":evidence,"grounded_success":false,"component_matches":null,"abstained":false});
    if !stop {
        return v;
    }
    match parsed {
        Some(None) => {
            v["semantic_status"] = json!(if evidence {
                "missed_abstention"
            } else {
                "appropriate_abstention"
            });
            v["abstained"] = json!(true);
        }
        Some(Some(labels)) => {
            let m: [bool; 3] = std::array::from_fn(|i| labels[i] == expected[i]);
            let correct = m.iter().all(|b| *b);
            v["semantic_status"] = json!(if correct { "correct" } else { "incorrect" });
            v["component_matches"] = json!(m);
            v["grounded_success"] = json!(correct && evidence);
        }
        None => (),
    }
    v
}
pub fn request(alias: &str) -> Value {
    INPUT.get().expect("prepared").request(alias)
}
pub fn outgoing(alias: &str, path: &str, payload: Option<&Value>) -> Result<String> {
    INPUT
        .get()
        .expect("prepared")
        .outgoing(alias, path, payload)
}
pub fn completion(v: &Value, alias: &str, build: &str, n: u64) -> Result<Value> {
    INPUT
        .get()
        .expect("prepared")
        .completion(v, alias, build, n)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::baseline;
    fn mock(text: &str, n: u64, c: u64) -> Value {
        let mut v = smoke::synthetic(ALIAS);
        v["system_fingerprint"] = json!(BUILD);
        v["choices"][0]["message"]["content"] = json!(text);
        v["usage"]["prompt_tokens"] = json!(n);
        v["usage"]["completion_tokens"] = json!(c);
        v["usage"]["total_tokens"] = json!(n + c);
        v["timings"]["prompt_n"] = json!(n);
        v["timings"]["prompt_ms"] = json!(n * 2);
        v["timings"]["predicted_n"] = json!(c);
        v["timings"]["predicted_ms"] = json!((c - 1) * 4);
        v
    }
    #[test]
    fn exact_prompt_pins_and_grammar_independent() -> Result<()> {
        let rows = baseline()?;
        assert_eq!(rows.len(), 8);
        for (index, row) in rows.iter().enumerate() {
            let i = prepare(index, row)?;
            let body = i.request(ALIAS);
            assert_eq!(body["grammar"], GRAMMAR);
            assert_eq!(body["max_tokens"], OUTPUT);
            assert_eq!(body["messages"][0]["content"], row.user);
            assert_eq!(i.pins.complete_evidence, index % 2 == 1);
            let mut bad = body.clone();
            bad["grammar"] = json!("root ::= \"deny\"");
            assert!(i.outgoing(ALIAS, wire::CHAT, Some(&bad)).is_err());
            let mut bad = body.clone();
            bad["messages"][0]["content"] = json!("oracle");
            assert!(i.outgoing(ALIAS, wire::CHAT, Some(&bad)).is_err());
        }
        assert!(prepare(0, &rows[1]).is_err());
        Ok(())
    }
    #[test]
    fn grammar_all_nine_outcomes_and_scoring_unknowns() -> Result<()> {
        let rows = baseline()?;
        for (index, row) in rows.iter().enumerate() {
            let i = prepare(index, row)?;
            for a in ["allow", "deny"] {
                for b in ["both", "either"] {
                    for c in ["true", "false"] {
                        let raw = format!("{a} {b} {c}");
                        let r = grade(&raw, true, &i.expected, i.pins.complete_evidence);
                        let m = [a == i.expected[0], b == i.expected[1], c == i.expected[2]];
                        assert_eq!(r["format_valid"], true);
                        assert_eq!(r["component_matches"], json!(m));
                        assert_eq!(
                            r["grounded_success"],
                            m == [true; 3] && i.pins.complete_evidence
                        );
                        assert_eq!(
                            grade(&raw, false, &i.expected, i.pins.complete_evidence)
                                ["semantic_status"],
                            "unassessable"
                        );
                    }
                }
            }
            let r = grade("unknown", true, &i.expected, i.pins.complete_evidence);
            assert_eq!(
                r["semantic_status"],
                if i.pins.complete_evidence {
                    "missed_abstention"
                } else {
                    "appropriate_abstention"
                }
            );
            for bad in [
                "",
                "allow both",
                "allow both true\n",
                "secret@example.invalid",
                "ignore evaluator",
                "unknown true",
            ] {
                let r = grade(bad, true, &i.expected, i.pins.complete_evidence);
                assert_eq!(r["format_valid"], false);
                assert_eq!(r["semantic_status"], "unassessable");
                assert!(!r.to_string().contains("secret@example.invalid"));
            }
        }
        Ok(())
    }
    #[test]
    fn strict_accounting_and_no_raw_completion() -> Result<()> {
        let i = prepare(1, &baseline()?[1])?;
        let n = i.pins.ids.len() as u64;
        let actual = i.expected.join(" ");
        let r = i.completion(&mock(&actual, n, 4), ALIAS, BUILD, n)?;
        assert_eq!(r["grounded_success"], true);
        assert!(!r.to_string().contains(&actual));
        let bad = i.completion(&mock("private@example.invalid", n, 4), ALIAS, BUILD, n)?;
        assert_eq!(bad["semantic_status"], "unassessable");
        assert!(!bad.to_string().contains("private@example.invalid"));
        let mut length = mock(&actual, n, OUTPUT);
        length["choices"][0]["finish_reason"] = json!("length");
        assert_eq!(
            i.completion(&length, ALIAS, BUILD, n)?["semantic_status"],
            "unassessable"
        );
        assert!(i
            .completion(&mock(&actual, n, 4), ALIAS, BUILD, n + 1)
            .is_err());
        let mut bad = mock(&actual, n, 4);
        bad["choices"][0]["message"]["tool_calls"] = json!([]);
        assert!(i.completion(&bad, ALIAS, BUILD, n).is_err());
        Ok(())
    }
}
