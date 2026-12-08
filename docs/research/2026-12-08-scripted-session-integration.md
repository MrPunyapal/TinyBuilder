# Scripted session integration evidence

2026-12-08. Draft integration branch codex/scripted-session-integration, stacked on the exact PR #36 evidence head and preserving original PR #31 as a second parent. The corrected matched strategy integration #35 remains in the first-parent ancestry through #36.

## Verification design

Historical evidence is identity-only. The historical job reads the immutable evidence anchor 3970bd4a7241730b22fe4ae983b7c2a4028f73be, verifies the PR #31 artifact archive and all member digests, validates every archived session ledger, and confirms the archived session baseline is the already pinned matched report. It does not reconstruct, compile, or run the historical PR #30 evaluator.

The corrected regression uses the current integrated session adapter with the committed corrected lock and pinned Rust 1.88.0. It generates a separate report and compares the full bytes with the archived PR #31 session candidate. The original candidate SHA-256 is 35aad1ed775643a8505a223cbf712bf94fcb1c4299fa15e0e45287232ae23185 (465,389 bytes); the original baseline SHA-256 is 864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c (245,001 bytes).

The verifier checks all 330 frozen rows, report order and metadata, five arms, request digests, four cumulative callback slots, output allowances, request and response accounting, attempted and staged edit limits, curated planning slots, malformed responses, abstention support, stale evidence, budget rejections, and explicit null semantic correctness. Tests use a small synthetic report fixture and do not depend on repository-only evidence being present in an sdist.

The session unit controls retain successful and failed callback freshness checks, failed callback closure, fifth-call denial, cumulative request/output/edit limits, curated planning accounting, malformed response closure, abstention closure, and the distinction between admitted responses and staged edits. CI retains corrected output in a separately named artifact.

## Evidence limits

This remains a trusted scripted callback fixture. It does not qualify llama.cpp transport, real tokenizer accounting, model correctness, RAM, latency, runtime cleanup, or outer process containment. Actual semantic observations remain zero. No candidate or historical source execution is part of the historical lane.

## CI record

The preceding PR #36 exact head a20f17e340ab1a35ffa8035ab649e552c58304fc passed four workflows: the historical and corrected evidence jobs, native deterministic Linux/macOS/Windows jobs, Python 3.10/3.12/3.13 packaging and test jobs, and agent guidance checks. The earlier Windows line-ending and source-distribution failures were fixed and remain documented on PR #36.

## First exact-head CI findings

PR #37 head bd4d2eca465091c11802b1fb6eac71ecba6c0fda exposed two integration defects. Historical session verification passed in the general evidence workflow, but the session-specific verifier addressed the archived ZIP without its evidence directory prefix. The corrected session workflow failed on that same path issue. Separately, the inherited matched-report lane required the expanded session report to be whole-file identical to the earlier report; the session adapter intentionally adds per-row ledgers. The projection check now requires every frozen matched-report field and row to equal the historical report, while the dedicated session lane separately requires full report bytes to equal the archived PR #31 session candidate. No historical evaluator replay was involved. These corrections are under a new commit and require a fresh exact-head run.

Do not mark the session integration complete before both evidence jobs and all applicable CI finish green on the current head.
