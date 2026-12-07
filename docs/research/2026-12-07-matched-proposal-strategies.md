# Matched proposal strategies — scripted controls, not model evaluation

2026-12-07. Stacked evaluation-only branch at PR #27's exact head
[05750c5230f853577682c57b4c7213913cfaaa42](https://github.com/MrPunyapal/TinyBuilder/commit/05750c5230f853577682c57b4c7213913cfaaa42),
main [dd9a2ee248817927597a044a595e498a5045301c](https://github.com/MrPunyapal/TinyBuilder/commit/dd9a2ee248817927597a044a595e498a5045301c).
PR #27 is unchanged and owns the proposal engine. Its seven retrieved workflows
were green at reconciliation; this branch needs its own checks.

## Frozen design

Reuse the 12 public tasks and source bytes from
[the original corpus](../../benchmarks/coding_v1_corpus.py). Do not execute any
PHP or change its behavior/regression/policy oracles. The existing single-edit
request permits at most four evidence files, while each original repository
has five. Rather than choose gold paths, enumerate every four-of-five subset,
ordered by canonical path, for each task. Each of the five arms receives the
same prompt, complete ordered sources and broad scope (all four visible files).
This intentionally does not reproduce the earlier target-restricted diagnostic.
The trusted manifest holds gold references and wrong controls only for scripting
and scoring, outside candidate-facing source roots/requests. Candidate callbacks
receive only requests derived from the task, visible/current source and scope;
the scripted callback is an evaluator-owned test double, not a security boundary.

- Single: original grounded exact-text request and prepare API, followed by
  shared inert virtual validation for identical byte/state/edit limits.
- Batch: one callback using the existing multi-edit array protocol.
- Sequential: one replacement per callback with current virtual source, stop
  on explicit abstention or rejection, no automatic retry or gold-driven stop.
- Plan then sequential: one compact JSON plan callback, then sequential.
- Curated planning diagnostic: manually authored generic checklist in place of
  the planning response, no target/answer hints. This is an author-curated
  stand-in, not a measured human participant. Reserve the same planning slot
  and requested token allowance; record that no candidate call occurred.

Shared ceilings: four callback-budget slots, 64 KiB serialized request per slot
(256 KiB aggregate ceiling), 1024 requested output tokens/slot (4096 aggregate
allowance), 8 KiB task, 1024-byte plan, 64 KiB response/edit text/diff, 8 KiB
fragment, 16 cumulative edits, 32 KiB file, 128 KiB virtual state. Single/batch
may use one slot; planning consumes a slot; sequential may use remaining slots.
These are comparable maximum allowances, not equal realized call counts or
actual token consumption. Equal-spend live comparison still needs a runtime
adapter able to enforce a matched total token budget without altering the
protected protocol; do not infer comparative intelligence from these controls.
No tokenizer, latency, model identity, RAM or real inference measurements; actual token/semantic metrics are null. Different
response schemas and prompt framing are intrinsic to this comparison. The
single protocol cannot express empty-array abstention; record unsupported
abstention separately rather than changing the protocol.

## Prespecified denominators and assertions

12 tasks x 5 panels = 60 task/panel pairs; 46 have all reference paths, 50 have
at least one. Ten tasks have one reference edit, two have two. Five arms x 60
pairs = 300 scripted reference trials, plus six controls x five arms on one
fixed visible-repair panel = 30 fault/negative-control trials. One separate
four-callback exhaustion control rejects the fifth callback without invoking
it. No trial is a model sample or independent generalization test.
The script expects 50/60 proposal-ready rows in each arm, full reference
matches 40/60 in single and 46/60 in the other arms. A valid partial or wrong
edit can be proposal-ready; reference matching is a test-double regression,
not semantic correctness. Ten panels have no visible reference, with
abstention or unsupported abstention recorded. Malformed output, stale
evidence, ambiguous overlapping indentation, oversized fragments, abstention
and existing wrong-repair controls are separate. Stale simulation modifies
only trusted temporary seed bytes and restores them; no candidate edit
touches disk. Record actual callback counts, budget slots, known attempted
edits, unparseable responses, accepted edits, reference coverage, readiness,
request digests and explicit null semantic correctness. Preserve all rows.

## Reproduction and status

From repository root, with the committed Rust lock and Rust 1.88.0:
```sh
python -m benchmarks.matched_proposal_eval manifest > /tmp/matched-input.json
cargo +1.88.0 run --manifest-path rust/Cargo.toml --locked --offline --example matched_proposal_eval < /tmp/matched-input.json > /tmp/matched-report.json
python -m benchmarks.matched_proposal_eval check /tmp/matched-report.json
```
Keep input (contains evaluator reference data) and report outside source roots.
The dedicated CI job executes the deterministic assertions and retains report
metadata. Exact-head results are pending at authoring; no observed pass count
is claimed until logs are retrieved. The remote execution container lacks
Cargo/rustc. No live inference, candidate execution, private data, local PC
work or model downloads. The existing native CLI, retrieval, Laravel evidence
and qualification oracles remain untouched. Do not merge or publish.
Actual runtime adapter and real-token/RAM preflight remain HQ-owned; semantic
evaluation needs separately approved containment and unchanged oracles.
The existing benchmark and implementation skills cover matched controls and
failure attribution; no skill or shared-status change is necessary for this
unqualified evaluation increment.
