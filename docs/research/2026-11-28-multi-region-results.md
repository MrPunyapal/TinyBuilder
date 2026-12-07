# Retrieval v2.2 development results

This lab prototype applies the [design](2026-11-28-retrieval-v22-design.md)
and [audit](2026-11-28-retrieval-v22-audit.md). Cases were committed at
`c328238` and the scorer at `e09a120` before measurement.
The prototype reuses the identifier-aligned ranks and fallback. It tests
up to three whole-line regions per file from the best 64 candidate
windows. The prototype uses a four-line radius to bound per-anchor
work. It reserves labels and gap markers within the 12 KiB file budget.
The existing source scanner is capped at 256 KiB. A partial scan falls
back to one excerpt. Four ranked files bound task evidence to 48 KiB
under this lab accounting. Benchmark JSON and model prompt overhead are
separate. There is no tokenizer claim.

| Final arm | Complete tasks | Required spans | Documentation | Distant tasks | Median / p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original | 8/12 | 12/17 | 4/6 | 0/4 | 2.53 / 3.75 ms |
| Aligned | 8/12 | 12/17 | 4/6 | 0/4 | 2.60 / 3.56 ms |
| Multi-region | 11/12 | 16/17 | 6/6 | 3/4 | 3.00 / 4.84 ms |

Context including added region metadata fell from 134,932 to 101,996
bytes across the suite. Peak probe working set was 6.55–6.70 MiB.
The paired scorer observed no control regression, invalid evidence or
scope or budget violation. The separate one-region diagnostic matched
the aligned output. Only the repeated-identifier case remained
incomplete. Distinct-term coverage cannot distinguish two distant
occurrences on its own.

The [initial run](../../benchmarks/results/2026-11-28-multi-region-initial.json)
showed the same recall with 29.5% median overhead. After correcting the
diagnostic to evaluate the same selection pipeline and making a failed
second read fall back, the [final run](../../benchmarks/results/2026-11-28-multi-region-final.json)
showed 18.5% overhead. The different timing runs do not establish a
reliable latency pass. No fixtures, gold spans or gates were changed.

Keep the result as an experimental read-only probe. The shared context
and edit interface still carry contiguous evidence. There is no path
from these split regions to edit authorization. Preserve both runs at
the development checkpoint. Promotion needs independent evidence,
including repeatable latency and coverage of repeated identifiers.
No models or fixture code ran.

```text
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
python -m benchmarks.multi_region_measure --lab RETRIEVAL_LAB --output NEW_REPORT_JSON
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```
