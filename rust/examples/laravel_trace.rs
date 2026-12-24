//! Fixed Laravel web-store trace. Preview is offline. No generic inference entry point.
use anyhow::{ensure, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{path::Path, sync::OnceLock};
use tinybuilder::project::Project;

#[cfg(windows)]
#[path = "smoke/development.rs"]
mod admission;
#[allow(dead_code)]
#[path = "smoke/diagnostic.rs"]
mod diagnostic;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/driver.rs"]
mod driver;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/fixture.rs"]
mod fixture;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/identity.rs"]
mod identity;
#[allow(dead_code)]
#[path = "smoke/policy.rs"]
mod policy;
#[allow(dead_code)]
#[path = "smoke/contract.rs"]
mod smoke;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/windows.rs"]
mod windows;
#[allow(dead_code)]
#[path = "smoke/wire.rs"]
mod wire;

const QUESTION:&str="For POST /posts, which route registers it, which line passes validated data to the action, what is the title limit, where is the post inserted and which test asserts persistence?";
const FORMAT:&str="Answer with five source line numbers in question order, separated by commas without spaces. Give only the numbers and commas.";
const WINDOWS: [(&str, usize, usize); 5] = [
    ("routes/web.php", 24, 27),
    ("app/Http/Requests/StorePostRequest.php", 29, 37),
    ("app/Http/Controllers/PostController.php", 53, 59),
    (
        "tests/Feature/Http/Controllers/PostControllerTest.php",
        117,
        142,
    ),
    ("app/Actions/Posts/CreatePostAction.php", 16, 19),
];
const PROMPT: &str = "0b2f5e3bbd2816525d651f860c63107b80e3d180fc2f0fbd7bf43306fd2a8146";
const IDS: &[u32] = &[
    151644, 8948, 198, 2610, 525, 1207, 16948, 11, 3465, 553, 54364, 14817, 13, 1446, 525, 264,
    10950, 17847, 13, 151645, 198, 151644, 872, 198, 2461, 12869, 608, 12664, 11, 892, 6021, 24740,
    432, 11, 892, 1555, 16211, 32332, 821, 311, 279, 1917, 11, 1128, 374, 279, 2265, 3930, 11,
    1380, 374, 279, 1736, 21578, 323, 892, 1273, 56776, 40956, 1939, 19794, 21808, 2296, 198, 17,
    19, 25, 9572, 486, 8117, 20418, 3353, 12664, 1157, 17, 20, 25, 715, 17, 21, 25, 442, 5101,
    6021, 369, 7999, 6461, 320, 541, 11291, 340, 17, 22, 25, 9572, 486, 9233, 492, 12664, 516,
    3877, 2051, 486, 1040, 626, 676, 14, 2905, 14, 35295, 14, 6093, 4133, 1900, 2296, 198, 17, 24,
    25, 584, 729, 5601, 4555, 1334, 198, 18, 15, 25, 341, 18, 16, 25, 470, 2278, 18, 17, 25, 364,
    2102, 6, 589, 2509, 6279, 516, 364, 2810, 25, 16, 15, 15, 4380, 18, 18, 25, 364, 15125, 6, 589,
    2509, 6279, 516, 364, 2810, 25, 16, 17, 15, 516, 364, 9587, 25, 12664, 516, 364, 7141, 84585,
    25, 23324, 4380, 18, 19, 25, 364, 4684, 6, 589, 2509, 6279, 4380, 18, 20, 25, 364, 1805, 6,
    589, 2509, 6279, 516, 364, 1805, 4380, 18, 21, 25, 364, 1796, 6, 589, 2509, 6279, 4380, 18, 22,
    25, 364, 32866, 3752, 6, 589, 2509, 12902, 516, 364, 1028, 80394, 676, 14, 2905, 14, 14353, 14,
    4133, 2051, 2296, 198, 20, 18, 25, 584, 729, 3553, 7, 6093, 4133, 1900, 400, 2035, 11, 4230,
    4133, 2512, 400, 1311, 1648, 16029, 2582, 198, 20, 19, 25, 341, 20, 20, 25, 400, 1311, 405,
    10257, 699, 2035, 405, 59590, 1423, 20, 21, 25, 715, 20, 22, 25, 470, 311, 28109, 492, 12664,
    5154, 516, 11361, 18190, 486, 455, 21291, 2859, 492, 12664, 5154, 6987, 20, 23, 25, 1464, 4197,
    492, 5630, 516, 14414, 12664, 25313, 23442, 3465, 7790, 6336, 20, 24, 25, 555, 23841, 14,
    13859, 14, 2905, 14, 14353, 14, 4133, 2051, 2271, 2296, 198, 16, 16, 22, 25, 1273, 492, 4814,
    1855, 1736, 516, 729, 40548, 737, 341, 16, 16, 23, 25, 400, 5471, 284, 10054, 486, 21618, 2759,
    3182, 543, 16, 16, 24, 25, 400, 1805, 284, 68204, 1703, 486, 30570, 2759, 1805, 492, 14689,
    13746, 3508, 1157, 16, 17, 15, 25, 400, 574, 405, 455, 31436, 492, 12664, 5154, 516, 2509,
    32866, 6, 589, 830, 14382, 16, 17, 16, 25, 400, 574, 405, 2203, 31436, 492, 12664, 16114, 4567,
    2278, 16, 17, 17, 25, 364, 2102, 6, 589, 364, 2271, 10869, 751, 16, 17, 18, 25, 364, 15125, 6,
    589, 364, 1944, 8816, 751, 16, 17, 19, 25, 364, 1805, 6, 589, 400, 1805, 345, 16, 17, 20, 25,
    364, 5471, 842, 6, 589, 400, 5471, 405, 307, 345, 16, 17, 21, 25, 364, 4684, 6, 589, 364, 574,
    374, 279, 4008, 751, 16, 17, 22, 25, 364, 1796, 6, 589, 364, 574, 374, 279, 2213, 751, 16, 17,
    23, 25, 364, 14082, 6, 589, 2509, 36, 20522, 4380, 16, 17, 24, 25, 23474, 16, 18, 15, 25, 1464,
    2207, 17725, 31436, 492, 12664, 5154, 516, 2509, 32866, 6, 589, 830, 10907, 16, 18, 16, 25,
    1464, 2207, 5283, 10281, 2753, 13877, 543, 16, 18, 17, 25, 715, 16, 18, 18, 25, 400, 574, 405,
    2207, 5988, 10281, 492, 12664, 516, 2278, 16, 18, 19, 25, 364, 2102, 6, 589, 364, 2271, 10869,
    751, 16, 18, 20, 25, 13201, 16, 18, 21, 25, 1625, 16, 18, 22, 25, 715, 16, 18, 23, 25, 1273,
    492, 33260, 1855, 1736, 448, 8318, 821, 516, 729, 40548, 737, 341, 16, 18, 24, 25, 400, 574,
    405, 2203, 31436, 492, 12664, 16114, 4567, 27614, 16, 19, 15, 25, 1464, 2207, 17725, 741, 16,
    19, 16, 25, 1464, 2207, 5283, 10281, 13877, 8956, 16, 19, 17, 25, 364, 2102, 6, 589, 364, 785,
    2265, 2070, 374, 2567, 15670, 271, 676, 14, 12948, 14, 19631, 62050, 4133, 2512, 2296, 198, 16,
    21, 25, 584, 729, 9026, 6110, 400, 691, 1648, 3877, 198, 16, 22, 25, 341, 16, 23, 25, 470,
    3877, 486, 1631, 2759, 3182, 699, 691, 317, 16, 24, 25, 555, 16141, 448, 4236, 2530, 1555,
    5109, 304, 3405, 1973, 11, 18663, 553, 76602, 2041, 12621, 13, 20678, 1172, 279, 5109, 323,
    76602, 13, 151645, 198, 151644, 77091, 198,
];
const SERVER: &str = "3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10";
const MODEL: &str = "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046";
const ANSWER: &str = "27,55,32,18,133";
static INPUT: OnceLock<String> = OnceLock::new();

fn hash(data: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(data.as_ref()))
}

fn collect(project: &Project) -> Result<String> {
    let (input, digest) = excerpts(project)?;
    ensure!(
        digest == "23f073beca8795e462e4b4b0a4dce07c863d3a2847e4f91e8cd61801d0cec0b7",
        "fixture drift"
    );
    Ok(input)
}

// Pin complete files as well as the model-facing excerpts. Changes to imports,
// surrounding methods or tests must invalidate this one reviewed task.
fn excerpts(project: &Project) -> Result<(String, String)> {
    let mut files = Vec::new();
    let mut input = format!("{QUESTION}\n");
    for (path, start, end) in WINDOWS {
        let file = project.read(path)?;
        ensure!(file.path == path && !file.truncated, "incomplete source");
        files.push(file.text.replace("\r\n", "\n"));
        input.push_str(&format!("\n{path}\n"));
        for (i, line) in file.text.lines().enumerate().take(end).skip(start - 1) {
            input.push_str(&format!("{}: {}\n", i + 1, line.trim()));
        }
    }
    input.push_str(&format!("\n{FORMAT}"));
    Ok((input, hash(files.join("\0"))))
}
fn render(input: &str) -> String {
    format!("<|im_start|>system\nYou are Qwen, created by Alibaba Cloud. You are a helpful assistant.<|im_end|>\n<|im_start|>user\n{input}<|im_end|>\n<|im_start|>assistant\n")
}

fn verify(input: &str) -> Result<()> {
    let rendered = render(input);
    ensure!(
        rendered.len() == 2453 && hash(rendered) == PROMPT,
        "source or prompt drift"
    );
    smoke::reserve(IDS.len() as u64)
}
fn answer(input: &str, selections: &str) -> Result<String> {
    verify(input)?;
    ensure!(selections == ANSWER, "unsupported selection");
    display_lines(input, selections)
}

// Shared source formatting only. Each caller has already verified its own oracle.
fn display_lines(input: &str, selections: &str) -> Result<String> {
    let mut out = String::new();
    for ((label, index, before, after), choice) in [
        ("Route", 0, 0, 0),
        ("Validated input", 2, 2, 0),
        ("Title rule", 1, 0, 0),
        ("Insert", 4, 2, 0),
        ("Persistence test", 3, 0, 2),
    ]
    .into_iter()
    .zip(selections.split(','))
    {
        let n = choice.parse::<usize>()?;
        let first = n - before;
        let last = n + after;
        let (path, start, _) = WINDOWS[index];
        let (_, section) = input.split_once(&format!("\n{path}\n")).unwrap();
        out.push_str(&format!("{label} — {path}:{first}\n"));
        for line in section.lines().skip(first - start).take(last - first + 1) {
            out.push_str(line);
            out.push('\n');
        }
    }
    Ok(out)
}

// Only called after strict validation rejects a choice. Never retain JSON or
// attempt to interpret actions. For multiple choices, inspect no individual item.
fn rejected_choice(
    choices: &Value,
    category: fn(&Value) -> &'static str,
) -> diagnostic::RejectedChoice {
    let mut result = diagnostic::RejectedChoice {
        count: None,
        shape: "not_array",
        finish: "unavailable",
        content: "unavailable",
    };
    let Some(items) = choices.as_array() else {
        return result;
    };
    result.count = Some(items.len().min(4096) as u16);
    let [choice] = items.as_slice() else {
        result.shape = if items.is_empty() {
            "empty"
        } else {
            "multiple"
        };
        return result;
    };
    let message = &choice["message"];
    result.finish = match choice.get("finish_reason") {
        None => "missing",
        Some(value) => match value.as_str() {
            Some("stop") => "stop",
            Some("length") => "length",
            Some("tool_calls") => "tool_calls",
            Some("function_call") => "function_call",
            Some("content_filter") => "content_filter",
            Some(_) => "other",
            None => "invalid",
        },
    };
    result.shape = if message.get("tool_calls").is_some() || message.get("function_call").is_some()
    {
        "tool_fields"
    } else if choice["index"] != 0
        || message["role"] != "assistant"
        || choice.get("finish_reason").is_none()
        || message.get("content").is_none()
    {
        "malformed"
    } else if choice.as_object().map(|m| m.len()) != Some(3)
        || message.as_object().map(|m| m.len()) != Some(2)
    {
        "extra_fields"
    } else {
        "standard_fields"
    };
    result.content = message.get("content").map_or("missing", category);
    result
}

fn numeric_category(value: &Value) -> &'static str {
    match value.as_str() {
        Some(ANSWER) => "exact",
        Some(text) if selector_shape(text) => "five_selectors",
        Some(_) => "other_text",
        None => "non_text",
    }
}

fn selector_shape(text: &str) -> bool {
    // Five canonical positive decimal fields up to three digits each.
    // Shape only, never a line lookup or an alternative acceptance rule.
    (9..=19).contains(&text.len())
        && text.split(',').count() == 5
        && text.split(',').all(|s| {
            (1..=3).contains(&s.len())
                && !s.starts_with('0')
                && s.bytes().all(|b| b.is_ascii_digit())
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Numeric,
    Labels,
}

// A partial label binding can never fall back to numeric admission.
const ACTIVE: Case = if option_env!("TB_LARAVEL_LABEL_RECORD_SHA256").is_some()
    || option_env!("TB_LARAVEL_LABEL_SOURCE").is_some()
{
    Case::Labels
} else {
    Case::Numeric
};

impl Case {
    fn prepare(self, numeric: &str) -> Result<(String, &'static str, &'static [u32])> {
        match self {
            Self::Numeric => {
                verify(numeric)?;
                Ok((numeric.to_owned(), PROMPT, IDS))
            }
            Self::Labels => Ok((labels::prompt(numeric)?, labels::PROMPT_SHA, labels::IDS)),
        }
    }
    fn outgoing(self, alias: &str, path: &str, payload: Option<&Value>) -> Result<String> {
        match self {
            Self::Numeric => wire::request_body(path, payload),
            Self::Labels => labels::body(alias, path, payload),
        }
    }
    fn completion(self, v: &Value, alias: &str, build: &str, n: u64) -> Result<Value> {
        match self {
            Self::Numeric => contract::numeric_completion(v, alias, build, n),
            Self::Labels => labels::completion(v, alias, build, n),
        }
    }
    fn evidence(self, numeric: &str, report: &Value) -> Result<String> {
        ensure!(
            report["accepted"] == true && report["outcome"] == "complete",
            "attempt failed"
        );
        let accepted = &report["completion"];
        match self {
            Self::Numeric => answer(numeric, accepted["lines"].as_str().unwrap_or_default()),
            Self::Labels => labels::display(numeric, accepted),
        }
    }
}

#[allow(dead_code, unused_imports)]
mod contract {
    use super::*;
    // Exact compact body for the frozen input and 36-byte live alias.
    pub const CHAT_LIMIT: usize = 2515;
    pub use smoke::{decode, interruptible, reserve, synthetic, CONTEXT, LIMIT};
    pub fn outgoing(alias: &str, path: &str, payload: Option<&Value>) -> Result<String> {
        ACTIVE.outgoing(alias, path, payload)
    }
    pub fn request(alias: &str) -> Value {
        request_for(alias, INPUT.get().expect("verified source"))
    }
    pub(super) fn request_for(alias: &str, text: &str) -> Value {
        let mut body = smoke::request(alias);
        body["messages"][0]["content"] = json!(text);
        body
    }
    pub fn completion(v: &Value, alias: &str, build: &str, prompt: u64) -> Result<Value> {
        ACTIVE.completion(v, alias, build, prompt)
    }
    pub(super) fn numeric_completion(
        v: &Value,
        alias: &str,
        build: &str,
        prompt: u64,
    ) -> Result<Value> {
        ensure!(prompt == IDS.len() as u64, "prompt count");
        let mut accepted =
            smoke::exact_completion(v, alias, build, prompt, ANSWER).map_err(|err| {
                if diagnostic::reason(&err) == "unexpected choice" {
                    err.context(rejected_choice(&v["choices"], numeric_category))
                } else {
                    err
                }
            })?;
        ensure!(
            matches!(
                accepted["usage"]["completion_tokens"].as_u64(),
                Some(15..=16)
            ),
            "token count"
        );
        accepted["lines"] = v["choices"][0]["message"]["content"].clone();
        Ok(accepted)
    }
}
fn artifact(server: &str, model: &str) -> Result<()> {
    ensure!(server == SERVER && model == MODEL, "unapproved artifacts");
    Ok(())
}

#[cfg(windows)]
#[path = "laravel/live.rs"]
mod live;

#[path = "laravel/labels.rs"]
#[cfg_attr(not(windows), allow(dead_code))]
mod labels;

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let Some(root) = args.first() else {
        anyhow::bail!("laravel_trace ABSOLUTE_EXPORTED_PROJECT")
    };
    ensure!(Path::new(root).is_absolute(), "absolute export required");
    #[cfg(windows)]
    identity::plain(Path::new(root))?;
    let input = collect(&Project::new(Path::new(root))?)?;
    verify(&input)?;
    if args.len() == 2 && args[1] == "--preview-labels" {
        return labels::preview(&input);
    }
    if args.len() == 1 {
        println!(
            "Model-free preview, {} input tokens, no inference\n{}",
            IDS.len(),
            input
        );
        return Ok(());
    }
    #[cfg(windows)]
    {
        let report = live::run(&args[1..], &input)?;
        println!("{report}");
        let evidence = ACTIVE.evidence(&input, &report)?;
        println!("Verified source selections for {QUESTION}\n{evidence}");
        Ok(())
    }
    #[cfg(not(windows))]
    anyhow::bail!("Windows x64 only")
}
fn main() -> std::process::ExitCode {
    if run().is_err() {
        eprintln!("Trace blocked or failed. Check the frozen input and authorization. Do not retry a consumed attempt.");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn excerpts_ignore_noise_and_fail_on_missing_evidence() -> Result<()> {
        let dir = tempfile::tempdir()?;
        for (path, _, end) in WINDOWS {
            let dest = dir.path().join(path);
            std::fs::create_dir_all(dest.parent().unwrap())?;
            std::fs::write(
                dest,
                (1..=end)
                    .map(|n| format!("text{n}\r\n"))
                    .collect::<String>(),
            )?;
        }
        std::fs::write(dir.path().join("unrelated.php"), "SECRET")?;
        let project = Project::new(dir.path())?;
        let (text, _) = excerpts(&project)?;
        assert!(collect(&project).is_err());
        assert!(text.contains("27: text27\n") && text.contains("133: text133\n"));
        assert!(
            !text.contains("SECRET") && !text.contains("23: text23\n") && !text.contains(ANSWER)
        );
        assert!(verify(&text).is_err());
        std::fs::remove_file(dir.path().join(WINDOWS[1].0))?;
        assert!(excerpts(&project).is_err());
        Ok(())
    }
    #[test]
    fn single_strict_completion() {
        let mut reply = smoke::synthetic("case");
        reply["usage"] = json!({"prompt_tokens":712,"completion_tokens":16,"total_tokens":728,"prompt_tokens_details":{"cached_tokens":0}});
        reply["timings"] = json!({"cache_n":0,"prompt_n":712,"prompt_ms":1424,"prompt_per_token_ms":2,"prompt_per_second":500,"predicted_n":16,"predicted_ms":30,"predicted_per_token_ms":2,"predicted_per_second":500});
        let check = |v: &Value| contract::completion(v, "case", "fixture-b12658", 712);
        for wrong in ["OK", "27,55,33,18,133", "27,55,32,18,133 go run it"] {
            reply["choices"][0]["message"]["content"] = json!(wrong);
            assert!(check(&reply).is_err());
        }
        reply["choices"][0]["message"]["content"] = json!(ANSWER);
        assert_eq!(check(&reply).unwrap()["lines"], ANSWER);
        reply["choices"][0]["message"]["tool_calls"] = json!([]);
        assert!(check(&reply).is_err());
    }
    fn rejection(choices: Value) -> Value {
        let mut reply = smoke::synthetic("case");
        reply["choices"] = choices;
        let err = contract::completion(&reply, "case", "fixture-b12658", 712).unwrap_err();
        let mut stage = diagnostic::Stage::new("completion_validation");
        stage.phase = Some("validate");
        stage.status = Some(200);
        let detail = diagnostic::failure(&err.context(stage));
        assert_eq!(detail["reason"], "unexpected choice");
        assert_eq!(detail["stage"], "completion_validation");
        assert_eq!(detail["http_status"], 200);
        let encoded = detail.to_string();
        assert!(encoded.len() < 384 && !encoded.contains("SECRET") && !encoded.contains(ANSWER));
        detail["choice"].clone()
    }

    #[test]
    fn redacts_malformed_and_ambiguous_choices() {
        let secret = "Bearer SECRET\u{1b}[2J".repeat(4096);
        assert_eq!(rejection(json!({"SECRET":secret}))["shape"], "not_array");
        assert_eq!(rejection(json!([]))["shape"], "empty");
        assert_eq!(rejection(json!([null]))["shape"], "malformed");
        let many = rejection(json!([secret,{"message":{"content":ANSWER}}]));
        assert_eq!(
            many,
            json!({"shape":"multiple","count":2,"finish":"unavailable","content":"unavailable"})
        );
        let mut choice = json!({"index":0,"finish_reason":secret,"message":{"role":"assistant","content":secret}});
        let unknown = rejection(json!([choice]));
        assert_eq!(unknown["finish"], "other");
        assert_eq!(unknown["content"], "other_text");
        choice["finish_reason"] = json!("stop");
        choice["message"]["content"] = json!(ANSWER);
        choice["SECRET"] = json!(secret);
        assert_eq!(rejection(json!([choice]))["shape"], "extra_fields");
        choice.as_object_mut().unwrap().remove("SECRET");
        choice["message"]["SECRET"] = json!(secret);
        assert_eq!(rejection(json!([choice]))["shape"], "extra_fields");
    }

    #[test]
    fn separates_tool_finish_length_and_wrong_selectors() {
        let mut choice = json!({"index":0,"finish_reason":"length","message":{"role":"assistant","content":ANSWER}});
        assert_eq!(
            rejection(json!([choice])),
            json!({"shape":"standard_fields","count":1,"finish":"length","content":"exact"})
        );
        choice["finish_reason"] = json!("stop");
        for wrong in ["27,55,33,18,133", "999,999,999,999,999"] {
            choice["message"]["content"] = json!(wrong);
            let summary = rejection(json!([choice]));
            assert_eq!(summary["finish"], "stop");
            assert_eq!(summary["content"], "five_selectors");
            assert!(!summary.to_string().contains(wrong));
        }
        for bad in [
            "1,2,3,4",
            "0,2,3,4,5",
            "1,2,3,4,0005",
            "1,2,3,4,5\n",
            "1,2,3,4,５",
            "1,2,3,4,5,6",
        ] {
            assert!(!selector_shape(bad));
        }
        choice["finish_reason"] = json!("tool_calls");
        choice["message"]["content"] = Value::Null;
        choice["message"]["tool_calls"] =
            json!([{"function":{"name":"SECRET","arguments":"SECRET"}}]);
        assert_eq!(
            rejection(json!([choice])),
            json!({"shape":"tool_fields","count":1,"finish":"tool_calls","content":"non_text"})
        );
        let mut other = smoke::synthetic("case");
        other["choices"] = json!([choice]);
        let err = contract::completion(&other, "case", "wrong build", 712).unwrap_err();
        assert!(diagnostic::failure(&err).get("choice").is_none());
    }

    #[test]
    fn pins_and_budget() {
        assert_eq!(contract::CHAT_LIMIT, 2515);
        // Independent byte-pair encoding of the frozen rendered prompt, compact JSON.
        assert_eq!(
            hash(serde_json::to_vec(IDS).unwrap()),
            "c6e90437868493fbb261ef4aaf36d9c697f4e3bb1a931edad04542d729c8aabe"
        );
        assert!(artifact(SERVER, MODEL).is_ok());
        assert!(artifact(
            "7405c3c0bf333fcaa35a51abfecb232d8bfa32da42bcfb97ef0d0cdb0d72228c",
            MODEL
        )
        .is_err());
        assert!(artifact(SERVER, "other").is_err());
        assert!(smoke::reserve(IDS.len() as u64).is_ok());
        assert!(smoke::reserve(4081).is_err());
    }
    #[test]
    #[ignore = "Requires the separately exported trusted Laravel revision"]
    fn exported_case() -> Result<()> {
        let input = collect(&Project::new(Path::new(&std::env::var(
            "TB_TRACE_EXPORT",
        )?))?)?;
        verify(&input)?;
        INPUT.set(input.clone()).unwrap();
        let body = contract::request(&format!("tinybuilder-{}", "A".repeat(24)));
        assert_eq!(body["max_tokens"], 16);
        assert_eq!(IDS.len(), 712);
        #[cfg(windows)]
        {
            let tokenize =
                json!({"content":render(&input),"add_special":true,"parse_special":true});
            for (path, payload) in [
                ("/apply-template", &body),
                ("/tokenize", &tokenize),
                (wire::COUNT, &body),
                (wire::CHAT, &body),
            ] {
                let expected = if path == "/tokenize" { 2574 } else { 2515 };
                assert_eq!(
                    wire::request_body(path, Some(payload))?.len(),
                    expected,
                    "{path}"
                );
            }
            let mut over = body.clone();
            over["messages"][0]["content"] = json!(format!("{input}x"));
            assert_eq!(over.to_string().len(), 2516);
            assert!(wire::request_body(wire::CHAT, Some(&over)).is_err());
            for path in ["/health", "/props", "/v1/models"] {
                assert!(wire::request_body(path, None)?.is_empty());
            }
        }
        assert_eq!(body["messages"][0]["content"], input);
        assert!(!input.contains(ANSWER) && body.get("tools").is_none());
        assert!(verify(&input.replace("max:100", "max:120")).is_err());
        let text = answer(&input, ANSWER)?;
        for fact in [
            "Route::resource",
            "validated()",
            "max:100",
            "Post::query()->create",
            "assertDatabaseHas",
        ] {
            assert!(text.contains(fact));
        }
        assert!(answer(&input, "27,55,33,18,133").is_err());
        println!("{text}");
        Ok(())
    }
}
