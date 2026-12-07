# Retrieval v2.2 design research

This is a Markdown synthesis of the
[design research](https://chatgpt.com/g/g-p-6b06ecc405488191ba47407bedcce945-tinybuilder/c/6b0a8d2e-6528-83ee-85b9-f96762a35699)
and [HQ review](https://chatgpt.com/g/g-p-6b06ecc405488191ba47407bedcce945-tinybuilder/c/6b088195-4d5c-83ee-816a-3a606d6206bb).
The research chat worked from supplied evidence and did not independently
verify the Rust implementation. The historical results and same-file
failure are in the [independent confirmation](2026-11-28-excerpt-confirmation.md).

## Recommended experiment

A single contiguous window can miss useful evidence despite ranking the
correct file first. Preserve file ranking and existing byte limits while
testing up to three non-overlapping regions in each selected file. Keep
the original normalized and identifier-aligned arms frozen. Use the
identifier-aligned single excerpt as the candidate's fallback.

Reuse normalized identifier matches and true source offsets. Greedily
select windows by marginal distinct term coverage, total coverage and
source order. Admit a split only if it retains the reference terms, adds
coverage, stays within the region and byte limits, and preserves source
provenance. Duplicate terms and overlapping windows must not create
credits. A bounded global optimizer could avoid greedy local optima but
would add parameters and repeated combination work. Defer it until a
measured failure justifies it.

Charge region labels and omitted-gap markers to the same evidence budget.
Preserve line numbers, UTF-8 boundaries and the explicit incomplete flag.
Keep the representation in the lab. An excerpt may cover every benchmark
span while remaining unsuitable for the full-file edit snapshot. The
multi-edit and execution workstreams remain independent.

## Open limitations

Distinct term coverage is only a surrogate for useful evidence. Two
distant uses of one identifier may both matter while matching the same
terms. The development suite should contain that case. Verify source-read,
file-count, excerpt and rendered-context limits at the pinned commit.
Byte budgets alone establish no tokenizer-window guarantee. Freeze the
candidate-pool limit, trial protocol and expected evidence before scoring.
