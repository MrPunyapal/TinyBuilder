# TinyBuilder Phase 5.2 — Evidence payload and generalization

2026-12-09. Branch codex/phase52-efficiency. Baseline main
bf5d44f494c89dd6bf64cf85298028f52db480b2 and parent draft #42
ba86c8b6abf7aaf8760c3b1011fed3d674c16473. Confirmation freeze
a7395c21cb8f03a648f2672e578c81d5637c97aa preceded the first evaluation.
Experiment source checkpoint 7ee5fe506bf63884991651a4310b4f4f6aa6ee35.

## Decision

Retain the Phase 5.1 stdio representation and corpus in the executable.
Two lossless compact representations are implemented only in the benchmark
module. Request-local references saved less than session references in warm
sessions, and session references lost to request-local references when every
call paid setup. Neither beat direct inspection with an equivalent answer.
No representation change is justified for the stdio endpoint.

The worker constructor is shared by the benchmark and compiled fixture
default. Only tests select the additional embedded corpus. Production has no
new entrypoint, capability, scope setting, tool or dependency. The original
nine Phase 5.1 tests and frozen trial files are unchanged.

## Measurement rules

The earlier [Phase 5.1 study](2026-12-09-delegated-inspection.md) remains
historical evidence. It delivered 4,956 direct source bytes and 408
delegated source bytes (92% median reduction), with 12/12 correct in both
arms. Its original modeled direct bundle was 9,228 bytes, without the
local answer. Delegation initially cost 13,671 bytes and subsequently 20,908.
A new test accounts for all 7,237 additional bytes without executing old code:

| Component | Additional bytes |
|---|---:|
| Full escaped JSON text fallback instead of status-only text | 7,014 |
| Two-digit unique request IDs in requests and replies | 24 |
| Setup and discovery schema changes | 199 |

The new comparison instead charges the direct arm for its request and
canonical answer, newline terminated. A direct compact comparator pays for
its request and compact request-local answer. Both use the same authorized
fixture bytes, matcher, validity oracle and answer requirements. All three
delegation encodings pay for the full JSON-RPC request, response, newline
framing, initialize request/reply, initialized notification and tools/list
request/reply. A is the actual existing serialized response from Server.
B and C are modeled replies with compact structured content and an
evidence-equivalent serialized compact text block. Their setup retains the
existing catalog/schema exchange as a common cost. C pays an additional
full trusted source dictionary per session. No compressed MCP extension or
additional server endpoint was enabled.

Request and response measurements use exact UTF-8 serialized bytes. The
reply breakdown divides A's incremental traffic into the serialized user
arguments, canonical structured outcome, JSON-escaped text string, remaining
RPC/tool envelope, and two newline bytes. Identity, citations and accounting
with limitations are overlapping subcategories of the canonical outcome,
measured as serialized field values including JSON escaping. They are not
additive to it. Source inspected is the authorized logical bytes charged
before scanning. Source delivered sums literal UTF-8 evidence strings once
per finding, before escaping or text duplication. Setup is counted once in a
warm session; a cold series resets all state and pays setup per task.
Provisioning/compiler time is excluded. Start-up hashing is excluded from
per-task scan counters. The timing probes separately report direct execution,
existing request/response construction, and both compact encode/decode and
fallback verification passes together. These are mechanical in-process
timings with different boundaries, not client end-to-end latency.

A client could surface only the decoded canonical answer to a supervising
agent. The warm 24-case canonical outcomes total 13,617 bytes in any arm,
before host formatting, model tools or prompts. Raw wire bytes, local
catalog state and the host's actual model input are separate quantities.
No actual prompt or token measurement was conducted.

## Independent frozen experiment

The scorer alone reads confirmation/gold.json. It checks status and exact
ordered-case evidence sets, exact 1-based ranges, full-file SHA-256 and
matching source text, and rejects duplicate findings. Both request and gold
files and all six sources are pinned by the freeze commit. The test pins the
request manifest and gold SHA-256 values, and asserts snapshot
41db5efe95d1e6b00b9aa509c2fefac6803b03897608e2306ab123d455449178.
Rust-like mill, JavaScript-like orbital, and Ruby-like harbor fixtures are
hand-authored independent of the original fixtures. They remain inert text.
Each task scopes its two lineage files.

| Suite | Direct | A verbose | B local | C session |
|---|---:|---:|---:|---:|
| Original positive cases | 12/12 | 12/12 | 12/12 | 12/12 |
| Independent positive cases | 22/24 | 22/24 | 22/24 | 22/24 |
| Independent expected abstentions | 4/4 | 4/4 | 4/4 | 4/4 |
| Original warm payload | 9,610 | 20,836 | 20,164 | 18,466 |
| Independent warm 24 payload | 19,911 | 41,464 | 39,632 | 35,737 |

The new original-suite comparison assigns separate per-case identities and
charges a canonical independent direct reply. Its totals are a separate
observation alongside the earlier 9,228/13,671/20,908 measurements.

Both confirmation misses are preserved. **o3** returned its correct
cross-file caller plus an unrelated string literal and an assertion.
**o7** abstained on a JavaScript registration whose test name did not use
the supported Rust or Ruby syntax. Both misses occur in all arms.
The duplicate exact definition case correctly returned two citations, and
case-sensitive identifiers with different naming styles remained distinct.
The 22/24 accuracy threshold and parity gate were met. The total-payload
target and 20% median stretch target were missed. Session C cost 79.5% more
than direct in aggregate on 24 positives, with a 69.96% median increase
when charging session setup to the first task. Even a direct request-local
compact reply totaled 19,057 bytes, less than C. The normalized run,
including failures and modeled byte counts, repeated identically.

### Session series

Independent positives, bytes. Cold pays initialization/discovery for each
task. Warm pays once. For one task the two definitions coincide.

| Tasks | Direct | A cold | A warm | B cold | B warm | C cold | C warm |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1,005 | 3,754 | 3,754 | 3,542 | 3,542 | 3,811 | 3,811 |
| 4 | 3,409 | 13,716 | 8,544 | 13,336 | 8,164 | 14,938 | 7,897 |
| 12 | 10,394 | 41,485 | 22,521 | 40,167 | 21,203 | 45,146 | 19,320 |
| 24 | 19,911 | 81,116 | 41,464 | 79,284 | 39,632 | 89,763 | 35,737 |

For the warm 24-case run, setup totaled 385 bytes for initialization,
1,339 for discovery (including a 1,075-byte input schema), and an additional
623 for C's catalog. A's incremental payload is 6,246 arguments + 13,617
canonical + 14,933 fallback + 4,896 RPC/tool envelope + 48 framing.
Within canonical evidence, measured field values include 1,680 bytes of
identities, 6,081 of findings and 2,640 of accounting/limitations.
Each arm charged 7,744 source bytes inspected and delivered 1,003 excerpt
bytes. One call per task, excluding setup. Mechanical Windows debug timing
for the first warm 24-case run was about 0.81 ms direct, 2.72 ms A, and
7.19 ms for the combined compact probe, including both encodings, expansion
and fallback validation. Times vary and are excluded from normalized equality.

## Retrieval development and evidence formats

The existing TinyBuilder retrieval research distinguishes exact ownership
from ranking and notes decoys, independent language failures, and evidence
loss under excerpt caps. A separate four-line development probe compared a
balanced double-quote mask plus a direct test-registration exclusion with
the current lexical reference rule. The probe improved from 2/4 to 4/4, but
abstained on interpolation and escaped or unfamiliar syntax. Framework test
aliases and scope resolution remain open. Case/style normalization could
recover alternate spellings and also conflate distinct owners. Ranking would
hide relevant multi-file results without an independent recall gate.
The baseline scanner and one-line evidence selection are retained. Future
retrieval work needs a new independent corpus, especially for comments,
strings, multiline declarations and framework-specific test registrations.

A keeps the canonical evidence object. B places path/hash pairs once per
response, with indexed finding tuples. C binds tuple IDs to one immutable
session dictionary, removing repeated paths and hashes from each response.
Both keep snapshot, task ID, outcome, limits and accounting in the header
and restore full paths, ranges, hashes and source excerpts. C pays a bounded
eight-entry catalog, per-session identity and negotiation. B uses at most
eight ephemeral entries and works without retained state, making it the
smaller mechanism for isolated calls. With repeated calls C gave the
smallest delegated payload, but its state, decoder and reconnect costs are
harder to justify because direct inspection remained smaller.

The experimental decoder checks object-only JSON, duplicate keys, bounded
encoded and expanded size, ordered hash/path identity, scope and session.
An independent source oracle verifies returned text and spans against the
snapshot. Catalog binding detects wrong session or snapshot and missing,
duplicated or unauthorized entries. Tokens in this lab identify trusted
local handles and carry no authentication authority. Real clients would
need authenticated session state and independent content verification.
No optimizations omit the MCP evidence-bearing fallback. Only the existing
verbose MCP messages are supported by the shipped lab endpoint. The compact
codecs are nonstandard models with a proposed envelope and a trusted
decoder.

References consulted for the interoperability design:
[MCP 2025-06-18 tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools),
[Codex MCP](https://developers.openai.com/codex/mcp/), and
[Claude Code MCP](https://code.claude.com/docs/en/mcp). The cited client docs
describe stdio setup and permissions. They do not establish how a particular
version projects structured data, metadata, or text fallback into its actual
model context. Client registration remains a separate owner decision.

## Security, platform and preserved evidence

The original controls remain intact. The new compact tests reject unknown,
missing, forged, duplicate, cross-session and stale references, overflow of
the catalog and serialized reply, and non-object or ambiguous JSON. They
check bounded expansion and exact fallback equivalence, scope enforcement,
duplicate request rejection, closure and injected cancellation. Repeated
unauthorized and stale requests charge zero incremental source bytes, file
traversals and hash operations after trusted initialization. Trusted
verification in the scorer is separate from admitted worker scans.
The model never supplies the allowed corpus or its authority. This is
application behavior with static fixtures; there is no OS containment or
real wall-clock cancellation result.

Use cargo +1.99.0 test --manifest-path rust/Cargo.toml --locked --offline
--all-targets, or pass --example delegated_inspection -- --nocapture for
mechanical counters and the per-case report. The existing Rust workflow
covers all rust/** sources, fixtures, scorer and controls and runs locked
all-targets across Linux, Windows and macOS. See the draft PR Checks tab for
results on its current revision. No new workflow or destructive operation.

Frozen report unchanged: 330 trials, 245,001 bytes, SHA-256
864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c,
null semantic correctness and zero semantic observations. All previous
Phase 5.1 manifest, fixture and test bytes are identical to the parent.

## Multi-agent and qualification roadmap

Use separate stdio processes for a first fixture-only interoperability
qualification. With separate authorization, pin one Codex and Claude
version, reviewed executable, fixture digest and credential-free launch
environment in a disposable test configuration. Run one synthetic request
with each client, capture the actual evidence rendering and permission
prompt, test normal closure, then remove the test config. Keep opt-in
registration separate from approving scope or releasing artifacts.

For a future real model, independently launched stdio processes risk
duplicating resident weights. A local broker could expose client-scoped
handles while one resident runtime services a bounded sequential queue.
Each client needs independent capability scope and reservations for source,
context, completion and memory. Reject work before reserving more than
available resources. A client disconnect cancels its queued work. Active
cancellation requires acknowledgment and cleanup before the next admission.
A supervising agent verifies citations and digest against the approved
snapshot. Specialized logical workers may share the scheduler after
capacity and isolation are verified. No broker, runtime state, shared
context or privileged operation is built here.

| Outstanding work | Smallest prerequisite |
|---|---|
| Retrieval generalization | Fresh external or synthetic holdout and independent lexical/structural quality gates |
| Real llama.cpp transport | Separate owner approval and isolated test environment; pin one existing executable and weight pair, establish authenticated ownership and one bounded known response |
| Tokenizer and template | Exact runtime tokenizer/template parity before trusting token limits |
| Streaming and cancellation | Measure real frame bounds, deadline, cancellation acknowledgment and drain |
| Process tree and memory | Independently verify descendant cleanup and compare fresh versus resident process-tree footprint |
| Portable evaluator | Keep #28 deferred until current-main reconciliation and verified containment prerequisites |
| Laravel semantics | Require approved isolated environment and independent Pest/PHPUnit oracle |
| Public release | Separate packaging, clean-machine acceptance and owner decision |

## Task ledger

| Task | Evidence and disposition | Remaining limitation or owner decision |
|---|---|---|
| 1 | Pinned #42 base, checked main and local state, preserved historical report and work | Existing draft branch untouched |
| 2 | Reproducible 7,237-byte decomposition and separate matched boundaries | No actual client prompt measurement |
| 3 | Frozen six synthetic files, 24 positive and four abstention cases | Synthetic scope only |
| 4 | Independent development probes and explicit lexical misses documented | Guarded parser work belongs in separate scope |
| 5 | Three lossless representations compared | Neither compact codec adopted for stdio |
| 6 | Cold and warm 1/4/12/24 measurements, bounded immutable references | No persistent session service |
| 7 | Published MCP spec and official client docs reviewed, fallback retained | Actual client interoperability unqualified |
| 8 | Implemented only isolated benchmark codecs; endpoint retains A | Efficiency target missed |
| 9 | Previous and new adversarial controls executed offline | Application scope, no OS containment |
| 10 | 12/12 and 22/24, 4/4 abstentions, stable report | Measured compact payload exceeds direct |
| 11 | Multi-worker and runtime milestones scoped | Live interoperability/runtime require owner approval |
| 12 | Draft PR and offline suite; platform workflow covers experiment | Current CI and independent review tracked on PR |

No project-wide skill changes are justified by this standalone experiment.

## Independent review follow-up

The reviewer accepted the negative-result experiment subject to current CI.
The benchmark now asserts the frozen source snapshot and all reported warm
12-original and 24-confirmation comparator totals. The compact decoder is
only a representation decoder. It does not authenticate arbitrary excerpt
text, classification, accounting or proof of line existence on its own.
Acceptance in the experiment requires canonical equality and the trusted
source scorer. Deployment would first require standalone verified evidence
admission and real dictionary establishment and reconnect tests. The modeled
C metadata cost is not a deployed negotiation protocol measurement.
