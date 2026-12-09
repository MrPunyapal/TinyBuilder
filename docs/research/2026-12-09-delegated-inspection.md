# TinyBuilder Phase 5.1 — Delegated repository inspection

Date: 2026-12-09. Experimental, model-free evaluation of one bounded worker.
Baseline: bf5d44f494c89dd6bf64cf85298028f52db480b2.
Frozen fixture and answer commit: e689bda. Source checkpoint:
c188aab92ca71eec950b9ac2b802ed299e528ccc.

## Architecture and authority

The supported native CLI stays unchanged. Project already implements checked
reads, search and excerpts on a live root. Retrieval labs do richer language
analysis. Multi-edit performs freshness checks and virtual staging. Scripted
sessions and mock transport already demonstrate strict object decoding, quotas
and terminal state. The experiment follows those designs and uses the same
locked Serde and SHA-256 dependencies. It avoids Project initialization and
virtual staging because their live filesystem and editing contracts are wider
than a fixture-only worker needs. The existing evidence lanes and their
qualification oracles are outside this experiment.

The example binary owns an immutable allowlist of three embedded source
strings. No caller can provide a path root, open a file, follow a symlink,
enable a capability or select a runtime. A request containing any out-of-scope
path is denied before inspection, even if it also asks for an allowed path.
Valid requested keys select a subset of the trusted allowlist. The snapshot
ID hashes ordered path/content pairs with lengths, and each result hashes its
complete fixture source. Evidence is one exact source line with a 1-based
range. Source text is inert. Identifiers select deterministic matching rules,
never commands, recursive calls or delegated permissions.

The executable accepts no arguments, and its fixture is selected at build
time. There is no runtime fixture ingestion, owner-controlled live-root
loader, secret scanner, application shell, child process, network or disk
access path in the adapter. The synthetic corpus is safe to disclose.
That small authority surface is an application control. It provides no
operating-system isolation guarantee.

## Contract and lifecycle

The single tool is tinybuilder_inspect_repository. Its schema advertises the
snapshot ID and the available path keys. The request has version (1), task_id,
task_type, question, snapshot, paths and limits (files, source_bytes, findings).
All objects are checked before struct decoding and duplicate JSON keys,
including escaped aliases, are rejected at every depth. A response has task
and snapshot identities, status, limitations, findings, source accounting,
backend and model_free. Wire and schema violations are JSON-RPC errors.
Denied, abstained, cancelled and completed inspection outcomes are structured
tool results. Wire and response-budget failures do not fabricate findings.

The four task kinds are locate_source, trace_relationships, explain_behavior,
and find_tests. The question must be a single ASCII identifier of at most
80 bytes for inspection. Other questions within the request cap abstain.
Definitions and literal returns are recognized only in the fixture syntax.
References and test matches are explicitly labelled heuristic. The scanner
does not resolve calls, scope, control flow or arbitrary natural language.
Hash-pinned snippets expose enough evidence to inspect a claim independently.

Each valid call goes through input validation, snapshot authorization and
inspection before returning. A session can handle multiple sequential requests, with one active task at a time. A serialized
line is capped at 16 KiB, including its newline. Question limit is 2 KiB UTF-8,
files 8, inspected source 32 KiB, findings 16, and serialized reply 8 KiB
including newline. The reply cap charges JSON-RPC and tool metadata too.
Per-call requests can reduce worker allowances. Sessions close after an
oversize line or an attempt beyond 64 frames or 256 KiB input, whichever
comes first. Session source reads cap at 128 KiB, with checked accounting
and repeated full-text reads charged again. Source lines over 256 bytes or
findings beyond the bound abstain. Malformed complete frames count toward
input and frame caps. Partial EOF discards the bounded fragment. No external
snapshot enumeration or output buffering proportional to an arbitrary
repository is performed. Injected cancel controls can stop inspection before
and during a scan. Synchronous stdio cannot process a cancellation while
handling its current tool call, and a blocked stream is not subject to a
wall-clock deadline or a whole-process memory limit.

## MCP and hypothetical client setup

This partial adapter pins MCP revision 2025-06-18 as a published common target.
It replies with that revision during initialization, waits for initialized,
advertises tools, supports ping and serves newline-delimited JSON-RPC over
stdio. It offers its single revision if another is requested. A client that
cannot use it should disconnect. It provides structuredContent and a text block containing the same serialized outcome. In-memory transcripts simulate both clients and injected
streams exercise framing. No actual client version, live registration,
automatic fallback, structured-content presentation or client cancellation
compatibility has been proven.

Sources: [MCP lifecycle](https://modelcontextprotocol.io/specification/2025-06-18/basic/lifecycle),
[stdio framing](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports),
[Codex configuration reference](https://developers.openai.com/codex/config-reference/),
[Claude Code MCP](https://code.claude.com/docs/en/mcp).

Build the isolated example with the committed Rust lock in a separately
authorized environment and use the resulting absolute executable path. The
snapshot argument goes in the tool request, not on the process command line.
No tokens or additional environment variables are needed.

Codex TOML example for an explicitly trusted project configuration. A user
configuration can affect other projects. Keep the server restricted to one
tool, and prompt for tool approval where the installed version supports it.
Disable by setting enabled = false or removing this entry.

```toml
[mcp_servers.tinybuilder_fixture]
command = "/absolute/path/to/delegated_inspection"
args = []
enabled_tools = ["tinybuilder_inspect_repository"]
startup_timeout_sec = 10
tool_timeout_sec = 3

[mcp_servers.tinybuilder_fixture.tools.tinybuilder_inspect_repository]
approval_mode = "prompt"
```

Claude Code project example for a hypothetical .mcp.json. Project configuration
is shareable and prompts for project server approval. Local scope confines
configuration to the current project and user scope applies across projects.
Set MCP_TIMEOUT=10000 for client startup if appropriate, use the tool timeout
below, and keep the client's normal tool permission prompts. Disable this
server through /mcp or remove the project entry.

```json
{"mcpServers":{"tinybuilder_fixture":{"type":"stdio","command":"/absolute/path/to/delegated_inspection","args":[],"env":{},"timeout":3000}}}
```

An empty extra environment map is not proof that a launcher sanitizes inherited
variables. Use a credential-free environment and reviewed executable. Local
transport does not constrain what a cloud-backed client can send to its
supervising model. Use only the public synthetic corpus for this lab.

## Evaluation and negative results

Twelve hand-authored positive cases, three per category on Rust, JavaScript and
Ruby syntax patterns, use the manifest frozen in e689bda. Expected path and line
pairs belong only to the scorer. The original measurements below are from the LF-corrected a054e87 checkpoint. Both arms inspect the same fixture bytes and
use the same matching rules, so this isolates source delivery versus the
delegated interface. The direct arm receives complete permitted files.
The delegated arm receives cited lines. A complete correct answer requires the
expected exact pair with no extra findings, and the evidence check verifies
lines, ranges and SHA-256. The comparison is a synthetic development exercise.
It does not estimate generalization to unfamiliar repositories or future
savings against a direct baseline that already delivers excerpts.

Windows, Rust 1.99.0, two normalized repetitions:

| Metric | Direct | Delegated |
|---|---:|---:|
| Fully correct | 12/12 | 12/12 |
| Source bytes inspected | 4,956 | 4,956 |
| Source bytes delivered | 4,956 | 408 |
| Total serialized interface payload | 9,228 | 13,671 |
| Calls per task after setup | 1 bundle | 1 tool call |
| Observed per-suite matcher or call loop time | 377 µs | 1,703–1,764 µs |

Delegation reduced median repository context by 92% but increased aggregate
payload by 48%. The count includes both directions of initialization and tool
discovery (1,457 bytes) and per-call requests and replies. These micro-timings
combine internal processing and interface overhead, exclude startup/I/O,
and vary by run. The size and latency results establish no LLM token,
capability or cost claim. All positive findings cited exact bytes. Abstention
for unsupported natural language and budget exhaustion was exercised separately.
Reproduction: cargo +1.99.0 test --manifest-path rust/Cargo.toml --locked
--offline --example delegated_inspection -- --nocapture.

Fixture snapshot: dd88f2c6ec1d01b4fe2a7389cdbdf0f465e318e0926ed87876daf97a77096b09.
Fixture SHA-256 values in manifest order-independent naming:

- message.fixture: 31321996bfa997f4db303701351ffd534f0a0126ce414404911122498b0bb811.
- number.fixture: c6a42a58e4738d162b8b053c3eb6e4297088cafb13854ba37bb46e23b1712b0f.
- prefix.fixture: 6ef7b10ca2d803c5b9aeb8b22bec3bd0a26176b2f15792f1adba46dabffd240d.
- manifest.json: d23015d081bdac22abf94ce8fef9ce5b02eaa809c19759085e7bbaf03119b827.

Eight targeted tests exercise lifecycle and simulated negotiation, unauthorized
and path alias denial, stale identity, write and command denial, prompt
injection as inert comment text, malformed/duplicate JSON, limits and
cancellation, terminal closure and valid source citations. The escaping-link
control uses an unauthorized fixture key. The adapter has no live link
resolution. Local offline Rust all-targets ran 117 tests. The existing
Rust workflow covers rust/** and runs all-targets on all three platforms.
Historical frozen report remains 330 trials and 245,001 bytes, with SHA-256
864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c,
semantic correctness null and zero semantic observations.

## Future shared runtime design

Separate stdio processes give clients separate state and simple lifetime
ownership. If a model is eventually introduced, starting an instance for every
client may duplicate resident weights. Keep one model instance initially.
A future broker can own that instance and issue client-bound task handles
over an authenticated local transport. Use a bounded sequential queue with
per-client quotas, stable ordering within priority, an admission deadline and
snapshot identity per request. Quotas include queued input, model context,
output and in-flight memory estimates. Reject when resources cannot be
reserved, and release reservations on every terminal outcome. Use
client-scoped cancellation and isolate client contexts and artifacts. A
disconnect invalidates its queued handles. Complete cancellation requires
worker acknowledgment, drain and proof of cleanup before admitting the next
task. Never share prompt or cached repository bytes across clients by default.

Logical worker profiles could later specialize retrieval or review while
sharing a resident runtime. A provider within the existing bounded
session/transport interface must verify runtime identity, template/tokenizer,
stream framing, timing, memory and stop semantics first. Keep immutable
evidence and scope policy outside the model. Compare fresh and resident
process trees as outlined in the readiness plan. Broker design creates no
daemon, process owner or model load in Phase 5.1.

## Qualification and task ledger

See the [readiness plan](2026-12-08-evaluator-and-runtime-readiness.md) for
existing design and historical measurements.

| Priority | Work | Evidence and gate |
|---|---|---|
| 1 | Retrieval generalization | Historical independent generalization failures remain. Fixtures here verify the interface only. Freeze independent unseen source lineages. |
| 2 | Real llama.cpp compatibility | Design exists. Smallest future runtime milestone is a separately authorized bounded smoke using one existing verified runtime/weight pair in an approved environment. Pin executable, archive, weights, template, hardware limits and authenticated ownership before one fixed input. |
| 3 | Tokenizer and chat template | Mock byte accounting is verified. Actual tokens need exact tokenizer/template and reference comparisons. |
| 4 | Streaming and cancellation | Transcript and deterministic stop controls only. Require runtime frames, hard deadlines and measured cancellation. |
| 5 | Process cleanup and memory | Prior memory constraints inform design. Independently verify descendant cleanup and whole-process memory before resident reuse. |
| 6 | Portable evaluator | #28 deferred. Reconcile current main and re-review containment, dependencies and host authority before execution. |
| 7 | Laravel qualification | Blocked on isolation and approved PHP/Laravel reference controls and real test oracle. |
| 8 | Existing-model capability | Blocked on runtime and safe repeatable behavioral benchmark. |
| 9 | Public release | Separate clean-machine, packaging and explicit owner authorization gates. |

| Task | Status and evidence | Remaining limits or owner decision |
|---|---|---|
| 1 | Baseline, architecture and report inspected | Local user checkout left alone |
| 2 | Strict versioned contract verified | Experimental example only |
| 3 | Owner-controlled compiled allowlist verified | Future external snapshots require separate trust policy |
| 4 | Deterministic inspection and references verified | Limited syntax, explicit abstentions |
| 5 | Wire, source and session budgets tested | Real timeout and whole-process controls unmeasured |
| 6 | Partial MCP stdio and transcripts verified | Live clients and in-flight wire cancellation unqualified |
| 7 | Documentation examples and official references | Actual installation requires owner approval |
| 8 | Frozen paired evaluation completed | Total payload and duration grew; no independent external generalization |
| 9 | Grouped fast adversarial tests pass locally | No OS sandbox or live access was tested |
| 10 | Shared-runtime design recorded | Implementation deferred |
| 11 | Existing qualification gates reconciled | Runtime milestone requires separate approval |
| 12 | Evidence collected in this draft | Review PR checks for current platform CI |

Existing project instructions already cover the permission, evidence and
release rules for this experiment. No project-wide guidance change is needed
based on one fixture benchmark.

The initial Windows worktree retained a CRLF at the end of each fixture
from before the scoped LF policy existed. The initial pin described those
worktree bytes. Linux CI exposed the mismatch. The pin, hashes and measurements
above use clean-checkout LF bytes. The committed fixture and answer blobs did
not change, and no scoring threshold or expected answer was adjusted.

## Independent review correction

The follow-up pins the frozen manifest digest and requires 12/12 on both arms
without altering the original study threshold or expected answers. Worker
initialization hashes all embedded content once; per-task accounting charges
only admitted source scans. A denied request adds zero source bytes. The
128 KiB cumulative cap is tested with an injected near-limit counter; the tiny
fixture corpus reaches the frame cap first in a natural session.

MCP requests now use unique IDs within the bounded session. The adapter rejects
duplicates without inspection. Optional object metadata on a tool call is
inert. UTF-8 byte caps supplement JSON Schema character limits. Identifiers
must start with an ASCII letter or underscore. The text fallback contains
the same evidence, accounting and limitations as structuredContent and both
are charged to the unchanged response cap.

The corrected Windows benchmark still scores 12/12 on both arms, with 4,956
source bytes inspected per arm and 408 delivered by delegation (92% median
reduction). The modeled payload is 9,228 bytes direct and 20,908 delegated
(126.6% higher, including 1,656 bytes of initialization and discovery).
The original 13,671-byte delegation result remains above for comparison.
The direct count covers the request and full-source bundle, excluding its
local answer. Delegation counts both directions of setup and each call,
including the duplicate text representation. These are deliberately distinct
measurement boundaries, so this is not a matched end-to-end client wire or
latency comparison. A symmetric excerpt-based baseline belongs in a separate
frozen experiment. Observed loop timings were 377–750 us direct and
1,710–3,512 us delegated on Windows. Nine focused tests passed locally.
