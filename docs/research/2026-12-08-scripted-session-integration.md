# Scripted session integration evidence

2026-12-08. Draft integration branch codex/scripted-session-integration, stacked on the exact PR #36 evidence head and preserving original PR #31 as a second parent. The corrected matched strategy integration #35 remains in the first-parent ancestry through #36.

## Verification design

Historical evidence is identity-only. The historical job reads the immutable evidence anchor 3970bd4a7241730b22fe4ae983b7c2a4028f73be, verifies the PR #31 artifact archive and all member digests, validates every archived session ledger, and confirms the archived session baseline is the already pinned matched report. It does not reconstruct, compile, or run the historical PR #30 evaluator.

The corrected regression uses the current integrated session adapter with the committed corrected lock and pinned Rust 1.88.0. It generates a separate report and compares the full bytes with the archived PR #31 session candidate. The original candidate SHA-256 is 35aad1ed775643a8505a223cbf712bf94fcb1c4299fa15e0e45287232ae23185 (465,389 bytes); the original baseline SHA-256 is 864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c (245,001 bytes).

The corrected output from exact PR #37 head 9a84c449f5f4338d3544fc7b94e18157b96b6bf2 is also retained at docs/research/evidence/corrected-runs/pr37-9a84c44-corrected-session-evidence.zip. Workflow run 48014284121 / artifact 16145768843 passed the corrected-regression job; archive SHA-256 is 8623900cc2e4d4def4d52815c26e94a23a1165cf1dd2f6b7f4c483ae470561fd. The report member is byte-identical to the historical PR #31 candidate. Full member and artifact provenance is in pr37-9a84c44-session-provenance.json. Other exact-head PR checks were still in progress when this artifact was archived.

The verifier checks all 330 frozen rows, report order and metadata, five arms, request digests, four cumulative callback slots, output allowances, request and response accounting, attempted and staged edit limits, curated planning slots, malformed responses, abstention support, stale evidence, budget rejections, and explicit null semantic correctness. Tests use a small synthetic report fixture and do not depend on repository-only evidence being present in an sdist.

The session unit controls retain successful and failed callback freshness checks, failed callback closure, fifth-call denial, cumulative request/output/edit limits, curated planning accounting, malformed response closure, abstention closure, and the distinction between admitted responses and staged edits. CI retains corrected output in a separately named artifact.

## Evidence limits

This remains a trusted scripted callback fixture. It does not qualify llama.cpp transport, real tokenizer accounting, model correctness, RAM, latency, runtime cleanup, or outer process containment. Actual semantic observations remain zero. No candidate or historical source execution is part of the historical lane.

## CI record

The preceding PR #36 exact head a20f17e340ab1a35ffa8035ab649e552c58304fc passed four workflows: the historical and corrected evidence jobs, native deterministic Linux/macOS/Windows jobs, Python 3.10/3.12/3.13 packaging and test jobs, and agent guidance checks. The earlier Windows line-ending and source-distribution failures were fixed and remain documented on PR #36.

## First exact-head CI findings

PR #37 exact-head runs 48012827142 and 48013333676 / 48013333734 exposed integration defects. The first session verifier addressed the archived ZIP without its evidence directory prefix; the corrected matched-report lane also expected the expanded report with per-row ledgers to be byte-identical to the earlier report. The archive path and exact frozen-field projection were corrected. A later run then showed that planning arms also produce an edit callback for malformed controls, so their archived ledgers correctly record one unparseable edit response. The validator now expects this for all five arms. The archived PR #31 source and runner were never executed; historical verification only read the immutable archive and report.

Do not mark the session integration complete before both evidence jobs and all applicable CI finish green on the current head.

## Exact-head closeout

Task 4 is complete at PR #37 head db9afd634dc4fa14be428a166d982661f3a1680a. All seven applicable workflows passed: historical/corrected evidence (48014852813), scripted-session controls (48014852974), matched proposal controls (48014852987), native deterministic Linux/macOS/Windows (48014852970), Rust native rewrite Linux/macOS/Windows (48014852891), Python 3.10/3.12/3.13 (48014853063), and agent guidance (48014852907). All runs used the exact PR head.

The archived corrected session output is from the source-identical run 48014284121 at head 9a84c449f5f4338d3544fc7b94e18157b96b6bf2. That run's historical and corrected session jobs passed, and the report SHA-256 matches the historical PR #31 session candidate. The later db9afd6 commit only adds that already verified artifact/provenance and documentation; the exact db9afd6 run repeated the corrected comparison successfully.

Independent source review through the existing TinyBuilder project is requested; the prior Maintainer guidance on this workstream specifically required durable artifact provenance, no historical source replay, and complete workflow path coverage. The session workflow now covers the Rust source tree, example support, manifest/lock, evaluator and evidence helpers, evidence directory, tests and affected workflows.
