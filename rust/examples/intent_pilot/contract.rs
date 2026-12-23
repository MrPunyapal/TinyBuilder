//! Frozen one-attempt Laravel intent qualification. No model-proposed PHP is executed.
use super::{smoke, wire};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
pub use smoke::{decode, interruptible, synthetic, CONTEXT, LIMIT};
use std::sync::OnceLock;
pub const CHAT_LIMIT: usize = 16384;
pub const PREFLIGHT_LIMIT: usize = 16384;
pub const OUTPUT: u64 = 1024;
pub const BUILD: &str = "b1-03813c5";
pub const TEMPLATE: &str = "55b2f4a26ac9ee719330a61a0c39d9e538b0e9322212f048326318cff4f8674a";
pub const PROMPT: &str = "3ad411babf5568f8a328251e0e6ab78ffc05c5f69d3101b983e98578f9fef485";
const REQUEST_SHA: &str = "007addbd353c696f9483184a8f4bd1ff7ac6c6f2c99e9d4d0b3118aaa38cc9ba";
const IDS_SHA: &str = "ba18846c172f3752d57d64fbd6cf20eace15c6fe092a2ee0ba8415f17c63f3e2";
const MIGRATION: &str = "2026_12_23_180007";
const REQ: &str =
    include_str!("../../../docs/research/evidence/tool-first-laravel-intent/request.json");
const PILOT: &str =
    include_str!("../../../docs/research/evidence/tool-first-laravel-intent/pilot.json");
const IDS: &str = include_str!("ids.json");
pub static INPUT: OnceLock<Input> = OnceLock::new();
pub static PROPOSAL: OnceLock<String> = OnceLock::new();
fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
pub struct Input {
    pub ids: Vec<u32>,
    request: Value,
    rendered: String,
}
pub fn reserve(n: u64) -> Result<()> {
    ensure!(
        (1..=CONTEXT - OUTPUT).contains(&n),
        "prompt plus completion budget"
    );
    Ok(())
}
pub fn prepare() -> Result<Input> {
    let request = REQ.replace("\r\n", "\n");
    let ids_raw = IDS.replace("\r\n", "\n");
    ensure!(
        digest(&request) == REQUEST_SHA && digest(&ids_raw) == IDS_SHA,
        "frozen file identity"
    );
    let request = decode(request.as_bytes())?;
    let p = decode(PILOT.as_bytes())?;
    let m = request["messages"].as_array().context("messages")?;
    ensure!(
        m.len() == 2
            && m[0]["role"] == "system"
            && m[1]["role"] == "user"
            && m[1]["content"] == p["prompt"]
            && p["migration"] == MIGRATION,
        "roles"
    );
    ensure!(
        request["max_tokens"] == OUTPUT
            && request["temperature"] == 0.0
            && request["stream"] == false
            && request["grammar"].is_string()
            && request.as_object().unwrap().len() == 5,
        "bounded request"
    );
    let mut rendered = String::new();
    for x in m {
        let r = x["role"].as_str().context("role")?;
        let c = x["content"].as_str().context("content")?;
        ensure!(*x == json!({"role":r,"content":c}), "message shape");
        rendered.push_str(&format!("<|im_start|>{r}\n{c}<|im_end|>\n"));
    }
    rendered.push_str("<|im_start|>assistant\n");
    ensure!(digest(&rendered) == PROMPT, "rendered identity");
    let ids: Vec<u32> = serde_json::from_str(&ids_raw)?;
    ensure!(ids.len() == 404, "count pin");
    reserve(ids.len() as u64)?;
    Ok(Input {
        ids,
        request,
        rendered,
    })
}
impl Input {
    fn request(&self, alias: &str) -> Value {
        let mut v = self.request.clone();
        v["model"] = json!(alias);
        v["seed"] = json!(1);
        v
    }
    fn outgoing(&self, alias: &str, path: &str, p: Option<&Value>) -> Result<String> {
        let body = wire::request_body(path, p)?;
        match (path, p) {
            ("/health" | "/props" | "/v1/models", None) => (),
            ("/tokenize", Some(v)) => ensure!(
                *v == json!({"content":self.rendered,"add_special":true,"parse_special":true}),
                "tokenize pin"
            ),
            (wire::CHAT | wire::COUNT | "/apply-template", Some(v)) => ensure!(
                alias
                    .strip_prefix("tinybuilder-")
                    .is_some_and(|a| a.len() == 24 && a.bytes().all(|b| b.is_ascii_alphanumeric()))
                    && *v == self.request(alias),
                "chat request pin"
            ),
            _ => anyhow::bail!("outgoing request"),
        }
        Ok(body)
    }
    fn completion(
        &self,
        v: &Value,
        alias: &str,
        build: &str,
        n: u64,
    ) -> Result<(Value, Option<String>)> {
        ensure!(build == BUILD && n == self.ids.len() as u64, "identity");
        smoke::identity(v, alias, build)?;
        let mut out = smoke::accounting(v, n, OUTPUT)?;
        let ch = &v["choices"][0];
        let text = ch["message"]["content"].as_str().context("choice")?;
        let finish = ch["finish_reason"].as_str().unwrap_or("");
        ensure!(
            matches!(finish, "stop" | "length")
                && text.len() <= 8192
                && v["choices"]
                    == json!([{"index":0,"finish_reason":finish,"message":{"role":"assistant","content":text}}]),
            "choice"
        );
        ensure!(
            finish != "length" || v["usage"]["completion_tokens"] == OUTPUT,
            "usage conflict"
        );
        let (status, proposal) = if finish == "length" {
            ("truncated", None)
        } else if decode(text.as_bytes()).ok() == Some(json!({"unsupported":true})) {
            ("abstained", None)
        } else {
            match tinybuilder::laravel_builder::validate_intent_completion(
                &serde_json::to_vec(v)?,
                MIGRATION,
            ) {
                Ok(spec) => ("admitted_inert", Some(serde_json::to_string(&spec)?)),
                Err(_) => ("rejected", None),
            }
        };
        out["finish"] = json!(finish);
        out["proposal_status"] = json!(status);
        out["proposal_sha256"] = json!(proposal.as_ref().map(|p| digest(p)));
        out["proposal_bytes"] = json!(proposal.as_ref().map(String::len));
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
    let (out, p) = INPUT
        .get()
        .context("prepared")?
        .completion(v, alias, build, n)?;
    if let Some(p) = p {
        PROPOSAL
            .set(p)
            .map_err(|_| anyhow::anyhow!("already selected"))?;
    }
    Ok(out)
}
pub fn grade(spec: &str) -> Result<Value> {
    let mut v = decode(spec.as_bytes())?;
    let mut expected = decode(PILOT.as_bytes())?["expected"].clone();
    let fields = |x: &mut Value| -> Result<()> {
        x["fields"]
            .as_array_mut()
            .context("fields")?
            .sort_by_key(|f| f["name"].as_str().unwrap_or("").to_owned());
        Ok(())
    };
    fields(&mut v)?;
    fields(&mut expected)?;
    let identity = ["schema", "model", "table", "slug", "migration", "web_ui"]
        .iter()
        .all(|k| v[*k] == expected[*k]);
    let actual = v["fields"].as_array().context("fields")?;
    let required = expected["fields"].as_array().context("fields")?;
    let exact_fields = required.iter().filter(|f| actual.contains(f)).count();
    Ok(
        json!({"identity_exact":identity,"required_fields_exact":exact_fields,"required_fields":required.len(),"actual_fields":actual.len(),"exact":v==expected}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_request_and_token_budget() {
        let i = prepare().unwrap();
        assert_eq!(i.ids.len(), 404);
        let a = "tinybuilder-AAAAAAAAAAAAAAAAAAAAAAAA";
        let r = i.request(a);
        assert!(i.outgoing(a, wire::CHAT, Some(&r)).is_ok());
        assert!(i.outgoing(a, "/other", Some(&r)).is_err());
        let mut bad = r.clone();
        bad["max_tokens"] = json!(1025);
        assert!(i.outgoing(a, wire::CHAT, Some(&bad)).is_err());
        assert!(reserve(3073).is_err());
    }
    #[test]
    fn oracle_grades_fields_independently() {
        let p = decode(PILOT.as_bytes()).unwrap();
        let mut s = p["expected"].clone();
        assert_eq!(grade(&s.to_string()).unwrap()["exact"], true);
        s["fields"][0]["max_length"] = json!(71);
        let g = grade(&s.to_string()).unwrap();
        assert_eq!(g["exact"], false);
        assert_eq!(g["required_fields_exact"], 3);
    }
}
