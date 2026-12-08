# Mock transport integration evidence

2026-12-08. Draft integration branch codex/mock-transport-integration, stacked on PR #37 and preserving corrected PR #32 as a second parent. PR #37 already preserves original #31; corrected #35 and PR #36 remain in the first-parent chain.

## Verification design

The historical lane verifies immutable PR #32 source, lock, artifact archive and member identities from the reviewed evidence anchor 3970bd4a7241730b22fe4ae983b7c2a4028f73be. It reads the original session candidate and separate transport-accounting artifact, validates all 330 rows, and performs no source reconstruction, build, or historical execution.

The corrected lane tests the current integrated session and framed mock boundary with the committed corrected lock and Rust 1.88.0. It separately generates:

- The complete session report, compared byte-for-byte with the archived PR #32 transport candidate and PR #31 session candidate.
- The independent transport-accounting report, compared byte-for-byte with the archived PR #32 accounting member.

Original corrected #32 artifact provenance is run 47787333288 / artifact 16045412517; ZIP SHA-256 0324aeda9a2a940b63780eddf2045b5b3fff514704046bbe685b9fce50c45778. Its session report member is 465,389 bytes with SHA-256 35aad1ed775643a8505a223cbf712bf94fcb1c4299fa15e0e45287232ae23185. Its distinct transport-accounting member is 128,563 bytes with SHA-256 c2e23c30b021a25cf426f0a73f83112f612a2a5d00258cd5ebbc93206d3bab4a.

## Retained controls

All 21 Rust example tests remain required: seven scripted-session tests and fourteen framed-transport/preflight tests. They cover strict object-only frames, duplicate and trailing data rejection, malformed encoding and oversized/truncated input, request/response bounds, timeout/cancellation, stale evidence, transport error attribution, token/context mock limits, curated slots, and response provenance.

Independent accounting checks compare each transport row with its session ledger: slot and admitted-frame counts, transport submissions, curated reservations, request bytes, requested output units, wire-byte framing, and the fixed mock prompt/output counters. These counters are explicitly synthetic and never described as real tokens.

Workflow path filters cover the full Rust source/example support dependency set, manifests and lock, Python evaluators and evidence helpers, evidence artifacts, tests, and affected workflows. A static regression test checks that coverage.

## Evidence limits

This remains a deterministic fixed mock transport. Actual model tokens, semantic observations, RAM, latency, llama.cpp compatibility, process cleanup and outer containment remain unqualified. Candidate admission remains denied. No historical or candidate source execution is part of the historical lane.

## Exact-head closeout

Task 5 is complete. Source-bearing PR #39 head 84b5b158d663ecc01706b57ea4095b2a8219ed54 passed the corrected mock transport comparison and all applicable PR workflows. The current branch head 3d1c87e15b629ea93427e8abd19273d344f22009 adds only the already verified corrected-run archive, its provenance and this closeout note; the source and workflow are unchanged.

All eight applicable workflow runs passed:

- Historical and corrected evidence lanes: 48016851982.
- Scripted runtime session controls: 48016851924.
- Mock transport boundary controls: 48016851988.
- Matched proposal strategy controls: 48016851932.
- Native deterministic Linux/macOS/Windows: 48016852271.
- Rust native rewrite Linux/macOS/Windows: 48016851940.
- Python 3.10/3.12/3.13: 48016852212.
- Agent guidance: 48016852144.

Local Rust 1.99.0 tests passed 21/21. The corrected report and accounting from run 48016493459 / artifact 16147643958 are durably archived and byte-identical to the PR #32 members. No historical source was rebuilt or executed. Mock units remain synthetic; actual token usage and semantic observations remain null/zero.
