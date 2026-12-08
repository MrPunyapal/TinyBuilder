# Two-lane evidence verification

2026-12-08. This design separates preservation of historical evidence from
reproduction by the corrected implementation.

## Historical evidence integrity

The reviewed baseline is pinned to evidence commit
[`3970bd4a7241730b22fe4ae983b7c2a4028f73be`](https://github.com/MrPunyapal/TinyBuilder/commit/3970bd4a7241730b22fe4ae983b7c2a4028f73be), an immutable ancestor of this branch. CI reads the provenance, report and
four exact Actions artifact archives from that commit's Git objects. It checks
the ZIP digests, member names and digests, report size and digest, all five
historical/corrected source tree IDs, and the old and corrected Cargo manifest
and lock digests. The #31 and corrected #32 source commits are fetched by their
preserved remote branch histories for identity checks only.

This lane never checks out, compiles, or runs a historical evaluator. The old
lock remains preserved as evidence but is not used for an executable build.
Historical re-execution stays blocked pending security review. The original
branches and their original guarded workflows remain unchanged.

## Corrected implementation regression

The corrected lane uses the current PR head and its committed corrected
`Cargo.lock`. It runs the current matched-proposal deterministic tests and
generates a new report under a corrected-run filename. It validates the 330
rows and requires exact byte equality with the separately pinned archived
report. The corrected artifact includes the 30 existing negative controls;
the new schema/security unit tests run separately and do not alter the frozen
report. Missing evidence, unavailable source commits, changed locks, archive
digest mismatches, duplicate JSON keys, missing/duplicate trial keys, changed
denominators, semantic observations, or any byte difference fail closed.

The comparison gate does not infer semantic correctness, model capability,
actual token use, RAM, latency, or runtime compatibility. Its positive result
is deterministic test and evidence-preservation evidence only.

The local Windows build with the already-installed Rust 1.99.0 compiled the
corrected example offline, but its generated manifest digest was
`d9236a95f1c81d574755bada999802c949243d4afcc0bf19070273b22b3a9b7e`, not the
historical `8cc7b2da...`. Inspection found that the Windows worktree has CRLF
checkout bytes for the embedded corpus source while the Git blob has LF bytes.
That local output is therefore not accepted as corrected-lane evidence. The
workflow deliberately runs on Ubuntu with the pinned 1.88.0 toolchain, matching
the original report-producing environment; its result must pass before this
lane is considered complete.

## Workflow coverage and continuation

`.github/workflows/two-lane-evidence.yml` covers all Rust modules and support
files, benchmark/scorer sources, evidence files, regression tests and workflow
definitions. The historical and corrected lanes are separate jobs; corrected
execution depends on a successful integrity lane. The corrected job uploads a
new report with its source commit, lock digest, and explicit semantic-null
metadata.

This first workflow qualifies the #30/#35 matched report pair. When reconciling
#31 and #32, their existing historical replay commands must be replaced on the
new integration branches by separate corrected-session and corrected-transport
jobs that consume the preserved #31/#32 artifact members. The original PR
branches and reports must remain intact. Do not claim Tasks 4–6 complete until
those corrected jobs prove the frozen ledgers, accounting rows and hostile
controls on the integrated source.

`.gitattributes` marks the evidence directory as byte-preserving (`-text`) so
JSON and ZIP evidence cannot be silently rewritten by Windows line-ending
conversion. The verifier reads the pinned commit blobs directly regardless of
the working tree's configured checkout behavior.

## PR #36 first exact-head run

At head `091366bd870a0c721943d625f855ecfd747cfe7f`, the new two-lane workflow
passed both jobs: [historical evidence](https://github.com/MrPunyapal/TinyBuilder/actions/runs/48009844695) and corrected regression. The generated corrected report and its
source identity are preserved under [`evidence/corrected-runs/`](evidence/corrected-runs/):
the report is 245,001 bytes with SHA-256
`864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c`, and
records source commit `091366bd870a0c721943d625f855ecfd747cfe7f`, corrected lock
SHA-256 `d659f41c...7373cea4`, explicit null correctness and zero semantic
observations. This run artifact is separate from the preserved #30/#35 sources.

The same head's broader CI found two packaging/Windows test issues; these
failures remain recorded at [Python checks](https://github.com/MrPunyapal/TinyBuilder/actions/runs/48009844622) and [native deterministic checks](https://github.com/MrPunyapal/TinyBuilder/actions/runs/48009844651). Linux and macOS native checks passed, while Windows hashed a CRLF-translated worktree report. Python 3.12's source-distribution test lacked the repository-only evidence files; the 3.10 and 3.13 matrix jobs were cancelled after fail-fast. The test now normalizes checkout line endings for its file assertion and skips only when repository evidence is absent from an extracted package. The historical lane still validates the exact pinned Git blob and archive content, so that skip does not weaken CI evidence checks.
