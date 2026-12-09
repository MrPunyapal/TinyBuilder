use serde::{
    de::{self, MapAccess, SeqAccess, Visitor},
    Deserialize, Serialize,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fmt,
    io::{self, BufRead, Write},
};

const TOOL: &str = "tinybuilder_inspect_repository";
const MCP: &str = "2025-06-18";
const FRAME: usize = 16 * 1024;
const RESPONSE: usize = 8 * 1024;
const SESSION_INPUT: usize = 16 * FRAME;
const SESSION_SOURCE: usize = 4 * 32768;
const SESSION_FRAMES: usize = 64;

// The executable owns the complete allowlist. File names in a request are keys,
// never filesystem paths. Fixture definitions are intentionally inert strings.
const FILES: &[(&str, &str)] = &[
    ("number.rs", include_str!("number.fixture")),
    ("message.js", include_str!("message.fixture")),
    ("prefix.rb", include_str!("prefix.fixture")),
];

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[cfg(test)]
fn snapshot() -> String {
    snapshot_for(FILES)
}

type Sources = &'static [(&'static str, &'static str)];

fn snapshot_for(files: Sources) -> String {
    let mut digest = Sha256::new();
    for (path, source) in files {
        // Include lengths so concatenated inputs cannot alias.
        for bytes in [path.as_bytes(), source.as_bytes()] {
            digest.update((bytes.len() as u64).to_be_bytes());
            digest.update(bytes);
        }
    }
    format!("{:x}", digest.finalize())
}

struct Strict(Value);
impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct JsonVisitor;
        impl<'de> Visitor<'de> for JsonVisitor {
            type Value = Strict;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("JSON without duplicate keys")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Strict, A::Error> {
                let mut map = serde_json::Map::new();
                while let Some((key, Strict(value))) = a.next_entry::<String, Strict>()? {
                    if map.insert(key, value).is_some() {
                        return Err(de::Error::custom("duplicate key"));
                    }
                }
                Ok(Strict(Value::Object(map)))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Strict, A::Error> {
                let mut values = Vec::new();
                while let Some(Strict(value)) = a.next_element()? {
                    values.push(value);
                }
                Ok(Strict(Value::Array(values)))
            }
            fn visit_bool<E: de::Error>(self, v: bool) -> Result<Strict, E> {
                Ok(Strict(json!(v)))
            }
            fn visit_unit<E: de::Error>(self) -> Result<Strict, E> {
                Ok(Strict(Value::Null))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Strict, E> {
                Ok(Strict(json!(v)))
            }
            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Strict, E> {
                Ok(Strict(json!(v)))
            }
            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Strict, E> {
                Ok(Strict(json!(v)))
            }
            fn visit_f64<E: de::Error>(self, v: f64) -> Result<Strict, E> {
                Ok(Strict(json!(v)))
            }
        }
        d.deserialize_any(JsonVisitor)
    }
}

#[derive(Debug, Copy, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Kind {
    LocateSource,
    TraceRelationships,
    ExplainBehavior,
    FindTests,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Limits {
    files: usize,
    source_bytes: usize,
    findings: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: u32,
    task_id: String,
    task_type: Kind,
    question: String,
    snapshot: String,
    paths: Vec<String>,
    limits: Limits,
}

#[derive(Serialize)]
struct Finding {
    path: &'static str,
    start_line: usize,
    end_line: usize,
    content_sha256: String,
    evidence: String,
    classification: &'static str,
}

#[derive(Default, Serialize)]
struct Accounting {
    files: usize,
    source_bytes: usize,
}

#[derive(Serialize)]
struct Outcome {
    task_id: String,
    snapshot: String,
    status: &'static str,
    limitations: &'static str,
    findings: Vec<Finding>,
    accounting: Accounting,
    backend: &'static str,
    model_free: bool,
}

fn match_line(kind: Kind, symbol: &str, line: &str) -> Option<&'static str> {
    let line = line.trim();
    if line.starts_with("//") || line.starts_with("# ") {
        return None;
    }
    let tokens = line.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_');
    let exact_token = tokens
        .filter(|part| !part.is_empty())
        .any(|part| part == symbol);
    let definition = ["fn ", "function ", "def "].iter().any(|prefix| {
        line.strip_prefix(prefix).is_some_and(|rest| {
            rest.split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
                .next()
                == Some(symbol)
        })
    });
    let is_test = line.starts_with("#[test]") || line.starts_with("def test_");
    // This deliberately recognizes only a single-line literal return form.
    let literal = line
        .split_once('{')
        .or_else(|| line.split_once(';'))
        .is_some_and(|(_, tail)| {
            let value = tail.split(['}', ';']).next().unwrap_or("").trim();
            let value = value.strip_prefix("return ").unwrap_or(value);
            !value.is_empty()
                && (value.bytes().all(|byte| byte.is_ascii_digit())
                    || (value.starts_with('"')
                        && value.ends_with('"')
                        && value.len() >= 2
                        && !value[1..value.len() - 1].contains(['"', '\\'])))
        });
    match kind {
        Kind::LocateSource if definition => Some("syntactic_definition"),
        Kind::TraceRelationships if exact_token && !definition && !is_test => {
            Some("heuristic_reference")
        }
        Kind::ExplainBehavior if definition && literal => Some("syntactic_literal_return"),
        Kind::FindTests if is_test && exact_token => Some("heuristic_test_reference"),
        _ => None,
    }
}

struct Worker {
    files: Sources,
    source: usize,
    snapshot: String,
    file_hashes: Vec<String>,
    #[cfg(test)]
    fixture_traversals: usize,
    #[cfg(test)]
    fixture_hashes: usize,
}

impl Default for Worker {
    fn default() -> Self {
        Self::new(FILES)
    }
}

impl Worker {
    fn new(files: Sources) -> Self {
        Self {
            files,
            source: 0,
            snapshot: snapshot_for(files),
            #[cfg(test)]
            fixture_traversals: 0,
            #[cfg(test)]
            fixture_hashes: files.len() * 2,
            file_hashes: files
                .iter()
                .map(|(_, source)| hash(source.as_bytes()))
                .collect(),
        }
    }

    fn inspect(&mut self, raw: Value, cancelled: impl Fn() -> bool) -> Option<Outcome> {
        if !raw.is_object() || !raw.get("limits")?.is_object() {
            return None;
        }
        let request: Request = serde_json::from_value(raw).ok()?;
        if request.version != 1
            || request.task_id.is_empty()
            || request.task_id.len() > 64
            || request.question.is_empty()
            || request.question.len() > 2048
            || request.paths.is_empty()
            || request.paths.len() > 8
            || request.limits.files == 0
            || request.limits.source_bytes == 0
            || request.limits.findings == 0
        {
            return None;
        }
        let mut answer = Outcome {
            task_id: request.task_id,
            snapshot: self.snapshot.clone(),
            status: "denied",
            limitations: "snapshot or requested scope is unauthorized",
            findings: Vec::new(),
            accounting: Accounting::default(),
            backend: "fixture-syntax-v1",
            model_free: true,
        };
        if request.snapshot != answer.snapshot
            || request.paths.iter().enumerate().any(|(i, path)| {
                request.paths[..i].contains(path)
                    || !self.files.iter().any(|(allowed, _)| *allowed == path)
            })
        {
            return Some(answer);
        }
        let symbol = request.question.as_str();
        if !symbol
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            || symbol.len() > 80
            || !symbol
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            answer.status = "abstained";
            answer.limitations = "only a single ASCII identifier is supported";
            return Some(answer);
        }
        answer.status = "abstained";
        answer.limitations =
            "fixture syntax and lexical references only; no semantic or exhaustive analysis";
        for ((path, source), digest) in self.files.iter().zip(&self.file_hashes) {
            if !request.paths.iter().any(|requested| requested == path) {
                continue;
            }
            let next_session = self.source.checked_add(source.len());
            let next_task = answer.accounting.source_bytes.checked_add(source.len());
            if cancelled() {
                answer.status = "cancelled";
                answer.findings.clear();
                break;
            }
            if answer.accounting.files >= request.limits.files.min(8)
                || next_session.is_none_or(|n| n > SESSION_SOURCE)
                || next_task.is_none_or(|n| n > request.limits.source_bytes.min(32768))
            {
                answer.status = "abstained";
                answer.limitations = "inspection budget exhausted";
                answer.findings.clear();
                break;
            }
            self.source = next_session.unwrap();
            answer.accounting.source_bytes = next_task.unwrap();
            answer.accounting.files += 1;
            #[cfg(test)]
            {
                self.fixture_traversals += 1;
            }
            for (i, line) in source.lines().enumerate() {
                if cancelled() {
                    answer.status = "cancelled";
                    answer.findings.clear();
                    return Some(answer);
                }
                if let Some(classification) = match_line(request.task_type, symbol, line) {
                    if line.len() > 256 || answer.findings.len() >= request.limits.findings.min(16)
                    {
                        answer.status = "abstained";
                        answer.limitations = "evidence budget exhausted";
                        answer.findings.clear();
                        return Some(answer);
                    }
                    answer.status = "completed";
                    answer.findings.push(Finding {
                        path,
                        start_line: i + 1,
                        end_line: i + 1,
                        content_sha256: digest.clone(),
                        evidence: line.to_owned(),
                        classification,
                    });
                }
            }
        }
        Some(answer)
    }
}

#[derive(Default, PartialEq, Eq)]
enum State {
    #[default]
    Open,
    Initializing,
    Ready,
    Closed,
}
#[derive(Default)]
struct Server {
    worker: Worker,
    state: State,
    input: usize,
    frames: usize,
    ids: Vec<Value>,
}

fn error(id: Value, code: i32, message: &'static str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

fn tool_schema(snapshot: &str, files: Sources) -> Value {
    let counter = json!({"type":"integer","minimum":1});
    json!({"name":TOOL, "description":"Inspect only the embedded public fixture snapshot",
    "annotations":{"readOnlyHint":true},
    "inputSchema":{"type":"object","additionalProperties":false,
        "required":["version","task_id","task_type","question","snapshot","paths","limits"],
        "properties":{
            "version":{"type":"integer","const":1},"task_id":{"type":"string","minLength":1,"maxLength":64,"description":"UTF-8 input cap is 64 bytes."},
            "task_type":{"enum":["locate_source","trace_relationships","explain_behavior","find_tests"]},
            "question":{"type":"string","minLength":1,"maxLength":2048,"description":"UTF-8 input cap is 2048 bytes; inspection supports a single ASCII identifier up to 80 bytes."},
            "snapshot":{"const":snapshot},
            "paths":{"type":"array","minItems":1,"maxItems":8,"uniqueItems":true,
                "items":{"enum":files.iter().map(|(path,_)|path).collect::<Vec<_>>()}},
            "limits":{"type":"object","additionalProperties":false,"required":["files","source_bytes","findings"],
                "properties":{"files":counter,"source_bytes":counter,"findings":counter}}
        }
    }})
}

impl Server {
    fn handle(&mut self, input: &[u8]) -> Option<Value> {
        if self.state == State::Closed {
            return None;
        }
        self.frames += 1;
        self.input = self.input.saturating_add(input.len());
        if input.len() > FRAME || self.input > SESSION_INPUT || self.frames > SESSION_FRAMES {
            self.state = State::Closed;
            return Some(error(
                Value::Null,
                -32600,
                "frame or session budget exceeded",
            ));
        }
        let raw = match serde_json::from_slice::<Strict>(input) {
            Ok(Strict(v)) => v,
            Err(_) => return Some(error(Value::Null, -32700, "invalid JSON")),
        };
        let Some(obj) = raw.as_object() else {
            return Some(error(Value::Null, -32600, "expected object"));
        };
        let id = obj.get("id").cloned().unwrap_or(Value::Null);
        let notification = !obj.contains_key("id");
        let valid_id = id.as_str().is_some_and(|s| s.len() <= 96) || id.as_i64().is_some();
        if obj
            .keys()
            .any(|k| !matches!(k.as_str(), "jsonrpc" | "id" | "method" | "params"))
            || raw["jsonrpc"] != "2.0"
            || !notification && !valid_id
            || obj.get("params").is_some_and(|p| !p.is_object())
        {
            return Some(error(Value::Null, -32600, "invalid envelope"));
        }
        let Some(method) = raw["method"].as_str() else {
            return Some(error(id, -32600, "missing method"));
        };
        if notification {
            if method == "notifications/initialized" && self.state == State::Initializing {
                self.state = State::Ready;
            }
            // Calls are synchronous. A cancel received here cannot refer to an active call.
            return None;
        }
        if self.ids.contains(&id) {
            return Some(error(id, -32600, "request ID already used"));
        }
        // The frame budget also bounds the number of tracked IDs.
        self.ids.push(id.clone());
        let result = match method {
            "initialize" if self.state == State::Open => {
                let params = &raw["params"];
                if params["protocolVersion"].as_str().is_none()
                    || !params["capabilities"].is_object()
                    || params["clientInfo"]["name"].as_str().is_none()
                    || params["clientInfo"]["version"].as_str().is_none()
                {
                    return Some(error(id, -32602, "invalid initialization"));
                }
                self.state = State::Initializing;
                json!({"protocolVersion":MCP,"capabilities":{"tools":{}},
                    "serverInfo":{"name":"tinybuilder-fixture-inspection","version":"0.1"}})
            }
            "ping" => json!({}),
            "tools/list" if self.state == State::Ready => {
                json!({"tools":[tool_schema(&self.worker.snapshot, self.worker.files)]})
            }
            "tools/call" if self.state == State::Ready => {
                let params = &raw["params"];
                if !params.as_object().is_some_and(|p| {
                    p.contains_key("arguments")
                        && p.keys()
                            .all(|k| matches!(k.as_str(), "name" | "arguments" | "_meta"))
                        && p.get("_meta").is_none_or(Value::is_object)
                }) {
                    return Some(error(id, -32602, "invalid tool parameters"));
                }
                if params["name"] != TOOL {
                    return Some(error(id, -32602, "unknown tool"));
                }
                let Some(outcome) = self.worker.inspect(params["arguments"].clone(), || false)
                else {
                    return Some(error(id, -32602, "invalid arguments"));
                };
                let text = serde_json::to_string(&outcome).ok()?;
                json!({"content":[{"type":"text","text":text}],"structuredContent":outcome})
            }
            "initialize" | "tools/list" | "tools/call" => {
                return Some(error(id, -32600, "invalid lifecycle state"))
            }
            _ => return Some(error(id, -32601, "unknown method")),
        };
        Some(bounded_reply(id, result))
    }
}

fn bounded_reply(id: Value, result: Value) -> Value {
    let reply = json!({"jsonrpc":"2.0","id":id,"result":result});
    if serde_json::to_vec(&reply).is_ok_and(|bytes| bytes.len() < RESPONSE) {
        reply
    } else {
        error(id, -32603, "response budget exceeded")
    }
}

fn serve(mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut server = Server::default();
    let mut frame = Vec::with_capacity(FRAME);
    loop {
        let available = input.fill_buf()?;
        if available.is_empty() {
            break;
        }
        let newline = available.iter().position(|b| *b == b'\n');
        let len = newline.map_or(available.len(), |i| i + 1);
        if len > FRAME - frame.len() {
            serde_json::to_writer(&mut output, &error(Value::Null, -32600, "oversized frame"))?;
            output.write_all(b"\n")?;
            output.flush()?;
            break;
        }
        frame.extend_from_slice(&available[..len]);
        input.consume(len);
        if newline.is_some() {
            if let Some(reply) = server.handle(&frame) {
                serde_json::to_writer(&mut output, &reply)?;
                output.write_all(b"\n")?;
                output.flush()?;
            }
            frame.clear();
            if server.state == State::Closed {
                break;
            }
        }
    }
    // A partial frame at EOF is discarded without executing a task.
    Ok(())
}

pub fn main() -> io::Result<()> {
    if std::env::args_os().len() != 1 {
        eprintln!("This experimental worker only accepts its embedded fixture snapshot.");
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unexpected arguments",
        ));
    }
    serve(io::stdin().lock(), io::stdout().lock())
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
#[path = "phase52/experiment.rs"]
mod phase52;

#[cfg(test)]
#[path = "phase53/pilot.rs"]
mod phase53;
