//! Frozen short-label case. Live admission is separate from numeric approval.
use super::{
    contract, diagnostic, display_lines, hash, render, smoke, verify, wire, Case, FORMAT, QUESTION,
    WINDOWS,
};
use anyhow::{ensure, Result};
use serde_json::{json, Value};

#[path = "label_tokens.rs"]
mod tokens;
pub(super) use tokens::IDS;
use tokens::{OUTPUT, ROWS};

const INSTRUCTION:&str="Answer with five case-sensitive source labels in question order, separated by single spaces. Give only the labels and spaces.";
const EXPECTED: &str = "p H n F U";
pub(super) const PROMPT_SHA: &str =
    "d8675c5748ac952b45364664aae70400e0affa234abf2703cdf0c4df1ef006ea";
const CHAT_BYTES: usize = 2439;
const ALIAS: &str = "tinybuilder-AAAAAAAAAAAAAAAAAAAAAAAA";

fn verify_map(rows: &[(char, usize, usize, u32, u32)]) -> Result<()> {
    let locations = WINDOWS
        .into_iter()
        .flat_map(|(path, start, end)| (start..=end).map(move |line| (path, line)));
    ensure!(rows.len() == 50, "label count");
    let mut map = Vec::new();
    for (&(label, line, offset, bare, spaced), (path, number)) in rows.iter().zip(locations) {
        ensure!(
            line == number && IDS.get(offset) == Some(&bare),
            "label position"
        );
        map.push((label, path, line, offset, bare, spaced));
    }
    ensure!(
        hash(serde_json::to_vec(&map)?)
            == "6e0d881b288b08e56de110c92bc18072a2a8506b52db80b90e7b6a4f5d2daef4",
        "label map drift"
    );
    Ok(())
}

pub(super) fn prompt(numeric: &str) -> Result<String> {
    verify_map(ROWS)?;
    // Start only from the original fully verified snapshot. Replace prefixes,
    // never source text, paths, or the question. Include empty and decoy lines.
    verify(numeric)?;
    let mut lines = numeric.lines();
    ensure!(lines.next() == Some(QUESTION), "question");
    let mut text = format!("{QUESTION}\n");
    let mut rows = ROWS.iter();
    for (path, start, end) in WINDOWS {
        ensure!(
            lines.next() == Some("") && lines.next() == Some(path),
            "source path"
        );
        text.push_str(&format!("\n{path}\n"));
        for line in start..=end {
            let &(label, n, _, _, _) = rows
                .next()
                .ok_or_else(|| anyhow::anyhow!("missing label"))?;
            ensure!(line == n, "line drift");
            let excerpt = lines
                .next()
                .and_then(|s| s.strip_prefix(&format!("{n}: ")))
                .ok_or_else(|| anyhow::anyhow!("excerpt drift"))?;
            text.push_str(&format!("{label}: {excerpt}\n"));
        }
    }
    ensure!(
        rows.next().is_none()
            && lines.next() == Some("")
            && lines.next() == Some(FORMAT)
            && lines.next().is_none(),
        "window drift"
    );
    text.push_str(&format!("\n{INSTRUCTION}"));
    verify_labels(&text)?;
    Ok(text)
}

fn verify_labels(text: &str) -> Result<()> {
    let rendered = render(text);
    ensure!(
        !text.contains(EXPECTED) && rendered.len() == 2377 && hash(rendered) == PROMPT_SHA,
        "label prompt drift"
    );
    ensure!(
        hash(serde_json::to_vec(IDS.as_slice())?)
            == "43cb04cb40a43b6be64426fbfa0005b09e7be07d3d92a78c6631fe7f0558eecc",
        "token drift"
    );
    smoke::reserve(IDS.len() as u64)
}

// Validate the actual bytes at every send. Only the fresh alias varies.
pub(super) fn body(alias: &str, path: &str, payload: Option<&Value>) -> Result<String> {
    let bytes = wire::request_body(path, payload)?;
    match (path, payload) {
        ("/health" | "/props" | "/v1/models", None) => {}
        ("/tokenize", Some(_)) => ensure!(
            bytes.len() == 2498
                && hash(&bytes)
                    == "2e56a308d19513a49030682a81d6d3fc47a95f7bc90f6871414411a65fa28523",
            "request limit"
        ),
        ("/apply-template" | wire::COUNT | wire::CHAT, Some(chat)) => {
            ensure!(
                bytes.len() == CHAT_BYTES
                    && chat["model"] == alias
                    && alias.strip_prefix("tinybuilder-").is_some_and(
                        |v| v.len() == 24 && v.bytes().all(|c| c.is_ascii_alphanumeric())
                    ),
                "request limit"
            );
            let mut reference = chat.clone();
            reference["model"] = json!(ALIAS);
            ensure!(
                hash(reference.to_string())
                    == "cc8376f3be86fa6280599f726b09cd79350d77680367889e13a581dfebf2701b",
                "request limit"
            );
        }
        _ => anyhow::bail!("request limit"),
    }
    Ok(bytes)
}

pub(super) fn preview(numeric: &str) -> Result<()> {
    let (text, _, _) = Case::Labels.prepare(numeric)?;
    let chat = contract::request_for(ALIAS, &text);
    let tokenize = json!({"content":render(&text),"add_special":true,"parse_special":true});
    for path in ["/health", "/props", "/v1/models"] {
        Case::Labels.outgoing(ALIAS, path, None)?;
    }
    for path in ["/apply-template", wire::COUNT, wire::CHAT] {
        Case::Labels.outgoing(ALIAS, path, Some(&chat))?;
    }
    Case::Labels.outgoing(ALIAS, "/tokenize", Some(&tokenize))?;
    println!(
        "Model-free label preview, {} input tokens, no inference\n{text}",
        IDS.len()
    );
    Ok(())
}

fn category(value: &Value) -> &'static str {
    let Some(s) = value.as_str() else {
        return if value.is_null() {
            "non_text"
        } else {
            "invalid"
        };
    };
    if s == EXPECTED {
        return "exact";
    }
    if s.len() != 9 {
        return "malformed";
    }
    let mut seen = 0u64;
    for word in s.split(' ') {
        if word.len() != 1 {
            return "malformed";
        }
        let Some(index) = ROWS
            .iter()
            .position(|row| row.0 == word.as_bytes()[0] as char)
        else {
            return "unknown_label";
        };
        let bit = 1u64 << index;
        if seen & bit != 0 {
            return "duplicate_label";
        }
        seen |= bit;
    }
    "wrong_labels"
}

// Strict numeric and label oracles are separate. Only return trusted PHP
// after checking the envelope, choice, usage, and the mapped source positions.
pub(super) fn completion(v: &Value, alias: &str, build: &str, prompt_count: u64) -> Result<Value> {
    ensure!(prompt_count == IDS.len() as u64, "prompt count");
    let mut accepted =
        smoke::exact_completion(v, alias, build, prompt_count, EXPECTED).map_err(|err| {
            if diagnostic::reason(&err) != "unexpected choice" {
                return err;
            }
            err.context(super::rejected_choice(&v["choices"], category))
        })?;
    let count = accepted["usage"]["completion_tokens"]
        .as_u64()
        .unwrap_or_default();
    ensure!(
        (OUTPUT.len() as u64..=OUTPUT.len() as u64 + 1).contains(&count),
        "token count"
    );
    accepted["labels"] = v["choices"][0]["message"]["content"].clone();
    Ok(accepted)
}

#[cfg(test)]
fn score(numeric: &str, bytes: &[u8], alias: &str, build: &str) -> Result<String> {
    let result = Case::Labels.completion(&smoke::decode(bytes)?, alias, build, IDS.len() as u64)?;
    Case::Labels.evidence(
        numeric,
        &json!({"accepted":true,"outcome":"complete","completion":result}),
    )
}
pub(super) fn display(numeric: &str, accepted: &Value) -> Result<String> {
    prompt(numeric)?;
    ensure!(accepted["labels"] == EXPECTED, "unsupported selections");
    let mut numbers = Vec::new();
    let selected = accepted["labels"].as_str().unwrap_or_default();
    for (label, file) in selected.split(' ').zip([0, 2, 1, 4, 3]) {
        let (_, n, ..) = ROWS
            .iter()
            .find(|r| r.0 == label.as_bytes()[0] as char)
            .ok_or_else(|| anyhow::anyhow!("missing label"))?;
        let (_, start, end) = WINDOWS[file];
        ensure!((start..=end).contains(n), "source mismatch");
        numbers.push(n.to_string());
    }
    display_lines(numeric, &numbers.join(","))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{answer, collect, Project, ANSWER};
    use std::path::Path;

    fn mock(text: &str, count: u64) -> Value {
        let mut r = smoke::synthetic(ALIAS);
        r["choices"][0]["message"]["content"] = json!(text);
        r["usage"] = json!({"prompt_tokens":636,"completion_tokens":count,"total_tokens":636+count,"prompt_tokens_details":{"cached_tokens":0}});
        r["timings"] = json!({"cache_n":0,"prompt_n":636,"prompt_ms":1272,"prompt_per_token_ms":2,"prompt_per_second":500,"predicted_n":count,"predicted_ms":2*(count-1),"predicted_per_token_ms":2,"predicted_per_second":500});
        r
    }
    fn check(v: &Value) -> Result<Value> {
        Case::Labels.completion(v, ALIAS, "fixture-b12658", 636)
    }
    #[test]
    fn frozen_labels_and_token_positions() -> Result<()> {
        let mut alphabet: Vec<_> = "ABCDEFGHJKLMNOPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
            .chars()
            .collect();
        alphabet.sort_by_key(|c| hash(c.to_string()));
        assert_eq!(ROWS.iter().map(|r| r.0).collect::<Vec<_>>(), alphabet);
        verify_map(ROWS)?;
        let mut drift = *ROWS;
        drift[0].0 = drift[1].0;
        assert!(verify_map(&drift).is_err());
        assert!(verify_map(&ROWS[1..]).is_err());
        let ids: Vec<_> = EXPECTED
            .split(' ')
            .enumerate()
            .map(|(i, x)| {
                let row = ROWS.iter().find(|r| r.0.to_string() == x).unwrap();
                if i == 0 {
                    row.3
                } else {
                    row.4
                }
            })
            .collect();
        assert_eq!(ids, OUTPUT);
        assert_eq!(
            hash(serde_json::to_vec(IDS.as_slice())?),
            "43cb04cb40a43b6be64426fbfa0005b09e7be07d3d92a78c6631fe7f0558eecc"
        );
        assert_eq!(
            hash(serde_json::to_vec(&OUTPUT)?),
            "63f842dec3b37c622bede7fd79c5b5ecbe2ffe6d6ee90e2bca675fd7b7f39866"
        );
        assert_eq!(smoke::RESERVE, 16);
        Ok(())
    }
    #[test]
    fn strict_order_and_redaction() {
        for (s, category) in [
            ("s H n F U", "wrong_labels"),
            ("H p n F U", "wrong_labels"),
            ("p H n F F", "duplicate_label"),
            ("p H n F I", "unknown_label"),
            ("p H n F", "malformed"),
            ("p H n F U s", "malformed"),
            ("p H n F U\n", "malformed"),
            ("p  H n F U", "malformed"),
            ("p,H,n,F,U", "malformed"),
            ("p H n F ü", "malformed"),
            ("SECRET p H n F U", "malformed"),
            (ANSWER, "malformed"),
        ] {
            let error = check(&mock(s, 6)).unwrap_err();
            let report = diagnostic::failure(&error);
            assert_eq!(report["choice"]["content"], category);
            assert!(!report.to_string().contains(s));
            assert!(!report.to_string().contains("SECRET"));
        }
    }
    #[test]
    fn strict_envelope_and_accounting() {
        for n in [5, 6] {
            assert_eq!(check(&mock(EXPECTED, n)).unwrap()["labels"], EXPECTED);
        }
        for n in [4, 7, 17] {
            assert!(check(&mock(EXPECTED, n)).is_err());
        }
        let good = mock(EXPECTED, 6);
        assert!(completion(&good, ALIAS, "fixture-b12658", 712).is_err());
        assert!(crate::contract::completion(&good, ALIAS, "fixture-b12658", 712).is_err());
        for (path, value) in [
            ("/choices/0/finish_reason", json!("length")),
            ("/choices/0/finish_reason", json!("SECRET")),
            ("/choices/0/message/role", json!("user")),
            ("/usage/total_tokens", json!(641)),
            ("/usage/prompt_tokens", json!(712)),
            ("/timings/predicted_n", json!(5)),
            ("/choices", json!([good["choices"][0], good["choices"][0]])),
        ] {
            let mut r = good.clone();
            *r.pointer_mut(path).unwrap() = value;
            let report = diagnostic::failure(&check(&r).unwrap_err()).to_string();
            assert!(!report.contains("SECRET") && !report.contains(EXPECTED));
        }
        let mut tool = good;
        tool["choices"][0]["message"]["tool_calls"] = json!([{"name":"SECRET"}]);
        let report = diagnostic::failure(&check(&tool).unwrap_err());
        assert_eq!(report["choice"]["shape"], "tool_fields");
        assert!(!report.to_string().contains("SECRET"));
    }
    #[test]
    fn label_token_gates_require_order_and_exact_count() -> Result<()> {
        let n = wire::check_ids(&json!({"tokens":IDS.as_slice()}), IDS)?;
        assert_eq!(n, 636);
        let mut altered = IDS.to_vec();
        altered.swap(0, 1);
        assert!(wire::check_ids(&json!({"tokens":altered}), IDS).is_err());
        altered.swap(0, 1);
        altered[502] += 1;
        assert!(wire::check_ids(&json!({"tokens":altered}), IDS).is_err());
        assert!(wire::check_ids(&json!({"tokens":&IDS[..635]}), IDS).is_err());
        assert!(wire::check_ids(&json!({"tokens":crate::IDS}), IDS).is_err());
        assert!(wire::check_ids(&json!({"tokens":IDS.as_slice(),"extra":true}), IDS).is_err());
        wire::check_count(
            &json!({"object":"response.input_tokens","input_tokens":636}),
            n,
        )?;
        for bad in [635, 637, 712] {
            assert!(wire::check_count(
                &json!({"object":"response.input_tokens","input_tokens":bad}),
                n
            )
            .is_err());
        }
        Ok(())
    }

    #[test]
    fn label_wire_ceiling() {
        // Matching the byte count alone does not authorize a different body.
        assert!(body(ALIAS, wire::CHAT, Some(&json!("x".repeat(CHAT_BYTES - 2)))).is_err());
        assert!(body(ALIAS, wire::CHAT, Some(&json!("x".repeat(CHAT_BYTES - 1)))).is_err());
    }
    #[test]
    #[ignore = "Requires the separately exported trusted Laravel revision"]
    fn exported_label_case() -> Result<()> {
        let project = Project::new(Path::new(&std::env::var("TB_TRACE_EXPORT")?))?;
        let numeric = collect(&project)?;
        preview(&numeric)?;
        let case = Case::Labels;
        let (text, sha, ordered) = case.prepare(&numeric)?;
        assert_eq!(ordered, IDS.as_slice());
        let rendered = render(&text);
        wire::check_rendered(&json!({"prompt":rendered}), sha)?;
        assert!(wire::check_rendered(&json!({"prompt":render(&numeric)}), sha).is_err());
        assert!(wire::check_rendered(&json!({"prompt":rendered,"extra":true}), sha).is_err());
        let template = include_str!("../smoke/qwen/chat_template.jinja")
            .strip_suffix('\n')
            .unwrap();
        let expected = "4e9918361c284a93880606d182d64da6a9fe97cdc1f5c5a78c1c8840444246fc";
        let mut stage = diagnostic::Stage::new("properties");
        wire::check_template(&json!({"chat_template":template}), expected, &mut stage)?;
        assert!(wire::check_template(
            &json!({"chat_template":format!("{template} ")}),
            expected,
            &mut stage
        )
        .is_err());

        let alias = "tinybuilder-z9".to_owned() + &"B".repeat(22);
        let chat = contract::request_for(&alias, &text);
        assert_eq!(chat["max_tokens"], 16);
        assert_eq!(chat["stream"], false);
        for path in ["/apply-template", wire::COUNT, wire::CHAT] {
            assert_eq!(case.outgoing(&alias, path, Some(&chat))?.len(), 2439);
            for bad in [
                format!("{text}x"),
                text.replace("max:100", "max:120"),
                numeric.clone(),
            ] {
                let wrong = contract::request_for(&alias, &bad);
                assert!(case.outgoing(&alias, path, Some(&wrong)).is_err());
            }
            assert!(case.outgoing(ALIAS, path, Some(&chat)).is_err());
            assert!(case.outgoing(&alias, path, None).is_err());
        }
        let mut tokenize = json!({"content":rendered,"add_special":true,"parse_special":true});
        assert_eq!(
            case.outgoing(&alias, "/tokenize", Some(&tokenize))?.len(),
            2498
        );
        tokenize["content"] = json!(format!("{rendered}x"));
        assert!(case.outgoing(&alias, "/tokenize", Some(&tokenize)).is_err());
        assert!(case.outgoing(&alias, "/other", None).is_err());
        let rejected = json!({"accepted":false,"outcome":"cleanup_unverified","completion":{"labels":EXPECTED}});
        assert!(case.evidence(&numeric, &rejected).is_err());
        assert!(!text.contains(EXPECTED) && !text.contains(ANSWER));
        assert!(verify_labels(&text.replace("max:100", "max:120")).is_err());
        assert!(prompt(&numeric.replace("max:100", "max:120")).is_err());
        let mut over = smoke::request(ALIAS);
        over["messages"][0]["content"] = json!(format!("{text}x"));
        assert_eq!(over.to_string().len(), 2440);
        assert!(body(ALIAS, wire::CHAT, Some(&over)).is_err());
        let correct = serde_json::to_vec(&mock(EXPECTED, 6))?;
        assert!(score(&numeric, b"{", &alias, "fixture-b12658").is_err());
        assert!(score(&numeric, &correct, ALIAS, "wrong fingerprint").is_err());
        let mut live_shape = mock(EXPECTED, 6);
        live_shape["model"] = json!(alias);
        live_shape["system_fingerprint"] = json!("b1-03813c5");
        assert_eq!(
            score(
                &numeric,
                &serde_json::to_vec(&live_shape)?,
                &alias,
                "b1-03813c5"
            )?,
            answer(&numeric, ANSWER)?
        );
        assert_eq!(
            score(&numeric, &correct, ALIAS, "fixture-b12658")?,
            answer(&numeric, ANSWER)?
        );
        let wrong = serde_json::to_vec(&mock("s H n F U", 6))?;
        assert!(score(&numeric, &wrong, ALIAS, "fixture-b12658").is_err());
        assert!(score(
            &numeric,
            &correct[..correct.len() - 1],
            ALIAS,
            "fixture-b12658"
        )
        .is_err());
        Ok(())
    }
}
