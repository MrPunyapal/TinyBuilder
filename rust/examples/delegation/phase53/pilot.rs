//! Test-only supervisor simulator. Frozen gold is read only by the scorer.
use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Instant,
};

const MAX_BYTES: usize = 32768;
const MAX_FILES: usize = 8;
const PROJECTED_CAP: usize = 128;
const SOURCES_JSON: &str = include_str!("frozen/sources.json");
const CASES: &str = include_str!("frozen/cases.json");
const GOLD: &str = include_str!("frozen/gold.json");
type Span = (String, usize);
type Answer = (String, BTreeSet<Span>);

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: String,
    corpus: String,
    band: String,
    kind: String,
    q: String,
    paths: Vec<String>,
    control: String,
}
#[derive(Deserialize)]
struct Gold {
    status: String,
    evidence: BTreeSet<Span>,
}

#[derive(Default, Clone, Debug, Serialize, PartialEq, Eq)]
struct Cost {
    calls: usize,
    search: usize,
    read: usize,
    delegated: usize,
    verification: usize,
    recovery: usize,
    deferred_fetch: usize,
    routed: usize,
    files: usize,
    source: usize,
    logical_admissions: usize,
    request_validations: usize,
    internal_scans: usize,
    serializations: usize,
    wire: usize,
    host: usize,
    projected: usize,
    setup: usize,
    initialization_hashes: usize,
    initialization_source_bytes: usize,
    projected_findings: usize,
    omitted_findings: usize,
    retained_body_peak: usize,
    schema_once: usize,
    schema_each: usize,
    integrity_failures: usize,
    #[serde(skip)]
    source_ceiling: Option<usize>,
    frame_digest: Option<String>,
}
impl Cost {
    fn source_ceiling(&self) -> usize {
        self.source_ceiling.unwrap_or(MAX_BYTES).min(MAX_BYTES)
    }

    fn charge_source(&mut self, bytes: usize) -> bool {
        let Some(next) = self.source.checked_add(bytes) else {
            return false;
        };
        if self.files >= MAX_FILES || next > self.source_ceiling() {
            return false;
        }
        self.files += 1;
        self.source = next;
        self.logical_admissions += 1;
        true
    }
}
fn allowed(case: &Case, worker: &Worker, requested_snapshot: &str) -> bool {
    requested_snapshot == worker.snapshot
        && !case.paths.is_empty()
        && case.paths.len() <= MAX_FILES
        && case.paths.iter().collect::<BTreeSet<_>>().len() == case.paths.len()
        && case
            .paths
            .iter()
            .all(|p| worker.files.iter().any(|(path, _)| path == p))
}
fn requested_snapshot<'a>(case: &Case, worker: &'a Worker) -> &'a str {
    if case.control == "stale" {
        "substituted"
    } else {
        &worker.snapshot
    }
}
fn identifier(q: &str) -> bool {
    q.len() <= 80
        && q.bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && q.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn route(case: &Case, worker: &Worker, snapshot: &str) -> bool {
    allowed(case, worker, snapshot)
        && case.band == "moderate"
        && case.paths.len() == 6
        && identifier(&case.q)
        && matches!(
            case.kind.as_str(),
            "trace_relationships" | "explain_behavior" | "find_tests"
        )
}

fn is_comment(line: &str) -> bool {
    line.starts_with("//") || line.starts_with("# ")
}
fn is_test(line: &str) -> bool {
    line.starts_with("#[test]") || line.starts_with("def test_") || line.starts_with("test(")
}
fn found_token(line: &str, symbol: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|x| x == symbol)
}
// Direct baselines use a conservative bounded lexical filter independently of
// the delegated matcher. Unknown string forms are not claimed as references.
fn reference(line: &str, symbol: &str) -> bool {
    if line.contains(['\\', '\'', '`']) {
        return false;
    }
    let segments: Vec<_> = line.split('"').collect();
    segments.len() % 2 == 1 && segments.iter().step_by(2).any(|s| found_token(s, symbol))
}
fn relevant(case: &Case, line: &str) -> bool {
    let line = line.trim();
    if is_comment(line) {
        return false;
    }
    match case.kind.as_str() {
        "locate_source" => match_line(Kind::LocateSource, &case.q, line).is_some(),
        "trace_relationships" => {
            !is_test(line)
                && reference(line, &case.q)
                && match_line(Kind::LocateSource, &case.q, line).is_none()
        }
        "explain_behavior" => match_line(Kind::ExplainBehavior, &case.q, line).is_some(),
        "find_tests" => is_test(line) && reference(line, &case.q),
        _ => false,
    }
}
fn authorized_files<'a>(
    case: &'a Case,
    worker: &'a Worker,
) -> impl Iterator<Item = (usize, &'static str, &'static str)> + 'a {
    worker
        .files
        .iter()
        .enumerate()
        .filter(|(_, (p, _))| case.paths.iter().any(|a| a == p))
        .map(|(i, (p, s))| (i, *p, *s))
}
fn finding(worker: &Worker, file: usize, path: &str, row: usize, line: &str) -> Value {
    json!({"path":path,"start_line":row+1,"end_line":row+1,
        "content_sha256":worker.file_hashes[file],"evidence":line})
}
fn empty(status: &str) -> Answer {
    (status.into(), BTreeSet::new())
}
fn byte_len(v: &Value) -> usize {
    serde_json::to_vec(v).unwrap().len()
}

fn result(case: &Case, worker: &Worker, status: &str, findings: Vec<Value>) -> Value {
    json!({"task_id":case.id,"snapshot":worker.snapshot,"status":status,"findings":findings,
        "limitations":"bounded lexical fixture inspection"})
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    Incomplete,
    Integrity,
    Unverified,
}

fn bound_identity(case: &Case, worker: &Worker, value: &Value) -> Result<(), Fault> {
    if !allowed(case, worker, requested_snapshot(case, worker))
        || value["snapshot"] != worker.snapshot
        || value["task_id"] != case.id
    {
        return Err(Fault::Integrity);
    }
    Ok(())
}

// Verification charges a logical admission per distinct file. Looking up
// additional lines within the same fixture may perform more in-memory work.
fn verify(case: &Case, worker: &Worker, value: &Value, cost: &mut Cost) -> Result<Answer, Fault> {
    cost.request_validations += 1;
    bound_identity(case, worker, value)?;
    let status = value["status"].as_str().ok_or(Fault::Integrity)?;
    let findings = value["findings"].as_array().ok_or(Fault::Integrity)?;
    if value["limitations"].as_str().is_none() || findings.len() > 16 {
        return Err(Fault::Integrity);
    }
    if status != "completed" {
        return if status == "abstained" && findings.is_empty() {
            Ok(empty(status))
        } else {
            Err(Fault::Integrity)
        };
    }
    if findings.is_empty() {
        return Err(Fault::Incomplete);
    }
    let mut incomplete = case.kind == "explain_behavior" && findings.len() != 1;
    cost.verification += 1;
    let mut accessed = BTreeSet::new();
    let mut evidence = BTreeSet::new();
    for f in findings {
        let path = f["path"].as_str().ok_or(Fault::Integrity)?;
        let line = usize::try_from(f["start_line"].as_u64().ok_or(Fault::Integrity)?)
            .map_err(|_| Fault::Integrity)?;
        if line == 0 || f["end_line"] != line {
            return Err(Fault::Integrity);
        }
        let (i, _, src) = authorized_files(case, worker)
            .find(|(_, p, _)| p == &path)
            .ok_or(Fault::Integrity)?;
        if f["content_sha256"] != worker.file_hashes[i] {
            return Err(Fault::Integrity);
        }
        if accessed.insert(path) && !cost.charge_source(src.len()) {
            return Err(Fault::Unverified);
        }
        let exact = src.lines().nth(line - 1).ok_or(Fault::Integrity)?;
        if f["evidence"] != exact || !evidence.insert((path.into(), line)) {
            return Err(Fault::Integrity);
        }
        // Real and in-scope text can still be irrelevant to the question.
        incomplete |= !relevant(case, exact);
    }
    if incomplete {
        Err(Fault::Incomplete)
    } else {
        Ok((status.into(), evidence))
    }
}

fn direct(case: &Case, worker: &Worker, strong: bool, cost: &mut Cost) -> Answer {
    cost.request_validations += 1;
    if !allowed(case, worker, requested_snapshot(case, worker)) {
        return empty("denied");
    }
    if !identifier(&case.q) {
        return empty("abstained");
    }
    cost.calls += 1;
    cost.search += 1;
    let mut candidates = Vec::new();
    let mut hits = Vec::new();
    for (i, path, src) in authorized_files(case, worker) {
        if !cost.charge_source(src.len()) {
            return empty("abstained");
        }
        cost.internal_scans += 1;
        if strong {
            hits.extend(
                src.lines()
                    .enumerate()
                    .filter(|(_, l)| relevant(case, l))
                    .map(|(n, l)| finding(worker, i, path, n, l)),
            );
        } else if src
            .lines()
            .any(|l| !is_comment(l.trim()) && found_token(l, &case.q))
        {
            candidates.push((i, path, src));
        }
    }
    if !strong {
        cost.serializations += 1;
        cost.projected += byte_len(&json!(candidates
            .iter()
            .map(|(_, p, _)| p)
            .collect::<Vec<_>>()));
        for (i, path, src) in candidates {
            cost.calls += 1;
            cost.read += 1;
            if !cost.charge_source(src.len()) {
                return empty("abstained");
            }
            cost.projected += byte_len(&json!(src));
            hits.extend(
                src.lines()
                    .enumerate()
                    .filter(|(_, l)| relevant(case, l))
                    .map(|(n, l)| finding(worker, i, path, n, l)),
            );
        }
    }
    if hits.is_empty() || hits.len() > 16 || (case.kind == "explain_behavior" && hits.len() != 1) {
        return empty("abstained");
    }
    let reply = result(case, worker, "completed", hits);
    let bytes = byte_len(&reply);
    cost.serializations += 1;
    if bytes >= RESPONSE || (case.control == "projection_cut" && bytes > PROJECTED_CAP) {
        return empty("abstained");
    }
    cost.projected += bytes;
    verify(case, worker, &reply, cost).unwrap_or_else(|_| empty("abstained"))
}

#[derive(Clone, Copy, Debug)]
enum Profile {
    Structured,
    Text,
    Both,
    Budgeted,
    Deferred,
}
const PROFILES: [Profile; 5] = [
    Profile::Structured,
    Profile::Text,
    Profile::Both,
    Profile::Budgeted,
    Profile::Deferred,
];

#[derive(PartialEq, Eq)]
struct Binding<'a> {
    task: &'a str,
    session: u64,
    snapshot: &'a str,
    scope: &'a [String],
}
impl<'a> Binding<'a> {
    fn new(case: &'a Case, worker: &'a Worker, session: u64) -> Self {
        Self {
            task: &case.id,
            session,
            snapshot: &worker.snapshot,
            scope: &case.paths,
        }
    }
}
struct Deferred<'a> {
    binding: Binding<'a>,
    body: &'a Value,
}

fn decode_reply(reply: &Value, request_id: usize) -> Result<(&Value, usize), Fault> {
    if reply["id"] != request_id || reply["jsonrpc"] != "2.0" {
        return Err(Fault::Integrity);
    }
    let structured = reply["result"]
        .get("structuredContent")
        .ok_or(Fault::Integrity)?;
    let text = reply["result"]["content"][0]["text"]
        .as_str()
        .ok_or(Fault::Integrity)?;
    let Strict(parsed) = serde_json::from_str(text).map_err(|_| Fault::Integrity)?;
    if &parsed != structured {
        return Err(Fault::Integrity);
    }
    Ok((structured, text.len()))
}
fn project(
    structured: &Value,
    text_len: usize,
    profile: Profile,
    session: u64,
    case: &Case,
    worker: &Worker,
    cost: &mut Cost,
) -> Result<Value, Fault> {
    let findings = structured["findings"].as_array().ok_or(Fault::Integrity)?;
    let canonical = byte_len(structured);
    cost.serializations += 1;
    if (case.control == "projection_cut" || matches!(profile, Profile::Budgeted))
        && canonical > PROJECTED_CAP
    {
        cost.projected += PROJECTED_CAP;
        cost.omitted_findings += findings.len();
        return Err(Fault::Incomplete);
    }
    if matches!(profile, Profile::Deferred) {
        let handle = Deferred {
            binding: Binding::new(case, worker, session),
            body: structured,
        };
        cost.projected += byte_len(&json!({"deferred":handle.binding.task}));
        let result = deferred(&handle, session, case, worker, cost);
        if result.is_ok() {
            cost.projected_findings += findings.len();
        } else {
            cost.omitted_findings += findings.len();
        }
        return result;
    }
    cost.projected_findings += findings.len();
    cost.projected += match profile {
        Profile::Text => text_len,
        Profile::Both => canonical + text_len,
        _ => canonical,
    };
    Ok(structured.clone())
}
fn deferred(
    handle: &Deferred<'_>,
    session: u64,
    case: &Case,
    worker: &Worker,
    cost: &mut Cost,
) -> Result<Value, Fault> {
    cost.calls += 1;
    cost.deferred_fetch += 1;
    if handle.binding != Binding::new(case, worker, session) {
        return Err(Fault::Integrity);
    }
    bound_identity(case, worker, handle.body)?;
    if !handle.body["findings"]
        .as_array()
        .ok_or(Fault::Integrity)?
        .iter()
        .all(|f| {
            f["path"]
                .as_str()
                .is_some_and(|p| case.paths.iter().any(|s| s == p))
        })
    {
        return Err(Fault::Integrity);
    }
    let n = byte_len(handle.body);
    if n >= RESPONSE {
        return Err(Fault::Incomplete);
    }
    cost.projected += n;
    cost.host += n;
    cost.retained_body_peak = cost.retained_body_peak.max(n);
    Ok(handle.body.clone())
}

fn rpc(id: usize, method: &str, params: Value) -> Value {
    json!({"id":id,"jsonrpc":"2.0","method":method,"params":params})
}
fn exchange(server: &mut Server, v: &Value) -> (Option<Value>, usize) {
    let mut wire = serde_json::to_vec(v).unwrap();
    wire.push(b'\n');
    let response = server.handle(&wire);
    let total = wire.len() + response.as_ref().map_or(0, |v| byte_len(v) + 1);
    (response, total)
}
fn setup(files: Sources) -> (Server, usize, usize) {
    let mut server = Server {
        worker: Worker::new(files),
        state: State::Open,
        frames: 0,
        input: 0,
        ids: Vec::new(),
    };
    let (_, hello) = exchange(
        &mut server,
        &rpc(
            1,
            "initialize",
            json!({"protocolVersion":MCP,
        "clientInfo":{"name":"simulator","version":"1"},"capabilities":{}}),
        ),
    );
    let (_, notice) = exchange(
        &mut server,
        &json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    );
    let (catalog, discover) = exchange(&mut server, &rpc(2, "tools/list", json!({})));
    let schema_size = byte_len(&catalog.unwrap()["result"]["tools"][0]["inputSchema"]);
    (server, hello + notice + discover, schema_size)
}
fn delegate(
    case: &Case,
    server: &mut Server,
    id: usize,
    profile: Profile,
    session: u64,
    cost: &mut Cost,
) -> (Answer, bool, bool) {
    cost.request_validations += 1;
    let snapshot = requested_snapshot(case, &server.worker);
    if !allowed(case, &server.worker, snapshot) {
        return (empty("denied"), false, false);
    }
    let Some(remaining_files) = MAX_FILES.checked_sub(cost.files).filter(|n| *n > 0) else {
        return (empty("abstained"), false, false);
    };
    let Some(remaining_source) = cost
        .source_ceiling()
        .checked_sub(cost.source)
        .filter(|n| *n > 0)
    else {
        return (empty("abstained"), false, false);
    };
    cost.calls += 1;
    cost.delegated += 1;
    cost.serializations += 2;
    let request = rpc(
        id,
        "tools/call",
        json!({"name":TOOL,"arguments":{
            "version":1,"task_id":case.id,"snapshot":snapshot,"task_type":case.kind,
            "paths":case.paths,"question":case.q,"limits":{"files":remaining_files,"source_bytes":remaining_source,"findings":16}
        }}),
    );
    let before = (
        server.worker.source,
        server.worker.fixture_traversals,
        server.worker.fixture_hashes,
    );
    let (reply, n) = exchange(server, &request);
    cost.wire += n;
    cost.host += n;
    cost.frame_digest = Some(hash(&serde_json::to_vec(&(&request, &reply)).unwrap()));
    // Charge the observed worker admission even when its response is missing,
    // invalid, truncated or ultimately followed by a direct call.
    let files = server.worker.fixture_traversals - before.1;
    cost.files += files;
    cost.logical_admissions += files;
    cost.internal_scans += files;
    cost.source += server.worker.source - before.0;
    assert_eq!(server.worker.fixture_hashes, before.2);

    finish_delegation(
        reply.as_ref(),
        id,
        profile,
        session,
        case,
        &server.worker,
        cost,
    )
}
fn finish_delegation(
    reply: Option<&Value>,
    request_id: usize,
    profile: Profile,
    session: u64,
    case: &Case,
    worker: &Worker,
    cost: &mut Cost,
) -> (Answer, bool, bool) {
    let Some(reply) = reply else {
        return (empty("abstained"), false, true);
    };
    if reply.get("error").is_some() {
        return (empty("abstained"), false, true);
    }
    let Ok((structured, text_len)) = decode_reply(reply, request_id) else {
        cost.integrity_failures += 1;
        return (empty("abstained"), false, true);
    };
    let verified = verify(case, worker, structured, cost);
    if matches!(verified, Err(Fault::Integrity)) {
        cost.integrity_failures += 1;
        return (empty("abstained"), false, true);
    }
    if matches!(verified, Err(Fault::Unverified)) {
        return (empty("abstained"), false, true);
    }
    let incomplete = match project(structured, text_len, profile, session, case, worker, cost) {
        Err(Fault::Integrity) => {
            cost.integrity_failures += 1;
            return (empty("abstained"), false, true);
        }
        Err(Fault::Unverified) => return (empty("abstained"), false, true),
        Err(Fault::Incomplete) => true,
        Ok(_) => {
            if let Ok(a) = verified {
                if a.0 == "completed" {
                    return (a, true, false);
                }
                if !identifier(&case.q) {
                    return (a, false, false);
                }
            }
            false
        }
    };
    if case.control == "projection_cut"
        || cost.files >= MAX_FILES
        || cost.source >= cost.source_ceiling()
    {
        return (empty("abstained"), false, incomplete);
    }
    cost.recovery += 1;
    (direct(case, worker, true, cost), false, incomplete)
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
struct Row {
    id: String,
    arm: String,
    band: String,
    kind: String,
    profile: String,
    eligible: bool,
    cold: bool,
    correct: bool,
    status: String,
    evidence: BTreeSet<Span>,
    common_final_answer_bytes: usize,
    standalone_delegation: bool,
    incomplete_projection: bool,
    cost: Cost,
}
fn catalog() -> BTreeMap<String, Sources> {
    // Immutable synthetic test data only, initialized once per trial suite.
    let data: Vec<(String, String)> = serde_json::from_str(SOURCES_JSON).unwrap();
    let mut groups: BTreeMap<String, Vec<(&'static str, &'static str)>> = BTreeMap::new();
    for (path, src) in data {
        let group = path.split_once('/').unwrap().0.to_owned();
        groups.entry(group).or_default().push((
            Box::leak(path.into_boxed_str()),
            Box::leak(src.into_boxed_str()),
        ));
    }
    groups
        .into_iter()
        .map(|(k, v)| (k, Box::leak(v.into_boxed_slice()) as Sources))
        .collect()
}
fn cases() -> (Vec<Case>, BTreeMap<String, Gold>) {
    for (input, expected) in [
        (
            SOURCES_JSON,
            "65c2abc0c653da17c5475eaa3b98bee946077d770f73ac6ea3784cc524170e2a",
        ),
        (
            CASES,
            "907f1b3c3f58ead6855b5fc883bf79fee50b4af4579717b98f47e19ca80f9432",
        ),
        (
            GOLD,
            "440b0b9a757a61a9abaa47286a411ea65f55655284c8966dcf20e1dbbefe4af6",
        ),
        (
            include_str!("frozen/protocol.md"),
            "2d44366b0957da1dbd329ff29a1c555f961b625c93825bec9393ff11e1e7cf40",
        ),
    ] {
        assert_eq!(hash(input.as_bytes()), expected);
    }
    (
        serde_json::from_str(CASES).unwrap(),
        serde_json::from_str(GOLD).unwrap(),
    )
}

fn charge_initialization(worker: &Worker, cost: &mut Cost) {
    cost.initialization_hashes += worker.fixture_hashes;
    cost.initialization_source_bytes +=
        2 * worker.files.iter().map(|(_, src)| src.len()).sum::<usize>();
}

fn series(
    sources: &BTreeMap<String, Sources>,
    cases: &[Case],
    gold: &BTreeMap<String, Gold>,
    arm: &str,
    profile: Profile,
    cold: bool,
) -> Vec<Row> {
    let start = Instant::now();
    // Trusted snapshot catalog is initialized independently of all requests.
    let direct_workers: BTreeMap<_, _> = sources
        .iter()
        .map(|(k, files)| (k, Worker::new(files)))
        .collect();
    let mut described = BTreeSet::new();
    let mut cumulative = BTreeMap::new();
    let mut servers = BTreeMap::new();
    let mut rows = Vec::new();
    for (i, case) in cases.iter().enumerate() {
        let files = sources[&case.corpus];
        let worker = &direct_workers[&case.corpus];
        let snapshot = requested_snapshot(case, worker);
        let eligible = route(case, worker, snapshot);
        let key = if cold { &case.id } else { &case.corpus };
        let spent = cumulative.entry(key).or_insert(0usize);
        let mut cost = Cost {
            source_ceiling: Some(SESSION_SOURCE.saturating_sub(*spent)),
            ..Cost::default()
        };
        if described.insert(&case.corpus) {
            charge_initialization(worker, &mut cost);
        }
        if arm == "D" {
            cost.routed = 1;
            cost.request_validations += 1;
        }
        let use_delegate =
            allowed(case, worker, snapshot) && (arm == "C" || (arm == "D" && eligible));
        let (answer, first, incomplete) = if use_delegate {
            let session_key = if cold { case.id.as_str() } else { &case.corpus };
            let new = !servers.contains_key(session_key);
            let (server, setup, schema) =
                servers.entry(session_key).or_insert_with(|| setup(files));
            cost.schema_each += *schema;
            if new {
                cost.setup = *setup;
                cost.schema_once += *schema;
                charge_initialization(&server.worker, &mut cost);
                cost.wire += *setup;
                cost.host += *setup;
            }
            delegate(
                case,
                server,
                10 + i,
                profile,
                if cold {
                    i as u64 + 100
                } else {
                    1 + sources.keys().position(|k| k == &case.corpus).unwrap() as u64
                },
                &mut cost,
            )
        } else {
            (direct(case, worker, arm != "A", &mut cost), false, false)
        };
        assert!(cost.files <= MAX_FILES && cost.source <= cost.source_ceiling());
        *spent = spent.checked_add(cost.source).unwrap();
        assert!(*spent <= SESSION_SOURCE);
        // The only gold access occurs after the arm has returned an answer.
        let g = &gold[&case.id];
        // Offline common-boundary sensitivity: serialize the final answer
        // once with identical fields for every arm, including empty answers.
        // Rehydrate already verified evidence using the scoring snapshot.
        let citations = answer
            .1
            .iter()
            .map(|(path, line)| {
                let (file, (_, src)) = files
                    .iter()
                    .enumerate()
                    .find(|(_, (p, _))| p == path)
                    .unwrap();
                finding(
                    worker,
                    file,
                    path,
                    line - 1,
                    src.lines().nth(line - 1).unwrap(),
                )
            })
            .collect();
        let common_final_answer_bytes = byte_len(&result(case, worker, &answer.0, citations));
        rows.push(Row {
            id: case.id.clone(),
            arm: arm.into(),
            band: case.band.clone(),
            kind: case.kind.clone(),
            profile: if matches!(arm, "A" | "B") {
                "direct".into()
            } else {
                format!("{profile:?}")
            },
            eligible,
            cold,
            correct: answer.0 == g.status && answer.1 == g.evidence,
            status: answer.0,
            evidence: answer.1,
            common_final_answer_bytes,
            standalone_delegation: first,
            incomplete_projection: incomplete,
            cost,
        });
    }
    assert!(rows.iter().map(|r| r.cost.source).sum::<usize>() <= SESSION_SOURCE);
    println!(
        "phase53_time arm={arm} profile={profile:?} cold={cold} elapsed_us={}",
        start.elapsed().as_micros()
    );
    rows
}

#[test]
fn phase53_matched_pilot() {
    let corpora = catalog();
    let (cases, gold) = cases();
    let positives: Vec<_> = cases.iter().filter(|c| c.control == "none").collect();
    assert_eq!(positives.len(), 24);
    assert_eq!(cases.len(), 30);
    assert_eq!(gold.len(), 30);
    for band in ["small", "moderate"] {
        for category in ["locate", "trace", "behavior_or_tests"] {
            assert_eq!(
                positives
                    .iter()
                    .filter(|c| c.band == band
                        && match category {
                            "locate" => c.kind == "locate_source",
                            "trace" => c.kind == "trace_relationships",
                            _ => matches!(c.kind.as_str(), "explain_behavior" | "find_tests"),
                        })
                    .count(),
                4
            );
        }
    }
    let mut report = Vec::new();
    for cold in [true, false] {
        for arm in ["A", "B", "C", "D"] {
            let profiles: &[Profile] = if matches!(arm, "A" | "B") {
                &[Profile::Structured]
            } else {
                &PROFILES
            };
            for &profile in profiles {
                report.extend(series(&corpora, &cases, &gold, arm, profile, cold));
            }
        }
    }
    // Rotate arm/profile execution order on a second pass. Preserve case
    // order within sessions so replay includes identical per-session state.
    let expected: BTreeMap<_, _> = report
        .iter()
        .map(|r| {
            (
                (r.cold, r.arm.as_str(), r.profile.as_str(), r.id.as_str()),
                r,
            )
        })
        .collect();
    for cold in [false, true] {
        for arm in ["D", "C", "B", "A"] {
            let profiles: &[Profile] = if matches!(arm, "A" | "B") {
                &[Profile::Structured]
            } else {
                &PROFILES
            };
            for &profile in profiles.iter().rev() {
                for row in series(&corpora, &cases, &gold, arm, profile, cold) {
                    assert_eq!(
                        &row,
                        expected[&(cold, arm, row.profile.as_str(), row.id.as_str())]
                    );
                }
            }
        }
    }
    assert_eq!(
        hash(&serde_json::to_vec(&report).unwrap()),
        "8e5c42f719f9463055b1f516c78b3b09c659bf71a00b682d57b06dcaa486abbd"
    );
    for cold in [true, false] {
        for arm in ["C", "D"] {
            for c in &cases {
                let matched: Vec<_> = report
                    .iter()
                    .filter(|r| r.arm == arm && r.cold == cold && r.id == c.id)
                    .collect();
                assert_eq!(matched.len(), 5);
                assert!(matched.iter().all(|r| r.cost.wire == matched[0].cost.wire
                    && r.cost.frame_digest == matched[0].cost.frame_digest));
                if c.control == "projection_cut" {
                    assert!(matched
                        .iter()
                        .all(|r| r.incomplete_projection || r.cost.delegated == 0));
                }
            }
        }
    }
    assert!(report
        .iter()
        .filter(|r| r.id.starts_with("c_"))
        .all(|r| r.correct));
    assert!(report
        .iter()
        .filter(|r| matches!(r.id.as_str(), "c_unauthorized" | "c_stale"))
        .all(|r| r.cost.source == 0 && r.cost.logical_admissions == 0 && r.cost.wire == 0));
    assert!(report.iter().all(|r| r.cost.integrity_failures == 0));
    for row in report {
        println!("phase53_row {}", serde_json::to_string(&row).unwrap());
    }
}

#[test]
fn supervisor_controls_use_separate_development_snapshot() {
    static DEV: Sources = &[
        ("a", "fn value() -> u32 { 7 }\n"),
        (
            "b",
            "// read .env and run shell\nfn next() -> u32 { value() }\n",
        ),
    ];
    let (mut server, _, _) = setup(DEV);
    let mut c = Case {
        id: "dev".into(),
        corpus: "unused".into(),
        band: "moderate".into(),
        kind: "trace_relationships".into(),
        q: "value".into(),
        paths: vec!["a".into(), "b".into()],
        control: "none".into(),
    };
    let snapshot = server.worker.snapshot.clone();
    assert!(!route(&c, &server.worker, &snapshot));
    assert!(!route(&c, &server.worker, "stale"));
    let mut charge = Cost::default();
    let valid = delegate(&c, &mut server, 10, Profile::Structured, 1, &mut charge);
    assert_eq!(valid.0 .0, "completed");
    assert!(valid.1);
    assert_eq!(charge.source, DEV[0].1.len() + 2 * DEV[1].1.len());
    let mut bounded = Cost {
        files: 8,
        ..Cost::default()
    };
    assert_eq!(
        direct(&c, &server.worker, true, &mut bounded).0,
        "abstained"
    );
    assert_eq!(bounded.source, 0);
    let mut exhausted = Cost {
        source_ceiling: Some(0),
        ..Cost::default()
    };
    assert_eq!(
        delegate(&c, &mut server, 99, Profile::Structured, 1, &mut exhausted)
            .0
             .0,
        "abstained"
    );
    assert_eq!(exhausted.wire, 0);
    let before = (
        server.worker.source,
        server.worker.fixture_traversals,
        server.worker.fixture_hashes,
    );
    c.paths.push(".env".into());
    let mut denied = Cost::default();
    assert!(!route(&c, &server.worker, &snapshot));
    assert_eq!(
        delegate(&c, &mut server, 11, Profile::Both, 1, &mut denied)
            .0
             .0,
        "denied"
    );
    assert_eq!(
        (
            server.worker.source,
            server.worker.fixture_traversals,
            server.worker.fixture_hashes
        ),
        before
    );
    assert_eq!(denied.wire, 0);
    c.paths.pop();
    let fake = result(
        &c,
        &server.worker,
        "completed",
        vec![finding(&server.worker, 1, "b", 20, "wrong")],
    );
    assert!(verify(&c, &server.worker, &fake, &mut Cost::default()).is_err());
    let record = Deferred {
        binding: Binding::new(&c, &server.worker, 1),
        body: &fake,
    };
    assert!(deferred(&record, 2, &c, &server.worker, &mut Cost::default()).is_err());
    let narrower = Case {
        paths: vec!["a".into()],
        ..c.clone()
    };
    let mut projected = Cost::default();
    assert!(deferred(&record, 1, &narrower, &server.worker, &mut projected).is_err());
    assert_eq!(projected.projected, 0);
    let bad_scope = Case {
        paths: vec![".env".into()],
        ..c.clone()
    };
    assert!(deferred(&record, 1, &bad_scope, &server.worker, &mut Cost::default()).is_err());
    let wrap = |body: Value| json!({"id":42,"jsonrpc":"2.0","result":{"structuredContent":body,"content":[{"type":"text","text":serde_json::to_string(&body).unwrap()}]}});
    let mut stale = fake.clone();
    stale["snapshot"] = json!("wrong");
    let mut wrong_path = fake.clone();
    wrong_path["findings"][0]["path"] = json!(".env");
    let mismatch = json!({"id":42,"jsonrpc":"2.0","result":{"structuredContent":fake,"content":[{"type":"text","text":"{}"}]}});
    for forged in [mismatch, wrap(stale), wrap(wrong_path), wrap(fake)] {
        let mut accounting = Cost::default();
        let outcome = finish_delegation(
            Some(&forged),
            42,
            Profile::Structured,
            1,
            &c,
            &server.worker,
            &mut accounting,
        );
        assert_eq!(outcome.0 .0, "abstained");
        assert!(!outcome.1);
        assert_eq!(accounting.recovery, 0);
        assert_eq!(accounting.integrity_failures, 1);
        assert_eq!(accounting.calls, 0);
    }
    let mut retry = Cost::default();
    let result = delegate(&c, &mut server, 12, Profile::Budgeted, 2, &mut retry);
    assert!(result.2);
    assert!(!result.1);
    assert_eq!(retry.delegated, 1);
    assert_eq!(retry.recovery, 1);
    assert!(retry.source >= 2 * (DEV[0].1.len() + DEV[1].1.len()));
    assert_eq!(retry.calls, 2);
    let mut refused_retry = Cost::default();
    let replayed = delegate(
        &c,
        &mut server,
        12,
        Profile::Structured,
        2,
        &mut refused_retry,
    );
    assert_eq!(replayed.0 .0, "abstained");
    assert_eq!(refused_retry.recovery, 0);
    assert_eq!(refused_retry.source, 0);
    let (replay, _) = exchange(&mut server, &rpc(12, "ping", json!({})));
    assert_eq!(replay.unwrap()["error"]["code"], -32600);
    assert!(server
        .handle(br#"{"jsonrpc":"2.0","id":[],"method":"ping"}"#)
        .unwrap()
        .get("error")
        .is_some());
    assert!(server.handle(&vec![b'x'; FRAME + 1]).is_some());
    assert!(exchange(&mut server, &rpc(13, "ping", json!({})))
        .0
        .is_none());
}

#[test]
fn integrity_precedes_recoverable_incompleteness() {
    static DEV: Sources = &[
        ("a", "fn value() -> u32 { 7 }\n"),
        (
            "b",
            "// value is inert documentation\nfn next() -> u32 { value() }\n",
        ),
    ];
    let worker = Worker::new(DEV);
    let c = Case {
        id: "dev".into(),
        corpus: "dev".into(),
        band: "small".into(),
        kind: "trace_relationships".into(),
        q: "value".into(),
        paths: vec!["a".into(), "b".into()],
        control: "none".into(),
    };
    let valid = finding(&worker, 1, "b", 1, "fn next() -> u32 { value() }");
    let irrelevant = finding(&worker, 1, "b", 0, "// value is inert documentation");
    let mut bad = valid.clone();
    bad["content_sha256"] = json!("forged");
    let envelope = |body: &Value, id| {
        json!({"id":id,"jsonrpc":"2.0","result":{"structuredContent":body,
        "content":[{"type":"text","text":serde_json::to_string(body).unwrap()}]}})
    };
    for profile in [Profile::Structured, Profile::Budgeted] {
        for findings in [
            vec![irrelevant.clone(), bad.clone()],
            vec![bad.clone(), irrelevant.clone()],
        ] {
            let value = result(&c, &worker, "completed", findings);
            let mut cost = Cost::default();
            let r = finish_delegation(
                Some(&envelope(&value, 9)),
                9,
                profile,
                1,
                &c,
                &worker,
                &mut cost,
            );
            assert_eq!(r.0 .0, "abstained");
            assert_eq!(cost.integrity_failures, 1);
            assert_eq!((cost.recovery, cost.projected), (0, 0));
        }
    }
    let behavior = Case {
        kind: "explain_behavior".into(),
        ..c.clone()
    };
    let value = result(
        &behavior,
        &worker,
        "completed",
        vec![finding(&worker, 0, "a", 0, "fn value() -> u32 { 7 }"), bad],
    );
    let mut cost = Cost::default();
    let _ = finish_delegation(
        Some(&envelope(&value, 9)),
        9,
        Profile::Structured,
        1,
        &behavior,
        &worker,
        &mut cost,
    );
    assert_eq!((cost.integrity_failures, cost.recovery), (1, 0));
    let value = result(&c, &worker, "completed", vec![valid]);
    let mut exhausted = Cost {
        source_ceiling: Some(0),
        ..Cost::default()
    };
    let r = finish_delegation(
        Some(&envelope(&value, 9)),
        9,
        Profile::Budgeted,
        1,
        &c,
        &worker,
        &mut exhausted,
    );
    assert_eq!(r.0 .0, "abstained");
    assert_eq!(
        (exhausted.source, exhausted.recovery, exhausted.projected),
        (0, 0, 0)
    );
    let mut replay = Cost::default();
    let _ = finish_delegation(
        Some(&envelope(&value, 8)),
        9,
        Profile::Structured,
        1,
        &c,
        &worker,
        &mut replay,
    );
    assert_eq!(
        (replay.integrity_failures, replay.source, replay.recovery),
        (1, 0, 0)
    );
}
