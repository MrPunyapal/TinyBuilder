# Constrained factual retrieval pilot — model-free closure, 2026-12-23

The corpus, questions, common grammar and independent external oracle were frozen
at `ea0aacfe9ec8d97b54f1a40d597fbb71890c04c7` **before** running retrieval.
No task was replaced, reworded or tuned against the measured results.

## Model-free comparison

The four preview rows use the same frozen eight-file corpus, lexical distinct-word
baseline and production TinyBuilder retrieval. Both arms use the same whole-file
packer (at most three files and 1,024 source bytes). The same nine-alternative
grammar and instructions would have applied to both arms. The oracle was read
only by the separate test/evaluation step, never by the preview or retrieval.

| Task | Arm | Packed paths | Source bytes | Complete oracle evidence | Retrieval-neutral pair |
|---|---|---|---:|---|---|
| C | lexical | app/Policies/BookingPolicy.php; app/Http/Controllers/BookingController.php | 745 | no | yes |
| C | tinybuilder | app/Policies/BookingPolicy.php; app/Http/Controllers/BookingController.php | 745 | no | yes |
| D | lexical | app/Policies/ParcelPolicy.php; app/Http/Controllers/ParcelController.php | 806 | no | yes |
| D | tinybuilder | app/Policies/ParcelPolicy.php; app/Http/Controllers/ParcelController.php | 806 | no | yes |

Both tasks returned **byte-identical prompts** across retrieval arms. Both
retrievers found the policy and controller, but omitted the authoritative
model helper. Each arm retrieved one of the two required definitions for
each task, so complete evidence is 0/2 for each arm.

Under the predeclared rule, both pairs are retrieval-neutral and **no
live completion is eligible**. This is not a semantic tie or evidence that
either model can answer correctly. No model was called, no ordered tokenizer
vectors or runtime binding were constructed, and no trial IDs were reserved.
No convenience replacement tasks or retrieval tuning were performed.

- Model-free retrieval contrast: 0/2 task pairs.
- Complete source evidence: lexical 0/2, TinyBuilder 0/2.
- Semantic correctness: unobserved, 0 live calls.
- Mechanism benefit: not demonstrated.
- Resource/latency inference comparison: not applicable.

The finite evaluator is independently exhaustively tested on all eight
substantive triples, unknown, invalid/truncated input, both task oracles,
and both evidence-presence conditions. It records partial fact correctness
and joint evidence availability without claiming causal evidence use.
It is test-only; the example has no live runtime path. The separate
grammar string is frozen but runtime compatibility has not been exercised.
The source preview is deterministic and the exact manifest is frozen.

This result points to the actual problem: in these two tasks both retrieval
methods select action-oriented files but omit the helper definition needed
to answer. Adding new random pairs after inspecting these results would
bias the pilot. Improve and evaluate retrieval separately on a larger,
pre-frozen corpus using disjoint development and held-out sets, then test
same-model factual correctness only if an independently selected held-out
corpus yields a useful contrast. Do not change or rerun the prior eight
consumed cells, tune these fixtures, or claim general coding readiness.

The earlier [eight-cell experiment](2026-12-23-laravel-pair-results.md)
and [free-form scoring audit](2026-12-23-laravel-evaluation.md) remain unchanged.

Offline Windows verification: 3 focused tests and full all-targets Rust suite (259 passed, 3 ignored, zero failures); ordinary example cargo check passed. No model calls or Codex usage.
