# Corrected integration stack review

2026-12-08. Review of the experimental integration chain from `main` through
PRs #34, #35, #36, #37 and #39. This is a deterministic protocol and evidence
review only; it is not candidate, model, semantic PHP or runtime qualification.

## Ancestry and identities

| Checkpoint | Commit | Tree | Relationship |
| --- | --- | --- | --- |
| `main` | `dd9a2ee248817927597a044a595e498a5045301c` | `47e95b0f81cf835b981ca2c4f7cda6462251220d` | Review base |
| #34 | `7ac2ca45ade68af31274b12f7accb6e7bad35dac` | `53e0f9af726d12e0d9c92d7cbcf39350d95e2c20` | Two-parent integration of corrected #27 and #33 |
| #35 | `ea573322268f365b9c56a9b6885ba82ffe1bb118` | `741ef04cf9daf6570dbb2e3593cc06c838157a0a` | Two-parent integration of original #30 and #34 |
| #36 | `a20f17e340ab1a35ffa8035ab649e552c58304fc` | `d69fb578ad7c59f241ff950049051bd831535ea9` | Descends from #35 and adds two-lane evidence verification |
| #37 | `fdc027e5b4cb73dcd36d7505181479b7181a7b85` | `259cd506a4aeeefd768a5c9dbd9d40cedd175cb2` | Descends from #36; integration commit preserves original #31 as second parent |
| #39 | `fe3a69d9b1c6950a0acc237e0172fd9c7d477352` | `7aec1f08e283d939954b1577922601e503ed6f28` | Descends from #37 and preserves corrected #32 as second parent |

The actual ancestry checks pass in order #35 → #36 → #37 → #39. Original
strategy/session source #30/#31 and corrected transport source #32 remain
reachable. The #34/#35 trees and parent identities match the recorded
checkpoint. The #36/#37/#39 branches are unmerged draft PRs; no branch was
merged into `main`.

## Combined diff and guardrails

The stack adds the bounded inert multi-edit engine, deterministic scripted
session and mock frame boundary, four focused workflow definitions, evidence
validators, and frozen source/report artifacts. `rust/Cargo.toml` and its lock
advance Serde to 1.0.229 and serde_json to 1.0.157; the exact lock is committed
and used by the corrected workflows. `git diff --check` passes.

No supported CLI entrypoint or CLI source file changes in the combined diff.
Qualification fields continue to state null semantic correctness and zero
semantic observations. The evaluator compares against pinned 330-row report
bytes; session and transport checks preserve their independent ledgers and
transport-unit accounting. The transport workflow reads historical identity
and archived evidence only; it does not rebuild or execute old #31/#32 source.
Workflow path filters include the evaluator, support modules, Rust sources,
Cargo manifest/lock, validators, evidence, tests and affected workflows.

Historical #30 versus corrected #35 report comparison is byte-identical:
330 ordered rows, 245,001 bytes, SHA-256
`864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c`.
The exact archive identities and original failures/cancellations are retained
in the referenced dated notes; no historical source was rerun for this review.

## Focused regression found and correction

The session admission layer used direct `serde_json::from_str` into derived
`Plan`, `Edit` and `Batch` structs. That decoder accepts positional arrays for
structs, while the later multi-edit engine requires maps. This allowed
noncanonical inner plan and single-edit responses through the session
admission check and made batch admission inconsistent with engine validation.

The review branch adds an object-only deserializer for session admission,
requires object elements in edit arrays, and retains duplicate/unknown-field
and end-of-input checks. Regression tests reject positional plan, single-edit
and nested batch-item arrays, verify malformed accounting, and verify the
session closes after rejection.

The same audit found that an accounting invariant failure in `finish_edit`
returned an error after clearing its pending entry but left the session open.
`finish_edit` now closes the session on any invariant error. Its regression
test forces a pending/stage mismatch and confirms a subsequent callback is
denied. Local `cargo +1.99.0 test --manifest-path rust/Cargo.toml --locked
--offline --example matched_proposal_eval` passes 23/23, including all
original 21 transport/session tests and four new checks across these findings.
The two focused fixes are stacked over #39; cross-platform CI at the final
exact head must pass before the complete review can close. The repository-wide
`cargo fmt --check` reports formatting differences in many existing Rust
files, so no unrelated tree-wide reformat was made.

No additional narrow regression gap was justified in the reviewed surfaces:
duplicate keys and trailing bytes are rejected by the strict decoders;
callback, output, edit and frame limits are cumulative and fail closed;
freshness is checked around callbacks; evidence provenance is hash-pinned;
and the workflow path closures cover the changed source and evidence inputs.

## CI and remaining review state

PR #39 head `fe3a69d9b1c6950a0acc237e0172fd9c7d477352` had six exact-head
workflows complete successfully at first observation; its Rust native and
Python workflows were still running. The immediately preceding #39 head
`3d1c87e15b629ea93427e8abd19273d344f22009` had eight of eight applicable
workflows successful, with run IDs recorded in the #39 closeout note. The
final source head `a549d3e06827284356bcf4b59717ec1d322c039c` passed all seven
applicable PR workflows (16 jobs total): historical/corrected evidence
`48019377554`, scripted session `48019377640`, mock transport `48019377536`,
native deterministic Linux/macOS/Windows `48019377493`, Rust native rewrite
Linux/macOS/Windows `48019377490`, Python 3.10/3.12/3.13 `48019377651`, and
agent guidance `48019377627`. Every run reports that exact head. The duplicate
push-triggered Python matrix also passed (`48019370523`).

Independent review was requested from TinyBuilder HQ on the source chain and
the strict-object finding; no new response had arrived at the time of this
closeout. A ChatGPT recommendation is advisory and is not counted as test or
CI evidence. Candidate admission remains denied, the supported CLI remains
read-only, and model/runtime qualification requires separate owner approval.

## Follow-up assignment status — 2026-12-08

The earlier draft PR #40 checkpoint was `df598b154b05a301f0949929bb667afb4a59c21f`,
based on PR #39 `fe3a69d9b1c6950a0acc237e0172fd9c7d477352`. The source-bearing
head `a549d3e06827284356bcf4b59717ec1d322c039c` passed all seven applicable
workflows (16 jobs). The intervening PR #40 commit is documentation-only.

An independent review of the exact PR #40 head found both focused fixes sound
and no further code blocker. It verified object-only Plan/Edit/Batch parsing,
rejection of positional plans, edits and nested batch items, malformed
accounting and no retry, plus closure after `finish_edit` accounting-invariant
errors. The review did identify one CI blocker at that checkpoint:

- The native deterministic Linux/macOS/Windows matrix passed.
- The Rust native rewrite Linux and Windows jobs passed.
- Its `macos-15, aarch64-apple-darwin` job (`147620121943`) was cancelled after
  15 minutes; no cancellation reason was exposed.
- Only that cancelled job was rerun. Attempt 3, job `147657368735`, was also
  cancelled after 15m1s without running any steps; no cancellation reason was
  exposed. Linux and Windows passed again in the same run
  [48020614495](https://github.com/MrPunyapal/TinyBuilder/actions/runs/48020614495).
- All other listed required checks at that checkpoint passed. CodeRabbit was
  skipped because automatic reviews are disabled.

Both cancellations remain historical evidence for that checkpoint.

Task 7's focused verification review found no additional narrow regression
that justifies code changes. Existing tests cover object-only decoding,
duplicate/unknown fields and trailing JSON, callback/session closure,
cumulative budgets, freshness, virtual staging and evidence provenance. The
dossier's earlier determination that no additional narrow regression was
justified remains the conclusion.

Tasks 8 and 9 are documented on existing workstreams and were not repeated:

- PR #28 remains open at `50c5af833f5a11ac67264594f892a3d6147cb6f0`. Its
  Phase 3 readiness plan marks current-main reconciliation outstanding,
  candidate admission denied and outer containment unqualified. Historical
  Wasmtime 48.0.11, lock and 36/36 trusted-control results are not fresh
  current-main qualification.
- Draft PR #38 is at `75b2d0abd85c0c11bf9561989f39c16c20000f2f`; its exact-head
  listed checks pass. The design note is
  `docs/research/2026-12-08-evaluator-and-runtime-readiness.md`. It remains a
  model-free evaluator/runtime readiness design, not qualification.

## Main integration review — 2026-12-09

PR #40 head `84c2ec8c443c5b2189db1a074c44abf27fcb1ab8` passed seven PR
workflows (16 jobs): native deterministic (48120567979), scripted session
(48120567502), mock transport (48120567748), evidence lanes (48120567534),
Python (48120567035), agent guidance (48120567500), and Rust native rewrite
(48120566975). Rust macOS job 147669683488 passed. The separate push Python
matrix (48120544601) passed three jobs. CodeRabbit skipped.

Main `dd9a2ee248817927597a044a595e498a5045301c` and all ten source PR heads
(#27, #30–#37, and #39) are reachable from #40. The documentation
reconciliation commits on top of #40. Use a merge commit to preserve ancestry.
Review the new candidate's own CI against main before the owner decision.
Protected qualification files and existing historical results match main.
