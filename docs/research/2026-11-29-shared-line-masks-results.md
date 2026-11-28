# Shared line masks on broader PHP retrieval fixtures

The lab arm shared the normalized masks produced during aligned excerpt
selection with the split-region selector. Masks are scoped to the current
query and checked source snapshot. The region selector still verifies
the exact full-line bytes before it uses masks to choose output. Oversized
or scan-capped evidence retains the existing fallback.

The [protocol and corpus](2026-11-29-shared-line-masks-protocol.md) were
frozen before execution at `18b950ef0a916d76b05748ad09238e1bdded3d0b`.
The release lab binary was
`eb5496ffe6d13c1f3ade28d66b865d5d9a7a687f8ac8f347498461471182234e` (SHA-256).
Three Windows sweeps each compared nine trials per case and arm. All 648
paired outputs matched the source-reuse arm exactly after excluding only
timing and peak memory fields. The exact-byte, scope, stability, budget
and source-integrity checks passed. The historical three arms also matched
their archived evidence on all 24 previous confirmation cases.

## Latency

| Sweep | Original median | Source reuse median | Shared masks median / p95 | Shared masks vs source reuse | Shared masks overhead vs original |
| --- | ---: | ---: | ---: | ---: | ---: |
| [1](../../benchmarks/results/2026-11-29-shared-line-masks-1.json) | 3.88 ms | 4.28 ms | 4.16 / 5.56 ms | 2.8% faster | 7.2% |
| [2](../../benchmarks/results/2026-11-29-shared-line-masks-2.json) | 3.89 ms | 4.18 ms | 4.12 / 5.21 ms | 1.6% faster | 5.8% |
| [3](../../benchmarks/results/2026-11-29-shared-line-masks-3.json) | 4.00 ms | 4.22 ms | 4.24 / 5.01 ms | 0.6% slower | 6.2% |

Both variants stayed under 20% versus original normalized in every sweep
on this development corpus. Peak observed working set for shared masks was
6.89 MiB. Source reuse was already within the budget, and the incremental
median improvement changed direction. The earlier failed sweeps on the
smaller corpus remain valid. Keep this switch in the lab for comparison.

## Recall

Original normalized completed 16/24 tasks and delivered 23/32 required
spans. Both source-reuse variants completed 20/24 and delivered 27/32, below
both 90% targets. They completed all four directly supported declaration
pairs, eight documentation queries and eight short-file queries. The
following four cases account for all five missing spans.

- **Returns.** The distant multiline signature was outside the
  declaration scanner's grammar. The fallback delivered the first method.
- **Signals.** The prompt named a class explicitly. It returned the early
  same-name method; the required method in the named class was at lines
  573–576. The current declaration grammar does not model class ownership.
- **Settlement.** The selected windows included the documentation and
  reached line 7 of the implementation. The grader required lines 6–8,
  including the closing brace. This is a window-boundary miss.
- **Audit.** Three same-name definitions make the pair request ambiguous.
  The conservative fallback delivered one definition. The scorer required
  all three spans as evidence to explain that ambiguity.

The design chat flagged term limits, tie behavior, UTF-8 boundaries,
cache lifetime and allocation overhead. Local tests address a clipped
multibyte line, CRLF, missing newline, a same-length source rewrite,
multiple queries and unmatched terms, a query beyond the term cap, and
capped scans. The paired corpus checks path and evidence equivalence.
The review was advice based on the design description.

Prioritize scope-aware evidence and window boundaries before further
caching. A new lab-only experiment can compare a single later window
that preserves reference matches with the current requirement for two
regions. Use new fixtures with class-qualified requests and same-name
decoys. Keep the native CLI and frozen proficiency oracles unchanged.

## Reproduce

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
foreach ($offset in 0..2) {
    python -m benchmarks.multi_region_measure --declarations --reuse-source --line-masks --order-offset $offset --lab rust/target/release/examples/retrieval_lab.exe --output "line-masks-$offset.json"
}
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```

## Exact-head peer review and scorer audit

The design chat reviewed the public code at `bead5cc`. It found that
a payload mismatch could be recorded while the scorer still exited
successfully. The scorer now writes the report and returns a nonzero
status for shared-mask payload mismatches. A regression test injects
a difference in the visible completeness flag that leaves the other
scope and stability checks green.

The [separate audit sweep](../../benchmarks/results/2026-11-29-shared-line-masks-audit.json)
stores nine SHA-256 digests per case and arm. All 216 paired digests
matched. Hashes cover canonical JSON with sorted keys and UTF-8 encoding,
excluding only timing and peak memory. The audit sweep was added after
review and is kept separate from the three predeclared latency sweeps.
The archived digests support trial-level comparison. Replaying full
payloads requires the recorded fixtures and lab binary.

The peer review found no concrete problem with mask lifetime or new
source writes. Its review was static. The payload comparison measures
observable lab output. In particular, it does not compare suppressed
contiguous excerpts or unreported error details in every case.
