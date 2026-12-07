# PHP namespace evidence and ambiguity results

The [protocol and fixtures](2026-11-29-php-namespace-protocol.md) were
frozen before measurement. The final candidate and scorer were frozen
at `b2818a84f8fd3fb9faa146ad6d4081a748b68764`. Its Windows release lab
binary had SHA-256
`49f948141c06a5157c2abc4303242954c309148890ec14d2670c7b52ee074191`.
The 16 prompts use five independently laid out synthetic PHP sources.

`--namespace-php` uses already-ranked and checked PHP snapshots. It
can match a literal namespace-qualified class, a leading-backslash
global name, or an unqualified class name. It reports
`single_in_context`, `ambiguous`, or `unresolved` under the
`ranked_checked_files` scope. Ambiguous cases retain every detected
candidate even if some evidence cannot fit. Each candidate identifies
its path, owner, method and evidence inclusion. A candidate whose method
exceeds the lab limit stays in the metadata while its source is omitted.

| Check | Result on every final sweep |
| --- | ---: |
| Exact owner and method with a single match in context | 8/8 |
| Explicit ambiguity with the expected candidate list | 3/3 |
| Unresolved controls for an alias, an inherited method, a braced namespace and a false owner in comments | 4/4 |
| Ordinary short-file payload control | 1/1 |
| Required spans for positive cases | 14/14 |

The frozen scoped arm also contained all 14 positive spans. The gain
is precise attribution and an explicit ambiguity result. Original
normalized contained all spans in 9/11 positive tasks. The final arm
emitted 14,964 charged context bytes across all tasks, versus 17,708 for
the scoped arm. It did not widen the ranked file set. Exact bytes,
coordinates, budget, scope, stability, and source integrity checks passed.

| Final sweep | Original median | Namespace median / p95 | Overhead versus original |
| --- | ---: | ---: | ---: |
| [1](../../benchmarks/results/2026-11-29-php-namespace-final-1.json) | 1.46 ms | 1.65 / 2.95 ms | 12.7% |
| [2](../../benchmarks/results/2026-11-29-php-namespace-final-2.json) | 1.84 ms | 1.63 / 2.94 ms | −11.4% |
| [3](../../benchmarks/results/2026-11-29-php-namespace-final-3.json) | 1.77 ms | 1.70 / 2.61 ms | −4.4% |

All three final sweeps met the protocol's median threshold. The median
difference changed direction across runs. Peak observed working set was
6.55 MiB. The [first](../../benchmarks/results/2026-11-29-php-namespace-1.json),
[second](../../benchmarks/results/2026-11-29-php-namespace-2.json), and
[third](../../benchmarks/results/2026-11-29-php-namespace-3.json) initial
sweeps remain archived separately from the final candidate.

The TinyBuilder design chat recommended controls for duplicates outside
the ranked set and ambiguity when a method exceeds the evidence budget.
Both are now covered by local regression tests. One match inside the
four-file context does not establish repository-wide uniqueness.
A separate replay matched all 120 archived payload hashes from the five
previous PHP scope arms across 24 cases.
Only directly declared methods in the supported source grammar are
resolved. Aliases, inherited methods, braced namespace syntax and
ranking omissions remain separate problems. Keep the arm opt-in. No
PHP fixture code or model ran.

## Reproduce

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
foreach ($offset in 0..2) {
    python -m benchmarks.php_namespace_measure --order-offset $offset --lab rust/target/release/examples/retrieval_lab.exe --output "namespace-$offset.json"
}
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```
