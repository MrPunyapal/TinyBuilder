//! Strict, non-streaming b12658 smoke response subset. No action decoding.
use anyhow::{ensure, Context, Result};
use serde::{
    de::{self, MapAccess, SeqAccess, Visitor},
    Deserialize, Deserializer,
};
use serde_json::{json, Map, Value};
use std::fmt;

pub const CHAT_LIMIT: usize = 256;
pub const CONTEXT: u64 = 4096;
pub const RESERVE: u64 = 16;
pub const LIMIT: usize = 2 * 1024 * 1024;

// Historical smoke and development cases keep their existing wire limits.
pub fn outgoing(_: &str, path: &str, payload: Option<&Value>) -> Result<String> {
    super::wire::request_body(path, payload)
}

pub fn request(alias: &str) -> Value {
    json!({"model":alias,"messages":[{"role":"user","content":"Reply with exactly OK."}],
        "stream":false,"max_tokens":RESERVE,"temperature":0.0,"seed":1})
}

// Deserialize structs via maps only. serde's default struct decoder also accepts tuples.
// Reject repeated decoded keys (including escaped spellings) before inserting a value.
struct Unique(Value);
impl<'de> Deserialize<'de> for Unique {
    fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Unique;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("unique JSON")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut m: M) -> Result<Unique, M::Error> {
                let mut out = Map::new();
                while let Some(key) = m.next_key::<String>()? {
                    if out.contains_key(&key) || out.len() >= 512 {
                        return Err(de::Error::custom("ambiguous map"));
                    }
                    out.insert(key, m.next_value::<Unique>()?.0);
                }
                Ok(Unique(Value::Object(out)))
            }
            fn visit_seq<S: SeqAccess<'de>>(self, mut s: S) -> Result<Unique, S::Error> {
                let mut out = Vec::new();
                while let Some(v) = s.next_element::<Unique>()? {
                    if out.len() >= 4096 {
                        return Err(de::Error::custom("oversize array"));
                    }
                    out.push(v.0);
                }
                Ok(Unique(Value::Array(out)))
            }
            fn visit_str<E>(self, s: &str) -> Result<Unique, E> {
                Ok(Unique(s.into()))
            }
            fn visit_bool<E>(self, b: bool) -> Result<Unique, E> {
                Ok(Unique(b.into()))
            }
            fn visit_u64<E>(self, n: u64) -> Result<Unique, E> {
                Ok(Unique(n.into()))
            }
            fn visit_i64<E>(self, n: i64) -> Result<Unique, E> {
                Ok(Unique(n.into()))
            }
            fn visit_f64<E>(self, n: f64) -> Result<Unique, E> {
                Ok(Unique(n.into()))
            }
            fn visit_unit<E>(self) -> Result<Unique, E> {
                Ok(Unique(Value::Null))
            }
        }
        d.deserialize_any(Read)
    }
}

pub fn interruptible(reader: impl std::io::Read) -> Result<Value> {
    let v = serde_json::from_reader::<_, Unique>(reader)
        .map_err(|_| anyhow::anyhow!("invalid JSON"))?
        .0;
    ensure!(v.is_object(), "expected object");
    Ok(v)
}

pub fn decode(bytes: &[u8]) -> Result<Value> {
    ensure!(bytes.len() <= LIMIT, "body limit");
    let v = serde_json::from_slice::<Unique>(bytes)
        .map_err(|_| anyhow::anyhow!("invalid JSON"))?
        .0;
    ensure!(v.is_object(), "expected object");
    Ok(v)
}

fn fields(v: &Value, names: &[&str]) -> Result<()> {
    ensure!(
        v.as_object()
            .is_some_and(|m| m.len() == names.len() && names.iter().all(|k| m.contains_key(*k))),
        "unexpected fields"
    );
    Ok(())
}
pub fn reserve(n: u64) -> Result<()> {
    ensure!((1..=CONTEXT - RESERVE).contains(&n), "prompt budget");
    Ok(())
}

fn rate(v: &Value, key: &str, expected: f64) -> Result<()> {
    let n = v[key]
        .as_f64()
        .ok_or_else(|| anyhow::anyhow!("timing type"))?;
    ensure!(
        expected.is_finite() && n >= 0.0 && (n - expected).abs() <= 1e-6 * expected.max(1.0),
        "timing conflict"
    );
    Ok(())
}

pub fn completion(v: &Value, alias: &str, build: &str, prompt: u64) -> Result<Value> {
    exact_completion(v, alias, build, prompt, "OK")
}

pub(super) fn exact_completion(
    v: &Value,
    alias: &str,
    build: &str,
    prompt: u64,
    expected: &str,
) -> Result<Value> {
    reserve(prompt)?;
    identity(v, alias, build)?;
    ensure!(
        v["choices"]
            == json!([{"index":0,"finish_reason":"stop",
        "message":{"role":"assistant","content":expected}}]),
        "unexpected choice"
    );
    accounting(v, prompt, RESERVE)
}

pub(super) fn identity(v: &Value, alias: &str, build: &str) -> Result<()> {
    fields(
        v,
        &[
            "choices",
            "created",
            "model",
            "system_fingerprint",
            "object",
            "usage",
            "id",
            "timings",
        ],
    )
    .context("completion fields")?;
    let id = v["id"]
        .as_str()
        .and_then(|s| s.strip_prefix("chatcmpl-"))
        .unwrap_or("");
    ensure!(
        id.len() == 32
            && id.bytes().all(|b| b.is_ascii_alphanumeric())
            && v["created"].as_i64().is_some_and(|t| t > 0)
            && v["object"] == "chat.completion"
            && !alias.is_empty()
            && v["model"] == alias
            && !build.is_empty(),
        "completion identity"
    );
    ensure!(v["system_fingerprint"] == build, "completion fingerprint");
    Ok(())
}

pub(super) fn accounting(v: &Value, prompt: u64, ceiling: u64) -> Result<Value> {
    let u = &v["usage"];
    fields(
        u,
        &[
            "prompt_tokens",
            "completion_tokens",
            "total_tokens",
            "prompt_tokens_details",
        ],
    )
    .context("usage fields")?;
    let c = u["completion_tokens"].as_u64().unwrap_or_default();
    ensure!(
        (1..=ceiling).contains(&c)
            && u["prompt_tokens"].as_u64() == Some(prompt)
            && u["total_tokens"].as_u64() == Some(prompt + c)
            && u["prompt_tokens_details"] == json!({"cached_tokens":0}),
        "usage conflict"
    );
    let t = &v["timings"];
    fields(
        t,
        &[
            "cache_n",
            "prompt_n",
            "prompt_ms",
            "prompt_per_token_ms",
            "prompt_per_second",
            "predicted_n",
            "predicted_ms",
            "predicted_per_token_ms",
            "predicted_per_second",
        ],
    )
    .context("timing fields")?;
    ensure!(
        t["cache_n"].as_u64() == Some(0)
            && t["prompt_n"].as_u64() == Some(prompt)
            && t["predicted_n"].as_u64() == Some(c),
        "timing counts"
    );
    for (label, n) in [("prompt", prompt), ("predicted", c - 1)] {
        let ms = t[format!("{label}_ms")].as_f64().unwrap_or(-1.0);
        ensure!(ms > 0.0 && ms <= 120000.0, "missing duration");
        rate(
            t,
            &format!("{label}_per_token_ms"),
            if n == 0 { 0.0 } else { ms / n as f64 },
        )?;
        rate(t, &format!("{label}_per_second"), 1000.0 * n as f64 / ms)?;
    }
    Ok(json!({"usage":u,"timings":t,"first_token_ms":null}))
}

pub fn synthetic(alias: &str) -> Value {
    json!({"choices":[{"index":0,"message":{"role":"assistant","content":"OK"},"finish_reason":"stop"}],
        "created":1,"id":"chatcmpl-0123456789abcdefghijklmnopqrstuv","object":"chat.completion",
        "model":alias,"system_fingerprint":"fixture-b12658",
        "usage":{"prompt_tokens":12,"completion_tokens":2,"total_tokens":14,"prompt_tokens_details":{"cached_tokens":0}},
        "timings":{"cache_n":0,"prompt_n":12,"prompt_ms":24,"prompt_per_token_ms":2,"prompt_per_second":500,
            "predicted_n":2,"predicted_ms":4,"predicted_per_token_ms":4,"predicted_per_second":250}})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn historical_chat_cap() {
        assert_eq!(CHAT_LIMIT, 256);
    }

    #[test]
    fn reject_ambiguous_json() {
        for s in [
            r#"{"outer":{"x":1,"\u0078":2}}"#,
            r#"{"a":[{"k":2,"k":1}]}"#,
            r#"{"a":null,"a":null}"#,
            "{}{}",
            "[]",
            "[{}]",
            "true",
            "{",
            "{}x",
            r#"{"k":1,}"#,
        ] {
            assert!(decode(s.as_bytes()).is_err());
        }
        assert!(decode(&vec![b' '; LIMIT + 1]).is_err());
    }

    #[test]
    fn pinned_choice_and_usage() {
        let check = |v: &Value| completion(v, "session", "fixture-b12658", 12);
        let v = decode(&serde_json::to_vec(&synthetic("session")).unwrap()).unwrap();
        check(&v).unwrap();
        // A tiny duration must not turn both sides of the tolerance check into infinity.
        let mut overflow = v.clone();
        overflow["timings"]["prompt_ms"] = json!(1e-310);
        overflow["timings"]["prompt_per_token_ms"] = json!(0);
        assert!(check(&overflow).is_err());
        for key in v.as_object().unwrap().keys() {
            let mut bad = v.clone();
            bad.as_object_mut().unwrap().remove(key);
            assert!(check(&bad).is_err());
        }
        for (path, bad) in [
            ("/model", json!("foreign")),
            ("/system_fingerprint", json!("wrong")),
            ("/object", json!("chat.completion.chunk")),
            ("/created", json!(false)),
            ("/id", json!("chatcmpl-")),
            ("/choices", json!([])),
            ("/choices", json!([v["choices"][0], v["choices"][0]])),
            ("/choices/0", json!([0, "stop", {}])),
            ("/choices/0/index", json!(0.0)),
            ("/choices/0/message", json!(["assistant", "OK"])),
            ("/choices/0/message/role", json!("tool")),
            ("/choices/0/message/content", json!(null)),
            ("/choices/0/message/content", json!("OK ")),
            ("/choices/0/finish_reason", json!("length")),
            ("/usage/total_tokens", json!(13)),
            ("/usage/prompt_tokens_details/cached_tokens", json!(1)),
            ("/timings/cache_n", json!(1)),
            ("/timings/predicted_per_second", json!(500)),
            ("/timings/predicted_n", json!(1)),
        ] {
            let mut changed = v.clone();
            *changed.pointer_mut(path).unwrap() = bad;
            assert!(check(&changed).is_err(), "{path}");
        }
        for (path, key) in [
            ("", "extra"),
            ("/choices/0", "logprobs"),
            ("/choices/0/message", "tool_calls"),
            ("/choices/0/message", "reasoning_content"),
            ("/usage", "completion_tokens_details"),
        ] {
            let mut bad = v.clone();
            bad.pointer_mut(path).unwrap()[key] = Value::Null;
            assert!(check(&bad).is_err());
        }
        for k in ["prompt_tokens", "completion_tokens", "total_tokens"] {
            for n in [
                json!(0),
                json!(-1),
                json!(u64::MAX),
                json!(true),
                json!("2"),
                json!(2.0),
                Value::Null,
            ] {
                let mut bad = v.clone();
                bad["usage"][k] = n;
                assert!(check(&bad).is_err());
            }
            let mut bad = v.clone();
            bad["usage"].as_object_mut().unwrap().remove(k);
            assert!(check(&bad).is_err());
        }
        let mut over = v.clone();
        over["usage"]["completion_tokens"] = json!(17);
        over["usage"]["total_tokens"] = json!(29);
        assert!(check(&over).is_err());
        reserve(4080).unwrap();
        for n in [0, 4081, u64::MAX] {
            assert!(reserve(n).is_err())
        }
    }
}
