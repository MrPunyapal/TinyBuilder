# Why multi-region retrieval missed confirmation

This investigation diagnoses the frozen prototype and keeps its original
[confirmation results](2026-11-28-multi-region-confirmation.md) intact.
Run the original Rust candidate from `44037156dd1ae20803e6627a01c5decf83f217c7`
and use the fixtures frozen at `9aee974b079c802624f588bbe8101db4fac0f73d`.
The query variants below are post-hoc diagnostics. They do not rescore the
confirmation set.

## Three separate failure mechanisms

| Miss | Verified mechanism | Local control |
| --- | --- | --- |
| Six repeated-definition tasks | Window scoring tracks distinct normalized tokens. A second occurrence with the same term bits contributes zero, so it cannot enter the selection. A split must also add terms beyond the reference excerpt. | The original `checkCoverage` query returned lines 1–151. Naming the payer and expiry concepts separately returned ranges 29–37 and 474–480, covering both definitions. |
| Invoice settlement implementation | The implementation window and the selected documentation window both cover `settlement`. Once the documentation and subtotal windows have been selected, the settlement implementation adds no new term. | Adding the distinguishing term `payment` retrieved lines 534–540 alongside the original two regions and the configuration file. |
| Tide packet limit | The fixture formatter lowercased the whole PascalCase identifier to `tidepacketlimit`. The normalized lab tokenizer splits the identifier in source into `tide`, `packet` and `limit` before case folding. The query and relevant file had zero shared terms. This affected all three arms. | Both the properly cased symbol `TidePacketLimit` and the natural-language query `tide packet limit` retrieved the intended file. An archive distractor also ranked via the word `tide`. |

The Tide miss is a query-construction artifact and a real limitation for
users who type a fully lowercased, unsplit symbol. Preserve the frozen
case and report that behavior separately in future fixtures. The
[candidate filter and fallback](../../rust/src/context/multi_region.rs#L96)
and the [tokenizer](../../rust/src/context.rs#L203) explain the two distinct
layers involved.

## Where the additional latency comes from

A temporary release build used `Instant` to time the aligned retrieval
call, query-mask construction, each extra `excerpt_source` call and each
subsequent `select_regions` call. Five process starts per case gave up to
15 observations per case. The timings exclude trace output and JSON
serialization. The exact-evidence scorer confirmed matching output on all
24 cases against the original binary and frozen report. One no-context
case stopped before these timers could be reported.

Among the 21 cases that reopened a file, medians of case medians were:

| Stage | Time |
| --- | ---: |
| Aligned ranking and excerpt retrieval | 5,382 µs |
| Extra query-mask construction | 14 µs |
| Resolve, reopen, bounded read and UTF-8 decode | 422 µs |
| Scan lines, form windows and select regions | 485 µs |

The extra reread and window selection have comparable costs. The reread
timing includes path and file checks, so it is not a pure disk I/O number.
Returning the validated source and reusing its line masks could remove
duplicate work while preserving the file checks. These instrumented stage
samples describe where time went on one host. The frozen paired sweeps
remain the evidence for the 20% latency gate.
[Raw stage samples and term traces](../../benchmarks/results/2026-11-28-multi-region-stage-profile.json)

## Next model-free experiments

1. For requests that explicitly ask for multiple instances of one symbol,
   test a second exact declaration window from a different source range.
   Compete within the existing region and byte limits. Use matching
   comments, string literals and ordinary callers as distractors. A
   single-instance query must not start returning a second region merely
   because the identifier repeats.
2. Independently test clause-level coverage for mixed requests. A rule
   excerpt mentioning the same noun as an implementation clause should
   compete for the rule clause, while evidence for the implementation
   remains separately scored. Include cases where documentation is the
   only required source and where a code-looking match is irrelevant.
3. Treat compact-identifier recall as a separate ranking ablation. Restrict
   any folded matching to complete symbol candidates, and test common
   names, unrelated concatenations and correctly spaced prompts.

Use new development fixtures for these experiments and fresh confirmation
for any later qualification. Preserve the original 90% recall criteria,
20% latency comparator, product behavior and edit permissions. No inference
or fixture code execution was needed for this diagnosis.
