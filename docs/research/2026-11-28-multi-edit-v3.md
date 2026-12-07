# Coding Intelligence v3: inert multi-edit proposal engine

Status: experimental implementation, not live-model qualification or a product feature.
Base main `ce28337552933a671a95d1ad30baa07cfe7cc2b7`. Retrieval evidence at
[e447155](https://github.com/MrPunyapal/TinyBuilder/commit/e4471558a55e8cc0475c8ab8d9fc68bb8d008c14)
is public development evidence, not independent generalization. Previous single-edit
proposal success cannot establish complete multi-file repair ability; the
existing workbench returns only one ProposedEdit per call.

## First increment

The new Rust module `multi_edit` reuses the existing Project read boundary.
It accepts complete source snapshots and a separate controller-owned explicit
scope, not model-selected permissions. A batch is strict JSON with only an
edits array of path/old/new records. Paths must match the exact canonical
project-relative snapshot names, with no aliases. Existing files only.
Complete supporting files can be retained without granting edit permission.

Each exact, nonempty old fragment must occur once in the current virtual
source (overlapping matches are ambiguous). Replacements are ordered:
a later edit may refer to text produced by an earlier one. This also permits
later reasoning rounds to inspect the virtual state without disk mutation.
There is no fuzzy matching, automatic repair, implicit retrieval, execution,
file creation/deletion/rename, approval bypass or filesystem apply API.
A failed batch cannot change virtual state or consume its edit budget.
An empty net diff is rejected. The workspace borrows the selected Project
and rechecks original complete snapshots before and after staging and review,
including unchanged supporting files. This is not a race-proof filesystem
snapshot; do not use with hostile concurrent writers.

Initial conservative limits (proposed, not optimized): 8 evidence files,
16 cumulative edits, 32 KiB per virtual file, 128 KiB total source state,
8 KiB per old/new fragment, 64 KiB cumulative edit text, 64 KiB JSON per
batch, 64 KiB combined diff. These are byte limits, not model context limits.
Review gives one path-sorted combined diff and original/proposed SHA-256 per
changed file. Render diff using the existing terminal sanitizer; it is
untrusted preview text, not an executable patch or authorization token.

## Verification

```sh
cargo test --manifest-path rust/Cargo.toml --all-targets --locked
```

Deterministic unit tests cover multi-file and sequential same-file edits,
unchanged disk bytes, UTF-8/CRLF preservation, all-or-nothing virtual state,
explicit scope, malformed and duplicate JSON fields, missing/overlapping
anchors, stale targets and supporting evidence, links, no-op batches and
resource limits, including cumulative fragment bytes and combined evidence/virtual state. No generated PHP or real model execution. Existing
cross-platform Rust workflow tests all targets, including the new module.
Local compilation unavailable to remote author (no Cargo, GitHub DNS
unavailable in the execution container); exact-head hosted CI required.

## Next increment (not implemented)

After deterministic tests pass, connect a separate lab-only multi-edit
response schema and sequential controller to this engine. Freeze existing
single-edit baseline; compare batch and sequential decomposed inference
on the same public development tasks. Report complete proposal readiness
and failure attribution separately from semantic correctness. Do not send
expected target paths, answers or hidden tests to the model. Use approved
existing weights only, obey RAM gates. Execution requires independently
qualified containment; coordinate with Portable Evaluator v1. A future
explicit review/export/apply boundary needs its own design and tests;
do not pretend a series of single-file writes is a filesystem transaction.

## Knowledge closeout

This isolated module leaves retrieval v2, portable evaluator work,
the normal native CLI, read oracles, existing prompt/protocol and packaging
unchanged. Existing implementation and benchmark skills already cover
evidence-bound inert experiments and verification; no new skill required
until the procedure is integrated. No new dependencies, downloads, training,
host provisioning or publication. The numerical limits are first-increment
engineering choices, not measured optimal settings.


## 2026-12-07 internal v1 continuation

The initial multi-edit engine at [26f5ccf](https://github.com/MrPunyapal/TinyBuilder/commit/26f5ccf988b81a809ed823acd2465b020d29f2f7)
passed all seven reported workflows, including locked Rust tests on the
three native targets ([Rust workflow](https://github.com/MrPunyapal/TinyBuilder/actions/runs/46119048966)).
Main advanced through the retrieval integration to
[dd9a2ee](https://github.com/MrPunyapal/TinyBuilder/commit/dd9a2ee248817927597a044a595e498a5045301c).
This PR branch incorporates that main tree plus its own reviewed changes;
no PR was merged. The new callback-only increment supersedes the preceding
"next increment" paragraph in part.

`VirtualWorkspace::propose_round` builds a strict bounded JSON request from
current virtual source and controller-owned explicit scope. It makes one
caller-supplied callback, accepts only an assistant text batch (no native or
legacy function actions), revalidates snapshots and stages the existing
ordered exact replacements. Empty edits are explicit abstention, not
successful repair. A failed callback consumes an attempt but does not
publish virtual changes. No automatic retries, tool loop, retrieval, model
launch, command execution, apply API or product CLI integration.

Four attempted callbacks per workspace, 8192 task bytes, 64 KiB serialized
request bytes and 1024 requested output tokens per round are conservative
experimental choices, not measured optimal model settings. JSON escaping
counts against request bytes. Byte ceilings do not establish tokenizer or
context-window feasibility. Actual runtime selection, context/RAM preflight,
transport timeouts, response finish/usage accounting and matched live
measurements remain future explicitly authorized work. The controller's
scope must never be derived from hidden gold paths. Only complete source
snapshots enter this workspace; partial PHP retrieval remains ineligible.
The caller controls each next task; this is not an automatic planner.

Five new model-free tests cover current virtual source across calls, disk
preservation, allowed-path schema and supporting evidence, no automatic
retry, failed-attempt accounting, abstention, native/legacy action denial,
malformed responses, stale evidence during callback, and rendered request
bounds. Exact new-head CI is required; no claim that this increment has run
in a real model or qualified evaluator. No model weights, private fixtures,
host provisioning, paid services, publication or release work.

Internal v1 remains Laravel-first, read-only product plus experimental
proposals and trusted evaluator controls. Rust/Go ecosystem expansion is
future work. Original Laravel results, scorer and qualification oracles,
existing grounded protocol and retrieval strategies remain unchanged.
PR #28 retains independent evaluator ownership. Existing implementation and
benchmark skills cover this mock-tested increment; no new reusable skill
needed until actual runtime integration.

## 2026-12-07 inner batch schema hardening

The PR #27 callback decoder used derived Serde structs with
`deny_unknown_fields`. A regression test on the exact pre-fix PR head
`05750c5230f853577682c57b4c7213913cfaaa42` reproduced that the outer batch
still accepted a positional struct sequence:
`[[{"path":"b.php","old":"10","new":"20"}]]`. This is a wire-schema
acceptance bug; it does not imply a failure in model reasoning. The test was
temporary during reproduction, then converted to a permanent rejection case.

The fix deserializes each schema struct from `MapAccess` only, using Serde's
derived field validation through `MapAccessDeserializer`. It requires an
object for the outer batch and every replacement while preserving duplicate
and unknown-field rejection. It also explicitly requires the input stream to
end after the object. Tests cover positional outer and inner shapes, repeated
keys with same and differing values, malformed types, extra fields and
trailing JSON. A rejected payload leaves both edit count and virtual source
unchanged. No editing, approval, scope, freshness or command permissions were
expanded. The implementation pattern mirrors the strict inner message object
at [PR #32's mock decoder](https://github.com/MrPunyapal/TinyBuilder/blob/b2577e11bc28344f44f244668b36a08e7fe858e9/rust/examples/support/mock_transport.rs).

On the exact pre-fix head, the targeted Rust reproduction passed by confirming
the invalid positional payload parsed. After the fix, the focused negative
test passed and `cargo test --manifest-path rust/Cargo.toml --all-targets
--locked --quiet` passed (86 tests total across targets, including 80 library,
4 release CLI and 2 example tests). The pre-fix exact-head checks had six
successful Actions runs. Formatting check still reports pre-existing
rustfmt differences in this repository, including compact statements in the
original `multi_edit.rs`; no whole-file formatting churn was applied. At the
first exact post-fix CI poll, Agent guidance passed; Python checks were still
running; Rust and package workflows were queued. Candidate security evidence
failed only in `cargo-advisories`: the existing lock pins `serde_json 1.0.140`,
and the audit now reports RUSTSEC-2026-0649 and RUSTSEC-2026-0650. Both
advisories were published on 2026-12-06 and list `serde_json 1.0.157` as fixed
([0649](https://rustsec.org/advisories/RUSTSEC-2026-0649),
[0650](https://rustsec.org/advisories/RUSTSEC-2026-0650)). This lock predates
the schema patch; the previous exact-head security workflow passed, while the
current audit reports these advisories. The dependency was not changed because
PR #27 explicitly promises no Cargo dependency changes; treat the new audit finding as a
separate release/security blocker. Full exact-head CI outcome is not yet known.
No model inference, code execution, download, training, merge or release
occurred.
