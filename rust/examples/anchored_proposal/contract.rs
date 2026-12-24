//! Strict, proposal-only contract. No candidate application, code execution, or grading.
use super::{digest, smoke, wire};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::OnceLock;

pub const CHAT_LIMIT: usize = 16384;
pub const PREFLIGHT_LIMIT: usize = 16384;
pub const TEMPLATE: &str = "55b2f4a26ac9ee719330a61a0c39d9e538b0e9322212f048326318cff4f8674a";
pub const BUILD: &str = "b1-03813c5";
pub const OUTPUT: u64 = 256;
const ALIAS: &str = "tinybuilder-AAAAAAAAAAAAAAAAAAAAAAAA";
const EXACT_GRAMMAR_SHA: &str = "d976dbfc1260a62ad150378dda04569b5859d58a16128fdceafea0653e010e39";
const ANCHOR_GRAMMAR_SHA: &str = "90427247725aacf00fce2f0a7ac56e88ea96ab04c73363cb7ff50eae3356f44c";
const PINS_SHA: &str = "1f23b2e2dc7c194f83483c48a1be13029bec0f94404d44f82ca3fa6626b4cfac";
#[allow(unused_imports)]
pub use smoke::{decode, interruptible, synthetic, CONTEXT, LIMIT};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub task: String,
    pub arm: String,
    preview_request: Value,
    preview_sha256: String,
    pub rendered_sha256: String,
    pub ids: Vec<u32>,
    ids_sha256: String,
    grammar: String,
    grammar_sha256: String,
    chat: (usize, String),
    tokenize: (usize, String),
    source_bytes: usize,
    anchors: usize,
}
#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Source {
    path: String,
    editable: bool,
    source: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    files: Vec<Source>,
    task: String,
}
#[derive(Clone, Debug)]
struct Anchor {
    id: usize,
    path: String,
    old: String,
    line: usize,
}
#[derive(Serialize)]
struct Proposal {
    path: String,
    old: String,
    new: String,
}
pub struct Input {
    pub pins: Pin,
    allowed: Vec<Anchor>,
}
pub static INPUT: OnceLock<Input> = OnceLock::new();
// Only a mechanically admitted normalized proposal can be placed here. No raw
// server text or invalid/truncated output is kept; persistence belongs to live gate.
pub static PROPOSAL: OnceLock<String> = OnceLock::new();
pub fn reserve(n: u64) -> Result<()> {
    ensure!((1..=CONTEXT - OUTPUT).contains(&n), "prompt budget");
    Ok(())
}
pub fn pins() -> Result<Vec<Pin>> {
    let raw = include_str!("pins.json");
    ensure!(digest(raw) == PINS_SHA, "frozen pins");
    let rows: Vec<Pin> = serde_json::from_value(decode_array(raw.as_bytes())?)?;
    ensure!(rows.len() == 8, "eight rows");
    Ok(rows)
}
// The pinned local array is hash-bound; each object uses derived deny-unknown
// fields, while strict decoded server JSON always uses smoke::decode.
fn decode_array(bytes: &[u8]) -> Result<Value> {
    ensure!(bytes.len() <= 512 * 1024, "pins limit");
    let array: Value = serde_json::from_slice(bytes)?;
    ensure!(array.is_array(), "expected pins array");
    Ok(array)
}
fn render(request: &Value) -> Result<String> {
    let m = request["messages"].as_array().context("messages")?;
    ensure!(
        m.len() == 2 && m[0]["role"] == "system" && m[1]["role"] == "user",
        "roles"
    );
    let mut out = String::new();
    for x in m {
        let role = x["role"].as_str().context("role")?;
        let content = x["content"].as_str().context("content")?;
        ensure!(
            *x == json!({"role":role,"content":content}),
            "message fields"
        );
        out.push_str(&format!("<|im_start|>{role}\n{content}<|im_end|>\n"));
    }
    out.push_str("<|im_start|>assistant\n");
    Ok(out)
}
fn body_eol(s: &str) -> (&str, &str) {
    if let Some(x) = s.strip_suffix("\r\n") {
        (x, "\r\n")
    } else if let Some(x) = s.strip_suffix('\n') {
        (x, "\n")
    } else {
        (s, "")
    }
}
fn unique(s: &str, n: &str) -> bool {
    let Some(i) = s.find(n) else {
        return false;
    };
    let Some(c) = s[i..].chars().next() else {
        return false;
    };
    !s[i + c.len_utf8()..].contains(n)
}
fn data(p: &Pin) -> Result<Data> {
    let s = p.preview_request["messages"][1]["content"]
        .as_str()
        .context("source data")?;
    Ok(serde_json::from_value(decode(s.as_bytes())?)?)
}
fn anchors(data: &Data) -> Result<Vec<Anchor>> {
    ensure!(!data.task.is_empty() && data.files.len() == 3, "evidence");
    ensure!(
        data.files.iter().filter(|f| f.editable).count() == 1,
        "scope"
    );
    ensure!(
        data.files.windows(2).all(|w| w[0].path < w[1].path),
        "path order"
    );
    let mut out = Vec::new();
    for f in &data.files {
        if !f.editable {
            continue;
        }
        for (i, old) in f.source.split_inclusive('\n').enumerate() {
            let (body, _) = body_eol(old);
            if body.trim().is_empty()
                || body.len() > 512
                || body.contains(['\r', '\0'])
                || !unique(&f.source, old)
            {
                continue;
            }
            ensure!(out.len() < 128, "anchor count");
            out.push(Anchor {
                id: out.len() + 1,
                path: f.path.clone(),
                old: old.into(),
                line: i + 1,
            });
        }
    }
    Ok(out)
}
fn verify_pair(exact: &Pin, compact: &Pin) -> Result<Vec<Anchor>> {
    ensure!(
        exact.task == compact.task && exact.arm == "exact" && compact.arm == "anchor-compact",
        "pair"
    );
    let d = data(exact)?;
    let c = data(compact)?;
    ensure!(
        d.task == c.task && d.files.len() == c.files.len(),
        "task/evidence"
    );
    let allowed = anchors(&d)?;
    ensure!(
        allowed.len() == exact.anchors && allowed.len() == compact.anchors,
        "anchor inventory"
    );
    let size = d.files.iter().map(|x| x.source.len()).sum::<usize>();
    ensure!(
        size == exact.source_bytes && size == compact.source_bytes && size <= 8192,
        "source byte cap"
    );
    for (a, b) in d.files.iter().zip(&c.files) {
        ensure!(a.path == b.path && a.editable == b.editable, "scope drift");
        if !a.editable {
            ensure!(a == b, "read-only drift");
            continue;
        }
        let mut text = String::new();
        for (i, line) in a.source.split_inclusive('\n').enumerate() {
            let id = allowed
                .iter()
                .find(|r| r.path == a.path && r.line == i + 1)
                .map(|r| r.id)
                .unwrap_or(0);
            text.push_str(&format!("[{id}] {line}"));
        }
        ensure!(text == b.source, "compact source drift");
    }
    Ok(allowed)
}
pub fn prepare(index: usize, rows: &[Pin]) -> Result<Input> {
    ensure!(rows.len() == 8 && index < 8, "row");
    let p = rows[index].clone();
    ensure!(p.task == ["I", "J", "K", "L"][index / 2], "task order");
    let allowed = verify_pair(&rows[index / 2 * 2], &rows[index / 2 * 2 + 1])?;
    let rendered = render(&p.preview_request)?;
    ensure!(
        p.preview_request
            == json!({"messages":p.preview_request["messages"],"temperature":0.0,"stream":false,"max_tokens":OUTPUT})
            && digest(&p.preview_request.to_string()) == p.preview_sha256
            && digest(&rendered) == p.rendered_sha256
            && digest(&serde_json::to_string(&p.ids)?) == p.ids_sha256
            && digest(&p.grammar) == p.grammar_sha256
            && p.grammar_sha256
                == if p.arm == "exact" {
                    EXACT_GRAMMAR_SHA
                } else {
                    ANCHOR_GRAMMAR_SHA
                },
        "pin drift"
    );
    reserve(p.ids.len() as u64)?;
    let input = Input { pins: p, allowed };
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
fn fields(v: &Value, keys: &[&str]) -> bool {
    v.as_object()
        .is_some_and(|m| m.len() == keys.len() && keys.iter().all(|k| m.contains_key(*k)))
}
impl Input {
    fn request(&self, alias: &str) -> Value {
        let mut r = self.pins.preview_request.clone();
        r["model"] = json!(alias);
        r["seed"] = json!(1);
        r["grammar"] = json!(self.pins.grammar);
        r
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
    fn parse(&self, raw: &str) -> Result<Option<String>> {
        ensure!(raw.len() <= 4096, "response limit");
        let v = decode(raw.as_bytes())?;
        let (a, new) = if self.pins.arm == "exact" {
            ensure!(fields(&v, &["path", "old", "new"]), "fields");
            let path = v["path"].as_str().context("path")?;
            let old = v["old"].as_str().context("old")?;
            let new = v["new"].as_str().context("new")?;
            if path.is_empty() && old.is_empty() && new.is_empty() {
                return Ok(None);
            }
            (
                self.allowed
                    .iter()
                    .find(|a| a.path == path && a.old == old)
                    .context("exact anchor")?,
                new,
            )
        } else {
            ensure!(fields(&v, &["anchor", "new"]), "fields");
            let id = v["anchor"].as_u64().context("ID")?;
            let new = v["new"].as_str().context("new")?;
            if id == 0 && new.is_empty() {
                return Ok(None);
            }
            (
                self.allowed
                    .iter()
                    .find(|a| a.id as u64 == id)
                    .context("anchor ID")?,
                new,
            )
        };
        let (old, eol) = body_eol(&a.old);
        ensure!(
            new.len() <= 512 && !new.contains(['\r', '\n', '\0']) && new != old,
            "replacement"
        );
        let p = serde_json::to_string(&Proposal {
            path: a.path.clone(),
            old: a.old.clone(),
            new: format!("{new}{eol}"),
        })?;
        ensure!(p.len() <= 4096, "normalized proposal");
        Ok(Some(p))
    }
    fn completion(
        &self,
        v: &Value,
        alias: &str,
        build: &str,
        n: u64,
    ) -> Result<(Value, Option<String>)> {
        ensure!(
            build == BUILD && n == self.pins.ids.len() as u64,
            "identity"
        );
        smoke::identity(v, alias, build)?;
        let mut out = smoke::accounting(v, n, OUTPUT)?;
        let ch = &v["choices"][0];
        let raw = ch["message"]["content"].as_str().context("choice")?;
        let finish = ch["finish_reason"].as_str().unwrap_or("");
        ensure!(
            matches!(finish, "stop" | "length")
                && raw.len() <= 4096
                && v["choices"]
                    == json!([{"index":0,"finish_reason":finish,"message":{"role":"assistant","content":raw}}]),
            "choice"
        );
        ensure!(
            finish != "length" || v["usage"]["completion_tokens"] == OUTPUT,
            "usage conflict"
        );
        let (status, proposal) = if finish == "length" {
            ("truncated", None)
        } else {
            match self.parse(raw) {
                Ok(Some(p)) => ("admitted_inert", Some(p)),
                Ok(None) => ("abstained", None),
                Err(_) => ("rejected", None),
            }
        };
        out["finish"] = json!(finish);
        out["proposal_status"] = json!(status);
        out["proposal_sha256"] = json!(proposal.as_ref().map(|p| digest(p)));
        out["proposal_bytes"] = json!(proposal.as_ref().map(|p| p.len()));
        out["semantic_status"] = json!("not_assessed");
        Ok((out, proposal))
    }
}
pub fn request(alias: &str) -> Value {
    INPUT.get().expect("prepared").request(alias)
}
pub fn outgoing(alias: &str, path: &str, p: Option<&Value>) -> Result<String> {
    INPUT.get().context("prepared")?.outgoing(alias, path, p)
}
pub fn completion(v: &Value, alias: &str, build: &str, n: u64) -> Result<Value> {
    let (out, proposal) = INPUT
        .get()
        .context("prepared")?
        .completion(v, alias, build, n)?;
    if let Some(p) = proposal {
        PROPOSAL
            .set(p)
            .map_err(|_| anyhow::anyhow!("already selected"))?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mock(raw: &str, n: u64, c: u64) -> Value {
        let mut v = smoke::synthetic(ALIAS);
        v["system_fingerprint"] = json!(BUILD);
        v["choices"][0]["message"]["content"] = json!(raw);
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
    fn pins_exact_and_all_evidence_equal() -> Result<()> {
        let rows = pins()?;
        for i in 0..rows.len() {
            let t = prepare(i, &rows)?;
            let req = t.request(ALIAS);
            assert_eq!(req["max_tokens"], 256);
            let mut bad = req.clone();
            bad["grammar"] = json!("bad");
            assert!(t.outgoing(ALIAS, wire::CHAT, Some(&bad)).is_err());
            let mut bad = req.clone();
            bad["messages"][1]["content"] = json!("oracle");
            assert!(t.outgoing(ALIAS, wire::COUNT, Some(&bad)).is_err());
        }
        let mut bad = rows.clone();
        bad.swap(0, 2);
        assert!(prepare(0, &bad).is_err());
        Ok(())
    }
    #[test]
    fn same_normalized_proposal_across_arms_and_no_raw_metrics() -> Result<()> {
        let rows = pins()?;
        for i in (0..8).step_by(2) {
            let a = prepare(i, &rows)?;
            let b = prepare(i + 1, &rows)?;
            let x = &a.allowed[0];
            let marker = "INERT_TEST_MARKER";
            let l = json!({"path":x.path,"old":x.old,"new":marker}).to_string();
            let r = json!({"anchor":x.id,"new":marker}).to_string();
            let pa = a.parse(&l)?.unwrap();
            let pb = b.parse(&r)?.unwrap();
            assert_eq!(pa, pb);
            let parsed = decode(pa.as_bytes())?;
            assert_eq!(parsed["path"], x.path);
            assert_eq!(parsed["new"], format!("{marker}{}", body_eol(&x.old).1));
            for (t, raw) in [(&a, &l), (&b, &r)] {
                let (m, p) = t.completion(
                    &mock(raw, t.pins.ids.len() as u64, 10),
                    ALIAS,
                    BUILD,
                    t.pins.ids.len() as u64,
                )?;
                assert_eq!(m["proposal_status"], "admitted_inert");
                assert_eq!(m["semantic_status"], "not_assessed");
                assert_eq!(m["proposal_sha256"], digest(p.as_ref().unwrap()));
                assert!(!m.to_string().contains(marker));
            }
        }
        Ok(())
    }
    #[test]
    fn rejected_abstained_truncated_and_wrong_wire_identity_never_retain() -> Result<()> {
        let rows = pins()?;
        let a = prepare(0, &rows)?;
        let b = prepare(1, &rows)?;
        for raw in [
            "[]",
            r#"{"anchor":1,"anchor":2,"new":"x"}"#,
            r#"{"anchor":999,"new":"x"}"#,
            r#"{"anchor":1,"new":"x\nx"}"#,
            r#"{"anchor":1,"new":"\u0000"}"#,
            r#"{"anchor":0,"new":"x"}"#,
            r#"{"anchor":1,"new":"x","tool":"x"}"#,
        ] {
            let (m, p) = b.completion(
                &mock(raw, b.pins.ids.len() as u64, 10),
                ALIAS,
                BUILD,
                b.pins.ids.len() as u64,
            )?;
            assert_eq!(m["proposal_status"], "rejected");
            assert!(p.is_none());
        }
        assert!(a
            .parse(r#"{"path":"app/Models/Account.php","old":"x","new":"x"}"#)
            .is_err());
        for (t, s) in [
            (&a, r#"{"path":"","old":"","new":""}"#),
            (&b, r#"{"anchor":0,"new":""}"#),
        ] {
            assert!(t.parse(s)?.is_none());
            let (m, p) = t.completion(
                &mock(s, t.pins.ids.len() as u64, 10),
                ALIAS,
                BUILD,
                t.pins.ids.len() as u64,
            )?;
            assert_eq!(m["proposal_status"], "abstained");
            assert!(p.is_none());
        }
        let mut v = mock("PRIVATE_MARKER", b.pins.ids.len() as u64, OUTPUT);
        v["choices"][0]["finish_reason"] = json!("length");
        let (m, p) = b.completion(&v, ALIAS, BUILD, b.pins.ids.len() as u64)?;
        assert_eq!(m["proposal_status"], "truncated");
        assert!(p.is_none());
        assert!(!m.to_string().contains("PRIVATE_MARKER"));
        assert!(b
            .completion(&v, ALIAS, BUILD, b.pins.ids.len() as u64 + 1)
            .is_err());
        v["choices"][0]["message"]["tool_calls"] = json!([]);
        assert!(b
            .completion(&v, ALIAS, BUILD, b.pins.ids.len() as u64)
            .is_err());
        Ok(())
    }
}
