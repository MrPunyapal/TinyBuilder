//! Model-free comparison. This module is compiled only by the example tests.
use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Instant,
};

const CONFIRM: Sources = &[
    ("mill-core.txt", include_str!("confirmation/mill-core.txt")),
    (
        "mill-tests.txt",
        include_str!("confirmation/mill-tests.txt"),
    ),
    (
        "orbit-core.txt",
        include_str!("confirmation/orbit-core.txt"),
    ),
    (
        "orbit-tests.txt",
        include_str!("confirmation/orbit-tests.txt"),
    ),
    (
        "harbor-core.txt",
        include_str!("confirmation/harbor-core.txt"),
    ),
    (
        "harbor-tests.txt",
        include_str!("confirmation/harbor-tests.txt"),
    ),
];
const CASES: &str = include_str!("confirmation/cases.json");
const GOLD: &str = include_str!("confirmation/gold.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    lineage: String,
    kind: String,
    query: String,
}
type Span = (String, u64);
type CatalogEntry = (String, String);
type Row = (usize, u64, u64, String, String);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Compact {
    version: u8,
    session: Option<u64>,
    header: Value,
    sources: Vec<CatalogEntry>,
    rows: Vec<Row>,
}

struct Catalog {
    session: u64,
    snapshot: String,
    sources: Vec<CatalogEntry>,
}

impl Catalog {
    fn new(session: u64, worker: &Worker) -> Result<Self, &'static str> {
        if worker.files.len() > 8 {
            return Err("catalog cap");
        }
        let sources: Vec<_> = worker
            .files
            .iter()
            .zip(&worker.file_hashes)
            .map(|((path, _), digest)| (path.to_string(), digest.clone()))
            .collect();
        if sources
            .iter()
            .map(|(path, _)| path)
            .collect::<BTreeSet<_>>()
            .len()
            != sources.len()
        {
            return Err("duplicate paths");
        }
        Ok(Self {
            session,
            snapshot: worker.snapshot.clone(),
            sources,
        })
    }
    fn metadata(&self) -> Value {
        json!({"session":self.session,"snapshot":self.snapshot,"sources":self.sources})
    }
}

// The standalone lab codec is not installed as a wire endpoint. A session
// receiver derives this catalog from its trusted frozen snapshot, not from
// claimed remote metadata. Handle IDs are local, not authentication tokens.
fn encode(mut body: Value, catalog: &Catalog, warm: bool) -> Result<Compact, &'static str> {
    let finding_value = body
        .as_object_mut()
        .ok_or("header")?
        .remove("findings")
        .ok_or("findings")?;
    let findings = finding_value.as_array().ok_or("findings")?;
    if findings.len() > 16 {
        return Err("findings cap");
    }
    let mut sources = if warm {
        Vec::new()
    } else {
        Vec::with_capacity(8)
    };
    let mut rows = Vec::with_capacity(findings.len());
    for f in findings {
        let path = f["path"].as_str().ok_or("path")?;
        let digest = f["content_sha256"].as_str().ok_or("hash")?;
        let k = catalog
            .sources
            .iter()
            .position(|(p, h)| p == path && h == digest)
            .ok_or("source")?;
        let index = if warm {
            k
        } else if let Some(i) = sources.iter().position(|v| v == &catalog.sources[k]) {
            i
        } else {
            sources.push(catalog.sources[k].clone());
            sources.len() - 1
        };
        rows.push((
            index,
            f["start_line"].as_u64().ok_or("start")?,
            f["end_line"].as_u64().ok_or("end")?,
            f["classification"].as_str().ok_or("class")?.into(),
            f["evidence"].as_str().ok_or("text")?.into(),
        ));
    }
    Ok(Compact {
        version: 1,
        session: warm.then_some(catalog.session),
        header: body,
        sources,
        rows,
    })
}

fn expand(input: &[u8], known: &Catalog, scope: &[&str]) -> Result<Value, &'static str> {
    if input.len() >= RESPONSE {
        return Err("compact cap");
    }
    let Strict(raw) = serde_json::from_slice(input).map_err(|_| "invalid compact JSON")?;
    if !raw.is_object() {
        return Err("compact object");
    }
    let mut p: Compact = serde_json::from_value(raw).map_err(|_| "compact shape")?;
    let header = p.header.as_object_mut().ok_or("header")?;
    if p.version != 1
        || p.rows.len() > 16
        || p.sources.len() > 8
        || header.get("snapshot").and_then(Value::as_str) != Some(&known.snapshot)
        || header.contains_key("findings")
    {
        return Err("limits or snapshot");
    }
    let sources = match p.session {
        Some(token) if token == known.session && p.sources.is_empty() => &known.sources,
        Some(_) => return Err("session"),
        None => {
            let mut seen = BTreeSet::new();
            for entry in &p.sources {
                if !known.sources.contains(entry)
                    || !seen.insert(&entry.0)
                    || !scope.contains(&entry.0.as_str())
                {
                    return Err("catalog authority");
                }
            }
            &p.sources
        }
    };
    let mut findings = Vec::new();
    for (id, first, last, class, excerpt) in p.rows {
        let (path, digest) = sources.get(id).ok_or("unknown source")?;
        if !scope.contains(&path.as_str()) || first == 0 || first != last || excerpt.len() > 256 {
            return Err("unauthorized source or span");
        }
        findings.push(
            json!({"path":path,"content_sha256":digest,"start_line":first,
            "end_line":last,"classification":class,"evidence":excerpt}),
        );
    }
    header.insert("findings".into(), json!(findings));
    if bytes(&p.header) >= RESPONSE {
        return Err("expanded cap");
    }
    Ok(p.header)
}

fn bytes(v: &impl Serialize) -> usize {
    serde_json::to_vec(v).unwrap().len()
}
fn framed(v: &impl Serialize) -> usize {
    bytes(v) + 1
}
fn rpc(id: i32, method: &str, params: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
}
fn admit(server: &mut Server, request: &Value) -> Option<Value> {
    server.handle(&serde_json::to_vec(request).unwrap())
}
fn initialized(files: Sources) -> (Server, [usize; 3]) {
    let mut server = Server {
        worker: Worker::new(files),
        state: State::Open,
        input: 0,
        frames: 0,
        ids: Vec::new(),
    };
    let init = rpc(
        1,
        "initialize",
        json!({"protocolVersion":MCP,"capabilities":{},
        "clientInfo":{"name":"simulator","version":"simulation"}}),
    );
    let response = admit(&mut server, &init).unwrap();
    let notice = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
    assert!(admit(&mut server, &notice).is_none());
    let list = rpc(3, "tools/list", json!({}));
    let schema = admit(&mut server, &list).unwrap();
    let schema_object = &schema["result"]["tools"][0]["inputSchema"];
    (
        server,
        [
            framed(&init) + framed(&response) + framed(&notice),
            framed(&list) + framed(&schema),
            bytes(schema_object),
        ],
    )
}
fn args(id: &str, kind: &str, query: &str, snapshot: &str, scope: &[&str]) -> Value {
    json!({"version":1,"task_id":id,"task_type":kind,"question":query,"snapshot":snapshot,
      "paths":scope,"limits":{"files":8,"source_bytes":32768,"findings":16}})
}
fn modeled_reply(id: i32, body: &impl Serialize) -> Value {
    let text = serde_json::to_string(body).unwrap();
    bounded_reply(
        json!(id),
        json!({"content":[{"type":"text","text":text}],"structuredContent":body}),
    )
}
fn verify(body: &Value, files: Sources, scope: &[&str]) -> BTreeSet<Span> {
    let mut actual = BTreeSet::new();
    for finding in body["findings"].as_array().unwrap() {
        let path = finding["path"].as_str().unwrap();
        assert!(scope.contains(&path));
        let src = files.iter().find(|(p, _)| p == &path).unwrap().1;
        let line = finding["start_line"].as_u64().unwrap();
        assert_eq!(finding["end_line"], line);
        assert_eq!(
            finding["evidence"],
            src.lines().nth(line as usize - 1).unwrap()
        );
        assert_eq!(finding["content_sha256"], hash(src.as_bytes()));
        assert!(actual.insert((path.to_owned(), line)));
    }
    actual
}

#[derive(Default, Debug, Clone, PartialEq, Eq)]
struct Measures {
    direct: usize,
    direct_compact: usize,
    a: usize,
    b: usize,
    c: usize,
    request: usize,
    canonical: usize,
    status_fallback: usize,
    text_fallback: usize,
    framing: usize,
    rpc_a: usize,
    identity: usize,
    citations: usize,
    accounting_limits: usize,
    inspected: usize,
    excerpts: usize,
}

fn suite(
    files: Sources,
    cases: &[Case],
    gold: &BTreeMap<String, BTreeSet<Span>>,
    n: usize,
    cold_each: bool,
) -> (Measures, Vec<String>, Vec<usize>) {
    let (mut server, init) = initialized(files);
    let mut catalog = Catalog::new(1, &server.worker).unwrap();
    let mut direct = Worker::new(files);
    let mut m = Measures::default();
    let mut failure = Vec::new();
    let mut overhead = Vec::new();
    let mut setup = [0; 4];
    let mut time = [0; 3];
    for (i, case) in cases.iter().take(n).enumerate() {
        if i == 0 || cold_each {
            if i != 0 {
                server = initialized(files).0;
                direct = Worker::new(files);
                catalog = Catalog::new(i as u64 + 1, &server.worker).unwrap();
            }
            setup[0] += init[0];
            setup[1] += init[1];
            setup[2] += init[2];
            setup[3] += framed(&catalog.metadata());
        }
        let scope: Vec<_> = files
            .iter()
            .map(|(path, _)| *path)
            .filter(|p| case.lineage.is_empty() || p.starts_with(&case.lineage))
            .collect();
        let req = args(&case.id, &case.kind, &case.query, &catalog.snapshot, &scope);
        let id = 10 + i as i32;
        let wire = rpc(id, "tools/call", json!({"name":TOOL,"arguments":req}));
        let start = Instant::now();
        let d = serde_json::to_value(direct.inspect(req.clone(), || false).unwrap()).unwrap();
        time[0] += start.elapsed().as_nanos();
        let start = Instant::now();
        let a = admit(&mut server, &wire).unwrap();
        time[1] += start.elapsed().as_nanos();
        let body = &a["result"]["structuredContent"];
        assert_eq!(
            serde_json::from_str::<Value>(a["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap(),
            *body
        );
        assert_eq!(d, *body);
        let expected = &gold[&case.id];
        let actual = verify(body, files, &scope);
        if &actual != expected
            || body["status"]
                != if expected.is_empty() {
                    "abstained"
                } else {
                    "completed"
                }
        {
            failure.push(format!(
                "{} expected {:?}, got {:?} ({})",
                case.id, expected, actual, body["status"]
            ));
        }
        let start = Instant::now();
        let b = encode(body.clone(), &catalog, false).unwrap();
        let c = encode(body.clone(), &catalog, true).unwrap();
        for compact in [&b, &c] {
            let encoded = serde_json::to_vec(compact).unwrap();
            let reply = modeled_reply(id, compact);
            assert!(reply.get("error").is_none());
            let fallback = reply["result"]["content"][0]["text"].as_str().unwrap();
            assert_eq!(
                expand(fallback.as_bytes(), &catalog, &scope).unwrap(),
                *body
            );
            assert_eq!(expand(&encoded, &catalog, &scope).unwrap(), *body);
        }
        time[2] += start.elapsed().as_nanos();

        let ar = framed(&a);
        let call = framed(&wire);
        let d_bytes = framed(&req) + framed(&d);
        m.direct += d_bytes;
        m.direct_compact += framed(&req) + framed(&b);
        m.a += call + ar;
        m.b += call + framed(&modeled_reply(id, &b));
        let current = call + framed(&modeled_reply(id, &c));
        m.c += current;
        let cold = usize::from(i == 0 || cold_each);
        let a_setup = cold * (init[0] + init[1]);
        let c_setup = cold * framed(&catalog.metadata());
        overhead.push((10000 * (current + a_setup + c_setup)) / d_bytes);
        m.request += bytes(&req);
        m.canonical += bytes(body);
        m.status_fallback += bytes(&body["status"]);
        m.text_fallback += bytes(&a["result"]["content"][0]["text"]);
        m.framing += 2;
        m.rpc_a += bytes(&wire) + bytes(&a)
            - bytes(&req)
            - bytes(body)
            - bytes(&a["result"]["content"][0]["text"]);
        m.identity += bytes(&body["snapshot"]) + bytes(&body["task_id"]);
        m.citations += bytes(&body["findings"]);
        m.accounting_limits += bytes(&body["accounting"]) + bytes(&body["limitations"]);
        m.inspected += body["accounting"]["source_bytes"].as_u64().unwrap() as usize;
        m.excerpts += body["findings"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["evidence"].as_str().unwrap().len())
            .sum::<usize>();
    }
    assert_eq!(
        m.a,
        m.request + m.canonical + m.text_fallback + m.rpc_a + m.framing
    );
    m.a += setup[0] + setup[1];
    m.b += setup[0] + setup[1];
    m.c += setup[0] + setup[1] + setup[3];
    // Session dictionary bytes are both wire and client-local state in this
    // model; the supervisor projection is the canonical outcome once.
    let a_lookup = framed(&catalog.metadata());
    println!("n={n} cold_each={cold_each} setup={setup:?} catalog_bytes={a_lookup} time_ns={time:?} {m:?}");
    (m, failure, overhead)
}

fn frozen_confirmation() -> (Vec<Case>, BTreeMap<String, BTreeSet<Span>>) {
    assert_eq!(
        snapshot_for(CONFIRM),
        "41db5efe95d1e6b00b9aa509c2fefac6803b03897608e2306ab123d455449178"
    );
    assert_eq!(
        hash(CASES.as_bytes()),
        "449eef8bf2d0b98515dd783898a87631b6018e618488223da7260631e0d5b9db"
    );
    assert_eq!(
        hash(GOLD.as_bytes()),
        "db5f94deb7477d4ef26ec08cf2065a3c133d66f878b3ecbe09bf02c911e437f5"
    );
    let cases: Vec<Case> = serde_json::from_str(CASES).unwrap();
    let gold: BTreeMap<String, BTreeSet<Span>> = serde_json::from_str(GOLD).unwrap();
    assert_eq!(cases.len(), 28);
    assert_eq!(gold.len(), 28);
    (cases, gold)
}

#[test]
fn paired_representation_and_session_benchmark() {
    let old: Vec<(String, String, String, u64)> =
        serde_json::from_str(include_str!("../manifest.json")).unwrap();
    let mut cases = Vec::new();
    let mut gold = BTreeMap::new();
    for (i, (kind, query, path, line)) in old.into_iter().enumerate() {
        let id = format!("f{i:02}");
        gold.insert(id.clone(), BTreeSet::from([(path, line)]));
        cases.push(Case {
            id,
            lineage: String::new(),
            kind,
            query,
        });
    }
    let (original, original_misses, _) = suite(FILES, &cases, &gold, 12, false);
    assert!(original_misses.is_empty());
    assert_eq!(
        [original.direct, original.a, original.b, original.c],
        [9610, 20836, 20164, 18466]
    );
    let (cases, gold) = frozen_confirmation();
    for n in [1, 4, 12, 24] {
        for cold in [true, false] {
            let (metrics, _, _) = suite(CONFIRM, &cases, &gold, n, cold);
            if n == 24 && !cold {
                assert_eq!(
                    [
                        metrics.direct,
                        metrics.direct_compact,
                        metrics.a,
                        metrics.b,
                        metrics.c
                    ],
                    [19911, 19057, 41464, 39632, 35737]
                );
            }
        }
    }
    let (result, failures, mut proportions) = suite(CONFIRM, &cases, &gold, 28, false);
    let (again, failures_again, ratios_again) = suite(CONFIRM, &cases, &gold, 28, false);
    assert_eq!(
        (&result, &failures, &proportions),
        (&again, &failures_again, &ratios_again)
    );
    proportions.truncate(24);
    proportions.sort_unstable();
    let median_bp = (proportions[11] + proportions[12]) / 2;
    println!(
        "confirmation snapshot={} failures={failures:?} c_vs_direct_median_bp={median_bp}",
        snapshot_for(CONFIRM)
    );
    assert!(!failures.iter().any(|f| f.starts_with('a')));
    assert_eq!(failures.len(), 2);
    assert!(failures[0].starts_with("o3 ") && failures[1].starts_with("o7 "));
}

#[test]
fn rejects_forged_reference_and_resource_controls() {
    let (mut server, _) = initialized(CONFIRM);
    let scope = ["mill-core.txt", "mill-tests.txt"];
    let catalog = Catalog::new(1, &server.worker).unwrap();
    let ask =
        |snapshot: &str, paths: &[&str]| args("case", "locate_source", "siloDry", snapshot, paths);
    let call = |id, req| rpc(id, "tools/call", json!({"name":TOOL,"arguments":req}));
    let initialized_hashes = server.worker.fixture_hashes;
    assert_eq!(initialized_hashes, 12);
    for id in 10..14 {
        let req = if id % 2 == 0 {
            ask("stale", &scope)
        } else {
            ask(&catalog.snapshot, &[".env"])
        };
        let response = admit(&mut server, &call(id, req)).unwrap();
        assert_eq!(response["result"]["structuredContent"]["status"], "denied");
        assert_eq!(server.worker.source, 0);
        assert_eq!(server.worker.fixture_traversals, 0);
        assert_eq!(server.worker.fixture_hashes, initialized_hashes);
    }
    let result = admit(&mut server, &call(14, ask(&catalog.snapshot, &scope))).unwrap();
    assert_eq!(server.worker.fixture_traversals, 2);
    assert_eq!(server.worker.fixture_hashes, initialized_hashes);
    let body = result["result"]["structuredContent"].clone();
    let local = encode(body.clone(), &catalog, false).unwrap();
    let warm = encode(body.clone(), &catalog, true).unwrap();
    let wire = serde_json::to_vec(&warm).unwrap();
    assert_eq!(expand(&wire, &catalog, &scope).unwrap(), body);
    assert!(expand(&wire, &Catalog::new(2, &server.worker).unwrap(), &scope).is_err());
    assert!(expand(&wire, &catalog, &["mill-tests.txt"]).is_err());
    assert!(expand(&wire, &Catalog::new(1, &Worker::default()).unwrap(), &scope).is_err());
    let mut v = serde_json::to_value(&warm).unwrap();
    v["rows"][0][0] = json!(999);
    assert!(expand(&serde_json::to_vec(&v).unwrap(), &catalog, &scope).is_err());
    for change in ["duplicate", "missing", "forged", "oversized"] {
        let mut v = serde_json::to_value(&local).unwrap();
        let sources = v["sources"].as_array_mut().unwrap();
        match change {
            "duplicate" => sources.push(sources[0].clone()),
            "missing" => sources.clear(),
            "forged" => sources[0][1] = json!("forged"),
            "oversized" => sources.resize(9, json!(["nothing", "nothing"])),
            _ => unreachable!(),
        }
        assert!(
            expand(&serde_json::to_vec(&v).unwrap(), &catalog, &scope).is_err(),
            "{change}"
        );
    }
    assert!(expand(br#"{"version":1,"\u0076ersion":1}"#, &catalog, &scope).is_err());
    assert!(expand(&vec![b' '; RESPONSE], &catalog, &scope).is_err());
    let mut expanded = serde_json::to_value(&warm).unwrap();
    let template = expanded["rows"][0].clone();
    let mut row = template;
    row[3] = json!("x".repeat(410));
    expanded["rows"] = json!(vec![row; 16]);
    let wire = serde_json::to_vec(&expanded).unwrap();
    assert!(wire.len() < RESPONSE);
    assert!(expand(&wire, &catalog, &scope).is_err());
    let oversized = json!("x".repeat(RESPONSE));
    assert_eq!(modeled_reply(15, &oversized)["error"]["code"], -32603);
    let mut worker = Worker::new(CONFIRM);
    let cancelled = worker
        .inspect(ask(&catalog.snapshot, &scope), || true)
        .unwrap();
    assert_eq!(cancelled.status, "cancelled");
    assert_eq!(worker.source, 0);
    assert_eq!(
        admit(&mut server, &call(14, ask(&catalog.snapshot, &scope))).unwrap()["error"]["code"],
        -32600
    );
    assert!(server.handle(&vec![b'x'; FRAME + 1]).is_some());
    assert!(admit(&mut server, &call(16, ask(&catalog.snapshot, &scope))).is_none());
}

#[test]
fn development_probes_for_retrieval_changes() {
    // Separate development strings. This probe is deliberately not connected
    // to the frozen confirmation worker or to the production fixture matcher.
    fn simple_code(line: &str) -> Option<String> {
        if line.contains(['\\', '\'', '`']) {
            return None;
        }
        let parts: Vec<_> = line.split('"').collect();
        if parts.len() % 2 == 0 {
            return None;
        }
        Some(
            parts
                .iter()
                .step_by(2)
                .copied()
                .collect::<Vec<_>>()
                .join(" "),
        )
    }
    let probes = [
        ("function ping() { return label(); }", true),
        ("function log() { return \"label\"; }", false),
        ("test(\"sample\", () => { expect(label()); });", false),
        ("// label", false),
    ];
    let mut existing = 0;
    let mut proposal = 0;
    for (line, expected) in probes {
        existing +=
            usize::from(match_line(Kind::TraceRelationships, "label", line).is_some() == expected);
        let matched = simple_code(line).is_some_and(|code| {
            !code.trim_start().starts_with("test(")
                && match_line(Kind::TraceRelationships, "label", &code).is_some()
        });
        proposal += usize::from(matched == expected);
    }
    assert_eq!((existing, proposal), (2, 4));
    // A double-quote mask cannot distinguish template interpolation, escaped
    // strings, or framework aliases. Record the abstention and defer adoption.
    assert!(simple_code("function f() { return `x ${label()}`; }").is_none());
    assert!(match_line(Kind::FindTests, "label", "test(\"ok\", () => label());").is_none());
    assert!(match_line(Kind::LocateSource, "TideMark", "fn tide_mark() {}").is_none());
}

#[test]
fn catalog_bounds_are_independent_of_client_claims() {
    static DUPLICATE: &[(&str, &str)] = &[("a", "first"), ("a", "second")];
    static TOO_MANY: &[(&str, &str)] = &[
        ("a", ""),
        ("b", ""),
        ("c", ""),
        ("d", ""),
        ("e", ""),
        ("f", ""),
        ("g", ""),
        ("h", ""),
        ("i", ""),
    ];
    assert!(Catalog::new(1, &Worker::new(DUPLICATE)).is_err());
    assert!(Catalog::new(1, &Worker::new(TOO_MANY)).is_err());
}

#[test]
fn explain_historical_payload_delta() {
    let (mut server, setup) = initialized(FILES);
    let cases: Vec<(String, String, String, usize)> =
        serde_json::from_str(include_str!("../manifest.json")).unwrap();
    let scope: Vec<_> = FILES.iter().map(|(path, _)| *path).collect();
    let mut fallback = 0;
    let mut ids = 0;
    let mut current = setup[0] + setup[1];
    for (i, (kind, symbol, _, _)) in cases.iter().enumerate() {
        let id = 10 + i as i32;
        let request = args("trial", kind, symbol, &server.worker.snapshot, &scope);
        let frame = rpc(id, "tools/call", json!({"name":TOOL,"arguments":request}));
        let response = admit(&mut server, &frame).unwrap();
        let body = &response["result"]["structuredContent"];
        let text = &response["result"]["content"][0]["text"];
        fallback += bytes(text) - bytes(&body["status"]);
        ids += 2 * (id.to_string().len() - "2".len());
        current += framed(&frame) + framed(&response);
    }
    // The earlier documented setup cost is measurement evidence, not an
    // execution of an old binary. Reconstruct only its serialized delta.
    let discovery_change = setup[0] + setup[1] - 1457;
    assert_eq!(
        (current, fallback, ids, discovery_change),
        (20908, 7014, 24, 199)
    );
    assert_eq!(current - fallback - ids - discovery_change, 13671);
}
