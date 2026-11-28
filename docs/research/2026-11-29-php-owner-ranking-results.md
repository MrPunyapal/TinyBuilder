# Exact PHP owner ranking results

The [protocol and fixtures](2026-11-29-php-owner-ranking-protocol.md) were
frozen before measurement at `08d8974`. The development runner initially
failed while summarizing an empty ambiguity bucket. That run produced no
report. The scorer now handles absent buckets at `3be64d4`. The Rust
candidate was frozen before confirmation at
`68609d70c3ab410d38beb4a1fb61f12b0b7714f2`, and the measured Windows
release probe had SHA-256
`9575f076800f804e52c223f0126968fa1a56b88495eddf9acb2135cace07f5c3`.

`--rank-php-owner` applies a 1,000-point bonus only to literal qualified
requests when an existing ranking scan finds a complete, checked PHP
source containing the exact namespace and direct owner method. The bonus
exceeds the current lexical score ceiling. The existing lexical sort
still decides ties. Unqualified queries and unsupported forms use the
baseline. Ranking does not open another file or expand the four-file
evidence cap. The output adapter independently verifies the selected
snapshot.

## Development and frozen confirmation

In [development](../../benchmarks/results/2026-11-29-php-owner-ranking-development.json),
the namespace comparator missed all six positive tasks. The candidate
completed six and delivered all six spans. All six controls were unchanged.

Confirmation used 24 prompts in six held-back synthetic inventories of
31 to 107 files. The corpus stresses the lexical boundary deliberately.
Files that mention declarations in comments or documentation can score
higher than the actual file under the baseline.

| Check | Original / namespace | Exact owner rank |
| --- | ---: | ---: |
| Positive tasks with all spans | 0/12 | 12/12 |
| Required positive spans | 0/13 | 13/13 |
| Exact owner or explicit ambiguity | — | 12/12 |
| Unresolved alias controls preserved | — | 6/6 |
| Ordinary config payloads preserved | — | 6/6 |

The exact arm resolved eleven single matches and reported one ambiguity
with both exact duplicate definitions. It delivered only expected owner
paths on the positive cases. It preserved the baseline's required spans
and exact control payloads. Scope, budgets, stability and source integrity
passed. A separate regression matched all 48 archived payload hashes
for the old namespace arms.

| Sweep | Original median | Exact rank median / p95 | Overhead versus original |
| --- | ---: | ---: | ---: |
| [1](../../benchmarks/results/2026-11-29-php-owner-ranking-confirmation-1.json) | 7.74 ms | 7.21 / 11.28 ms | −6.9% |
| [2](../../benchmarks/results/2026-11-29-php-owner-ranking-confirmation-2.json) | 8.36 ms | 8.60 / 12.90 ms | 2.8% |
| [3](../../benchmarks/results/2026-11-29-php-owner-ranking-confirmation-3.json) | 8.24 ms | 9.05 / 11.44 ms | 9.9% |

All three timing sweeps passed the 20% gate. Peak observed working set
was 7.30 MiB. Charged context was 12,835 bytes across all prompts,
compared with 25,582 bytes for the namespace comparator.

## Limits and review

Tests verify that comments cannot earn the bonus, the hook receives only
complete checked sources, and the selected read is revalidated after a
same-length fixture rewrite in either direction. The stale-source control
came from a TinyBuilder design-chat review. A ranking-time match that
disappears may leave a stale rank for that one request. The evidence step
reports only what is present in the later checked read.

These cohorts share a fixture generator and emphasize known ranking
failures. Keep this arm opt-in until independently authored projects
confirm it. It does not resolve PHP inheritance or imports, assess
repository-wide uniqueness, or recover evidence outside the checked
inventory and source caps. No models or PHP fixture code ran.

## Reproduce

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
python -m benchmarks.php_namespace_measure --rank-corpus development --lab rust/target/release/examples/retrieval_lab.exe --output new-owner-development.json
foreach ($offset in 0..2) {
    python -m benchmarks.php_namespace_measure --rank-corpus confirmation --order-offset $offset --lab rust/target/release/examples/retrieval_lab.exe --output "new-owner-confirmation-$offset.json"
}
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```
