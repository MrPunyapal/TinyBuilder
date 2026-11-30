# Retrieval v2.2 — Independent methodological audit

Date: 2026-11-28
Status: Proposed development protocol; not qualification evidence.
Verdict: Conditional GO for a bounded model-free experiment; hold production and multi-edit integration pending independent confirmation.

## 1. Historical evidence and limitations

The pinned November 28 confirmation report records:

| Metric | Normalized | Identifier-aligned | Code-weighted |
|---|---:|---:|---:|
| Complete tasks | 18/24 | 21/24 | 19/24 |
| Required spans | 22/28 | 25/28 | 23/28 |
| Documentation spans | 12/12 | 11/12 | 8/12 |
| Short controls | 4/4 | 4/4 | 4/4 |
| Median latency | 3.21 ms | 3.66 ms | 3.61 ms |
| Overall gate | Reference | Failed | Failed |

The published protocol froze corpus and scorer before measurement. The carrier-handover task required two distant regions in one file and no arm completed it. This motivates multi-region retrieval but does not establish prevalence in real repositories. These are historical repository-reported measurements, not independently reproduced results. No inference, benchmark execution or provisioning was performed in this audit.

## 2. Minimal causal experiment

- A: frozen normalized single-region baseline.
- B: new selector restricted to one region per file.
- C: same new selector allowing up to three regions per file.

B and C must differ only in region-count allowance, with identical candidate generation, scores, tie-breaking, ranking, rendering conventions and context limits. C versus B isolates multi-region delivery; C versus A qualifies against the historical baseline. Keep earlier identifier-aligned and code-weighted arms as frozen historical comparators, not post-hoc selectable baselines. If B provides the same benefits, prefer B.

## 3. Fresh development suite

Four independently authored synthetic repositories, three tasks each; no derivation from earlier fixture lineages. This table is reviewer-side design, not retriever input. Actual source, prompts and exact gold coordinates remain to be authored and frozen.

| ID | Repository | Scenario | Family | Spans |
|---|---|---|---|---:|
| A1 | Parcel routing (Python) | Dispatch and fallback | Distant code | 2 |
| A2 | Parcel routing | Documented delivery restriction | Documentation | 1 |
| A3 | Parcel routing | Short validation helper | Short | 1 |
| B1 | Audio processing (Rust) | Initialization, processing, cleanup | Distant code | 3 |
| B2 | Audio processing | Reconcile implementation and external docs | Mixed cross-file | 2 |
| B3 | Audio processing | Localized calculation | Single region | 1 |
| C1 | Greenhouse monitoring (PHP) | Two separated documented operating rules | Distant documentation | 2 |
| C2 | Greenhouse monitoring | Configuration behavior and specification | Mixed cross-file | 2 |
| C3 | Greenhouse monitoring | Small configuration file | Short | 1 |
| D1 | Invoice reconciliation (TypeScript) | Implementation and distant explanatory comment in same file | Distant mixed | 2 |
| D2 | Invoice reconciliation | Documented exception | Documentation | 1 |
| D3 | Invoice reconciliation | Localized rounding decision | Single region | 1 |
| Total | | | | 19 |

| Exclusive family | Tasks | Spans |
|---|---:|---:|
| Distant multi-region | 4 | 9 |
| Documentation controls | 2 | 2 |
| Mixed cross-file controls | 2 | 4 |
| Single-region controls | 2 | 2 |
| Short-file controls | 2 | 2 |
| Total | 12 | 19 |

Seven documentation spans (including D1's explanatory comment), twelve implementation/configuration spans. Report documentation and mixed strata including relevant distant cases. Pair every task with itself across A/B/C: twelve matched triplets, 36 task-arm observations. Distant complete-task denominator is four; documentation span denominator seven; mixed cross-file denominator two tasks/four spans; single and short each two tasks/two spans.

Construction:
- Distant enclosing ranges exceed one-region allowance, but required regions plus rendering overhead fit unchanged budgets.
- Include realistic decoys, repeated identifiers, misleading comments, irrelevant files; vary early/middle/late evidence locations.
- Short files fully deliverable; cross-file controls feasible without multiple regions.
- B3 multibyte UTF-8 near clipping boundary; C1 CRLF; D2 overlapping candidate windows; D3 near-limit long line.
- Independently adjudicate ambiguous requirements. Freeze prompts, source hashes, gold annotations, scorer, limits and candidate revisions before scoring.
- Do not tune fixtures to guarantee wins. Structural feasibility is not an oracle supplied to the retriever.
- Gold answers, required paths, offsets and scoring annotations stay outside searchable workspace. Only repository root, natural-language query and permitted strategy settings enter retrieval. Score after retrieval returns.
- Reuse source-only, excerpt-development, confirmation and offline Rust harness mechanisms, with new manifests, fixtures and result namespace. Do not modify frozen historical data.

## 4. Scoring and provenance

Hidden manifest records canonical source path, digest and exact half-open byte interval for every mandatory evidence span.

Required-span recall = fully delivered required spans / 19.
Complete-task recall = tasks delivering every required span / 12.

Each gold span counts once only when the verified union of delivered intervals covers every required byte. Partial spans score zero. Three-span tasks require all three for complete credit. Overlapping or adjacent candidate windows may merge; final delivery must be non-overlapping and budget compliant. One merged excerpt can satisfy multiple gold spans, but omitted gaps cannot be represented as continuous source. For example, delivery of one of two distant gold spans scores 1/2 spans and 0/1 tasks; both delivered scores 2/2 and 1/1. Verify actual rendered evidence against source bytes and provenance, not range metadata, keyword matches or semantic similarity. Wrong-file duplicates and fabricated ranges earn no credit. Invalid results remain in denominators and are reported as failures.

## 5. Budget, ranking and scope

Historical protocol specifies four files and 12 KiB per file; limits remain cumulative, not multiplied by region count.

| Layer | Invariant |
|---|---|
| Raw excerpt bytes | Sum actual source bytes in delivered regions |
| Unique source bytes | Union of source intervals, no overlap inflation |
| Rendered evidence bytes | Include paths, range labels, separators, escaping and omission markers |
| Model-facing payload | Include evidence and relevant surrounding prompt overhead |
| Regions | At most three per file after merging |
| Files and ranking | Preserve existing limits and ordered canonical paths |
| Global context | Preserve existing cumulative limit if present |

Three 12 KiB regions from one file violate the per-file cap. Identical effective rendered-context ceilings across arms; if production only caps raw source bytes, preregister a common experimental rendered-byte ceiling. Byte counts do not establish tokenizer/window compliance. Verify UTF-8 boundaries, CRLF, byte versus character offsets, actual clipping and explicit incomplete flags. Impossible over-limit lines belong in unscored boundary controls, not positive recall denominator. Check deterministic ties, inventory, canonical paths, excluded files, symlinks and path escapes. Output-path checks alone cannot prove no unauthorized internal reads. Preserve rank and file admission; extra regions must not silently displace lower-ranked files.

## 6. Additional deterministic controls (outside recall denominator)

| Control | False positive prevented |
|---|---|
| One-region equivalence | Unrelated selector improvements attributed to region count |
| Overlap | Duplicate coverage inflation |
| Three-region saturation | Silent excess regions |
| Budget exhaustion | Displaced lower-ranked files |
| Partial gold span | Incomplete evidence credited |
| Wrong-file duplicate | Text match without provenance |
| Oversized UTF-8 line | Invalid slicing/byte accounting |
| No-evidence query | Indiscriminate retrieval |
| Stale snapshot | Wrong source version |
| Out-of-scope file | Unauthorized evidence |

Also verify full-file versus excerpt metadata and negative edit eligibility controls.

## 7. Latency

Three independent process starts per task/arm, three timed retrieval calls per process, rotating ABC/BCA/CAB and balancing starting order across tasks: 108 starts, 324 timed calls. Identical optimized builds, machine, configuration, cache policy and instrumentation. Include selection, merging, budget enforcement and evidence rendering; exclude process launch and external scoring equally. Report median and p95 of twelve per-task latency medians, paired overhead, peak memory and cold/warm differences where measurable. Primary gate median(C)/median(A) <= 1.20; also report C/B to isolate additional region cost. Repeated timings are not independent recall observations.

## 8. PR #27 boundary

PR #27 describes complete source snapshots, controller-owned edit scope, exact replacement anchors and freshness verification; inert proposal generation, not execution/apply. Benchmark completeness is not file completeness or editing authority.

| Condition | Interpretation |
|---|---|
| All required spans delivered | Task recall success only |
| Three partial excerpts | File remains incomplete |
| Whole file with verified provenance | Potential complete source evidence |
| Complete file outside edit scope | Read-only supporting evidence |
| Anchor unique within excerpt | Full-file uniqueness unproven |
| Source changed | Reject or revalidate stale snapshot |

Independent contract tests must prevent partial excerpts promoting edit eligibility, expanding authorized scope, hiding duplicate anchors in omissions or bypassing freshness. Do not integrate into the proposal path to demonstrate retrieval scores.

## 9. Gates

Preserve HQ's stated gate: >=90% required-span recall, improved distant complete-task recall, no documentation or short/single-region regression, no safety/budget violations, <=20% median latency overhead. On this proposed 19-span suite, >=90% means at least 18/19 (94.7%); 17/19 fails.

Reviewer-proposed operationalization and additional protections:
- Distant complete-task recall strictly improves versus A and B.
- Overall complete-task recall does not decrease versus either.
- No previously covered documentation or mixed cross-file control span lost versus either.
- Single-region and short controls each 2/2 complete.
- Ranking and provenance valid and unchanged; zero observed safety/budget violations.
- Median latency overhead <=20% versus A; disclose C/B.
- Publish paired transitions (both pass, candidate only, reference only, both fail) for tasks and spans for both comparisons. No aggregate gain may hide control regressions.

These additional operational details are reviewer recommendations, not a claim of separate HQ approval. No gate has been measured on this proposed suite.

## 10. Continue, defer, stop

All gates pass with distant gains over B: fresh independent confirmation, not production qualification. Prefer at least two recovered distant tasks in different repositories for broader investment; one may justify narrow follow-up. If B matches C, prefer simpler selector. Reject current candidate for documentation regression, latency or budget failure. Halt qualification immediately for scope, provenance or completeness violation. Single-lineage improvement is insufficient for wider investment. Permit at most one targeted revision for a specific diagnosed cause; the original twelve tasks then remain development data, not independent confirmation. Stop if no causal gain or gates remain unmet. Preserve negative results.

Defer embeddings, AST indexing, vector databases, adaptive region counts above three, training, live inference, larger context windows and multi-edit integration.

## 11. Reviewer checklist

- [ ] Freeze three controlled arms.
- [ ] Freeze four fresh repositories and twelve tasks.
- [ ] Isolate gold from retrieval inputs.
- [ ] Validate all nineteen required spans and fixture feasibility.
- [ ] Verify overlap, provenance and merged delivery.
- [ ] Enforce raw and rendered context limits.
- [ ] Pass UTF-8, long-line and scope controls.
- [ ] Preserve incomplete and edit-ineligible flags.
- [ ] Complete paired latency and recall measurements.
- [ ] Publish all failures and apply frozen gates.

## 12. Limitations and disposition

Historical published results and architectural requirements were reviewed; no independent execution. Current implementation, precise production rendering limits, Rust interface behavior, fixture feasibility, runtime performance and integration compatibility remain unverified. The three arms, repository domains, nineteen-span denominator, stricter regression protections and targeted revision policy are reviewer-selected recommendations. Synthetic development results cannot establish real-repository generalization, model correctness or security qualification.

APPROVE EXPERIMENT, HOLD INTEGRATION. Even perfect 12/12 development recall only warrants independent confirmation.

## References

- [PR #26](https://github.com/MrPunyapal/TinyBuilder/pull/26)
- [Pinned excerpt confirmation report](https://github.com/MrPunyapal/TinyBuilder/blob/49a325741338b48900f94dbd942d02562df772dd/docs/research/2026-11-28-excerpt-confirmation.md)
- [Pinned confirmation protocol](https://github.com/MrPunyapal/TinyBuilder/blob/49a325741338b48900f94dbd942d02562df772dd/docs/research/2026-11-28-excerpt-confirmation-protocol.md)
- [PR #27](https://github.com/MrPunyapal/TinyBuilder/pull/27)
