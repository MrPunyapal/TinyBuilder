# External Ping CRM Laravel reference-aware retrieval diagnostic — 2026-12-23

## Frozen design and source identity

The candidate [protocol](2026-12-23-laravel-source-reference-protocol.md) was
committed at `404640d3c4f45d4c498493ef434c43fa089575b3`.
The opt-in Laravel reference-aware candidate was frozen at
`c7328fb6b8f579f70d576eed2efcd96a4fdc4bc9` after all six synthetic
development tests passed, before selecting this external application and
authoring its questions.

The third app is public, MIT-licensed, independently developed
[inertiajs/pingcrm](https://github.com/inertiajs/pingcrm/tree/59c77d038f47758417119c28d840025caa9aac6d),
exact archived commit `59c77d038f47758417119c28d840025caa9aac6d`, tree
`e74ac14ba457660c8bba82a6fe441fc1e8a0624f`. Initial Git archive SHA-256
`ea5467b998b65e6f1212afc5544bb305b7b2ecd09b7b47088708430d08a45b74`.
The archive applied CRLF conversion on Windows; the initial raw-blob
identity check failed before any retrieval. A separate source snapshot
was materialized directly from all 116 Git blobs and exact blob identities
verified. The original archive, frozen questions and oracles were unchanged.
The raw-blob source is the measured snapshot.

The questions and separate external evaluator oracle (12 positive developer
tasks, two absent-feature controls) were frozen before any retrieval at
`5127e8416a5d8f5c1c29a09e8d24dc2f4763b19d`. The probe was frozen at
`8b2f54f582b25269cfc16ec9ecbc5d4fb13386c7`. The source is externally
authored, but questions and judgments were authored by the same operator,
not a separate human reviewer. The app is archived and not representative
of every modern Laravel project.

Five fixed retrieval arms use the same four-file, 8,192 source-byte complete
file packing cap. The prior three and budgeted-normalized use the already
reviewed comparison. The reference-aware arm has the same budget and
bounded candidate count as budgeted normalized, plus the frozen verified
local App class-reference and application-source preference policy. It is a
combined candidate: the result does not isolate the contribution of those
two components. Explicit test requests fall back to the previous budgeted arm.
Proposed edges, considered/skipped counts, exact payload hashes and
packed paths are recorded; edges are not evidence unless the target is
actually packed. No oracle enters retrieval.

Five repeated rotated measurements per task and arm returned stable exact
packed paths, hashes and accounting. Neutral traversal counted 102 eligible
files. The 12 positive tasks require 27 complete source files; all were
retained in the denominator, including one budget-impossible task
(image-response: 9,294 required source bytes). No application code, model,
downloaded dependency or paid Codex run occurred.

## Results

| Arm | Complete positive tasks / 12 | Required files / 27 | Packed positive bytes | Empty positive contexts | Empty negative controls / 2 |
|---|---:|---:|---:|---:|---:|
| flat-lexical | 1 | 12 | 79,337 | 0 | 0 |
| production | 0 | 7 | 66,658 | 0 | 0 |
| normalized-lab | 4 | 16 | 76,004 | 0 | 0 |
| budgeted-normalized | 5 | 19 | 90,679 | 0 | 0 |
| laravel-references | 9 | 24 | 94,134 | 0 | 0 |

| Task | Required | Flat lexical | Production | Normalized | Budgeted normalized | Laravel references |
|---|---:|---:|---:|---:|---:|---:|
| contact-search | 3 | 1 | 1 | 1 | 2 | 3 |
| restore-contact | 2 | 1 | 1 | 2 | 2 | 2 |
| tenant-validation | 2 | 1 | 0 | 1 | 1 | 2 |
| organization-contacts | 3 | 0 | 0 | 0 | 1 | 2 |
| demo-user | 2 | 1 | 1 | 2 | 2 | 2 |
| user-role-filter | 2 | 2 | 0 | 1 | 1 | 2 |
| login-limit | 3 | 2 | 1 | 2 | 2 | 2 |
| logout | 2 | 1 | 1 | 2 | 2 | 2 |
| image-response | 3 | 1 | 1 | 2 | 2 | 2 |
| inertia-shared | 2 | 1 | 1 | 1 | 2 | 2 |
| contact-schema | 2 | 1 | 0 | 1 | 1 | 2 |
| contact-tests | 1 | 0 | 0 | 1 | 1 | 1 |

Reference-aware retrieval found five additional necessary files compared with
budget-aware normalized, and raised complete tasks from 5/12 to 9/12.
No previously retrieved necessary file was lost on these tasks. It
completed nine of the eleven tasks whose whole source sets fit the
budget, while the budget-impossible case remains in the denominator.
It still misses one necessary file on organization-contacts and
login-limit, and one on image-response. Required-file coverage is 24/27
(88.9%); complete-task coverage is 75%. Both absent-feature controls
returned irrelevant nonempty context in every arm; their retrieval
abstention result is 0/2, not an inference or semantic abstention score.

Compared with budgeted normalized, positive packed payloads rose from
90,679 to 94,134 bytes (+3.8%). Debug-build median per-task latency
across five repetitions (median across positive tasks) was 53.414 ms
for budgeted normalized and 54.823 ms for references (+2.6% observed).
This is a host-specific diagnostic, not a release speed guarantee.

**Conclusion:** The existing normalized and new bounded Laravel
source-reference mechanism demonstrate measurable source-evidence gains
over current retrieval on an external real Laravel app, as well as an
incremental gain over budget-aware admission. This does not prove the
model relies causally on retrieved evidence, writes correct code or builds
a working application; nor does it meet a high general complete-task
coverage gate. The negative controls and budget-impossible case must be
addressed rather than hidden. The candidate remains opt-in lab-only.

The next step should be to prepare an independently frozen same-model
factual comparison on fresh tasks, with a separate constrained response
grammar that includes unknown, not choose only the observed wins.
Improve missing-source and abstention behavior separately, and move
toward actual bounded Laravel edits with independent executable tests.
No model is authorized by this document.

## Reproduce

Materialize the exact Git blobs at `SOURCE_ROOT` (not a CRLF-converted
archive; do not execute app code). Then:

```powershell
cargo test --offline --locked --manifest-path rust/Cargo.toml --lib context::laravel_references
cargo test --offline --locked --manifest-path rust/Cargo.toml --example pingcrm_retrieval
cargo run --offline --locked --manifest-path rust/Cargo.toml --example pingcrm_retrieval -- SOURCE_ROOT
```

Raw categorical [report](../../benchmarks/results/2026-12-23-pingcrm-retrieval.json)
SHA-256 `152512688628b735a12247f716c531d49596bb6b3af7f4019528846fac9545ed`. Score against the separately frozen
[oracle](2026-12-23-pingcrm-retrieval-oracle.json); exact packed paths and
source bytes, not merely ranks. No source text, secrets, private host paths
or model answers are included in the archived report.
