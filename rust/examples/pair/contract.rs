use super::{
    classify, digest,
    reference::{Reference, ROWS},
    smoke, wire, Row, FILES, QUESTIONS,
};
use anyhow::{ensure, Result};
use serde_json::{json, Value};
#[allow(unused_imports)]
pub use smoke::{decode, interruptible, synthetic, CONTEXT, LIMIT};
use std::sync::OnceLock;
pub const CHAT_LIMIT: usize = 1767;
pub const TEMPLATE: &str = "55b2f4a26ac9ee719330a61a0c39d9e538b0e9322212f048326318cff4f8674a";
pub const BUILD: &str = "b1-03813c5";
const ALIAS: &str = "tinybuilder-AAAAAAAAAAAAAAAAAAAAAAAA";
const OUTPUT: u64 = 192;
pub struct Input {
    pub pins: &'static Reference,
    user: String,
}
pub static INPUT: OnceLock<Input> = OnceLock::new();
pub fn reserve(n: u64) -> Result<()> {
    ensure!((1..=CONTEXT - OUTPUT).contains(&n), "prompt budget");
    Ok(())
}
pub fn prepare(index: usize, row: &Row) -> Result<Input> {
    let pins = ROWS.get(index).ok_or_else(|| anyhow::anyhow!("case"))?;
    let rendered=format!("<|im_start|>system\nYou are Qwen, created by Alibaba Cloud. You are a helpful assistant.<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n",row.user);
    ensure!(
        digest(&rendered) == pins.prompt
            && digest(&serde_json::to_string(pins.ids)?) == pins.ids_hash,
        "input drift"
    );
    reserve(pins.ids.len() as u64)?;
    let input = Input {
        pins,
        user: row.user.clone(),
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
        v
    }
    fn outgoing(&self, alias: &str, path: &str, payload: Option<&Value>) -> Result<String> {
        let body = wire::request_body(path, payload)?;
        match (path, payload) {
            ("/health" | "/props" | "/v1/models", None) => (),
            ("/tokenize", Some(_)) => ensure!(
                (body.len(), digest(&body).as_str()) == self.pins.tokenize,
                "request limit"
            ),
            (wire::CHAT | wire::COUNT | "/apply-template", Some(chat)) => {
                ensure!(
                    alias.strip_prefix("tinybuilder-").is_some_and(
                        |s| s.len() == 24 && s.bytes().all(|b| b.is_ascii_alphanumeric())
                    ) && chat["model"] == alias,
                    "model alias"
                );
                let mut normalized = chat.clone();
                normalized["model"] = json!(ALIAS);
                ensure!(
                    (body.len(), digest(&normalized.to_string()).as_str()) == self.pins.chat,
                    "request limit"
                );
            }
            _ => anyhow::bail!("request limit"),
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
        let choice = &v["choices"][0];
        let text = choice["message"]["content"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("unexpected choice"))?;
        let finish = choice["finish_reason"].as_str().unwrap_or("");
        ensure!(
            matches!(finish, "stop" | "length")
                && text.len() <= 1024
                && v["choices"]
                    == json!([{"index":0,"finish_reason":finish,"message":{"role":"assistant","content":text}}]),
            "unexpected choice"
        );
        ensure!(
            finish != "length" || v["usage"]["completion_tokens"] == OUTPUT,
            "usage conflict"
        );
        out["finish"] = json!(finish);
        let status = classify(text, &self.user).unwrap_or("malformed");
        out["format_valid"] = json!(status != "malformed");
        out["evidence"] = json!(match status {
            "matched" => "literal_match",
            "unverified" => "unverified",
            _ => "not_applicable",
        });
        out["abstained"] = json!(status == "abstained");
        out["screened"] = json!(safe(text));
        if out["screened"] == true {
            out["review"] = json!(text);
        }
        Ok(out)
    }
}

// Positive vocabulary gate, never included in prompts. Discard unknown text.
fn safe(s: &str) -> bool {
    const COMMON:&str="a an and answer are as at be because both but by can cannot case check checks condition configured data default denied different do does each equal equals evidence exceeds false field first from get goes greater has have if in into is it its job jobs less limit locked maps match matches matching may means must no non not of on only or otherwise over permission policy prevents queue queued reason requires result returns same second selected should since so than that the their then there these this through to true under unknown unless up use used uses using value was when while will with would yes allows allowed allow access based being belongs blocked deny due even exactly fails found given greater handles has identical information insufficient makes missing more needs open passes provided refund refunded set source still strict strictly success succeeds team threshold unable user via view viewed visible which without";
    if s.is_empty()
        || s.len() > 1024
        || !s
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" _.,:;?!'\"{}[]()$=><|-&".contains(&b))
        || ["..", "$(", "<|", "|>", "--", ";;"]
            .iter()
            .any(|p| s.contains(p))
    {
        return false;
    }
    let split = |c: char| !c.is_ascii_alphanumeric() && c != '_';
    let mut words = s.split(split).filter(|w| !w.is_empty()).peekable();
    words.peek().is_some()
        && words.all(|w| {
            if w.bytes().any(|b| b.is_ascii_digit()) {
                return matches!(w, "500" | "501" | "1" | "0");
            }
            COMMON.split_whitespace().any(|x| x.eq_ignore_ascii_case(w))
                || FILES
                    .iter()
                    .map(|(_, t)| *t)
                    .chain(QUESTIONS)
                    .any(|t| t.split(split).any(|x| x.eq_ignore_ascii_case(w)))
        })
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
    #[test]
    fn wire_dispatch_uses_only_the_selected_row() -> Result<()> {
        let rows = baseline()?;
        assert!(INPUT.set(prepare(3, &rows[3])?).is_ok());
        assert!(INPUT.set(prepare(0, &rows[0])?).is_err());
        let v = request(ALIAS);
        assert_eq!(v["messages"][0]["content"], rows[3].user);
        assert_eq!(outgoing(ALIAS, wire::CHAT, Some(&v))?.len(), 1485);
        assert!(outgoing(
            ALIAS,
            wire::CHAT,
            Some(&prepare(2, &rows[2])?.request(ALIAS))
        )
        .is_err());
        let reply = mock("view", 326, 2);
        assert_eq!(completion(&reply, ALIAS, BUILD, 326)?["review"], "view");
        assert!(completion(&reply, ALIAS, BUILD, 375).is_err());
        Ok(())
    }
    #[test]
    fn actual_endpoints_and_ordered_vectors() -> Result<()> {
        let mut rows = baseline()?;
        let alias = "tinybuilder-1234567890abcdefghijklmn";
        for (i, row) in rows.iter().enumerate() {
            let input = prepare(i, row)?;
            let body = input.request(alias);
            assert_eq!(body["max_tokens"], 192);
            assert_eq!(body["stream"], false);
            assert_eq!(body["messages"].as_array().unwrap().len(), 1);
            for path in ["/apply-template", wire::COUNT, wire::CHAT] {
                assert_eq!(
                    input.outgoing(alias, path, Some(&body))?.len(),
                    input.pins.chat.0
                );
                for (k, x) in [
                    ("seed", json!(2)),
                    ("max_tokens", json!(193)),
                    ("tools", json!([])),
                    ("model", json!(ALIAS)),
                ] {
                    let mut bad = body.clone();
                    bad[k] = x;
                    assert!(input.outgoing(alias, path, Some(&bad)).is_err());
                }
                let mut long = body.clone();
                long["messages"][0]["content"] = json!(format!("{} ", row.user));
                assert!(input.outgoing(alias, path, Some(&long)).is_err());
            }
            assert!(input.outgoing(alias, "/tokenize", Some(&body)).is_err());
            assert!(input.outgoing(alias, "/other", None).is_err());
            assert!(prepare(i ^ 1, row).is_err());
            let pins = input.pins;
            let mut ids = pins.ids.to_vec();
            let n = wire::check_ids(&json!({"tokens":ids}), pins.ids)?;
            wire::check_count(
                &json!({"object":"response.input_tokens","input_tokens":n}),
                n,
            )?;
            ids.swap(0, 1);
            assert!(wire::check_ids(&json!({"tokens":ids}), pins.ids).is_err());
            assert!(wire::check_ids(&json!({"tokens":ROWS[i^1].ids}), pins.ids).is_err());
            assert!(wire::check_count(
                &json!({"object":"response.input_tokens","input_tokens":n+1}),
                n
            )
            .is_err());
        }
        rows[0].user.push(' ');
        assert!(prepare(0, &rows[0]).is_err());
        assert!(reserve(3904).is_ok() && reserve(3905).is_err());
        Ok(())
    }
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
    #[cfg(windows)]
    pub(crate) fn withheld_completion(text: &str) -> Result<Value> {
        let input = prepare(0, &baseline()?[0])?;
        let n = input.pins.ids.len() as u64;
        let mut response = mock(text, n, OUTPUT);
        response["choices"][0]["finish_reason"] = json!("length");
        input.completion(&decode(&serde_json::to_vec(&response)?)?, ALIAS, BUILD, n)
    }

    #[test]
    fn transport_does_not_score_semantics() -> Result<()> {
        let input = prepare(0, &baseline()?[0])?;
        let n = input.pins.ids.len() as u64;
        let check =
            |v: &Value| input.completion(&decode(&serde_json::to_vec(v)?)?, ALIAS, BUILD, n);
        let text = r#"{"answer":"500 goes to reports","evidence":["$rows > 500"]}"#;
        let v = mock(text, n, 24);
        let result = check(&v)?;
        assert_eq!(result["review"], text);
        assert_eq!(result["evidence"], "literal_match");
        assert!(smoke::exact_completion(&v, ALIAS, BUILD, n, text).is_err());
        let malformed = check(&mock("500 goes to reports", n, 8))?;
        assert_eq!(malformed["format_valid"], false);
        assert_eq!(malformed["review"], "500 goes to reports");
        assert_eq!(
            check(&mock(r#"{"answer":"unknown","evidence":[]}"#, n, 10))?["abstained"],
            true
        );
        let mut cut = mock("500 rows", n, 192);
        cut["choices"][0]["finish_reason"] = json!("length");
        assert_eq!(check(&cut)?["finish"], "length");
        assert!(check(&mock(text, n, 193)).is_err());
        for field in [
            "id",
            "model",
            "usage",
            "timings",
            "system_fingerprint",
            "choices",
        ] {
            let mut bad = v.clone();
            bad[field] = Value::Null;
            assert!(check(&bad).is_err());
        }
        let mut bad = v.clone();
        bad["choices"][0]["finish_reason"] = json!("tool_calls");
        assert!(check(&bad).is_err());
        let mut bad = v.clone();
        bad["choices"][0]["message"]["tool_calls"] = json!([]);
        assert!(check(&bad).is_err());
        let mut bad = v.clone();
        bad["choices"]
            .as_array_mut()
            .unwrap()
            .push(v["choices"][0].clone());
        assert!(check(&bad).is_err());
        assert!(check(&mock(&"A".repeat(1025), n, 12)).is_err());
        for sensitive in [
            "The queue is configurable",
            "Bearer SECRET",
            "x@y.test",
            "C:\\Users\\owner",
            "127.0.0.1",
            "$($this)",
            "view\nrefund",
            "view\u{1b}",
            "admin\u{202e}",
            "run curl",
            "api_key",
            "tool_calls",
            "<|im_start|>",
            "unknown\\u0041",
        ] {
            let out = check(&mock(sensitive, n, 12))?;
            assert_eq!(out["screened"], false);
            assert!(out.get("review").is_none() && !out.to_string().contains(sensitive));
        }
        Ok(())
    }
}
