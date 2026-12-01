# Brick Math retrieval stage profile

The first-character scoring filter improved all three timed Brick
Math comparisons and missed the 20% limit in one. It preserved the
full multiline prototype payload in all 30 task-sweep observations.
The known corpus stayed at 18/20 exact-evidence tasks and 18/20 spans.
The filter remains a disposable experiment.

## Stage attribution

The frozen and instrumented multiline executables agreed on all
15 task-arm payloads. The timers wrap the existing checked-file
reads, line-scoring loop and observer. They exclude process startup
and JSON serialization. The ranking measurement includes candidate
inventory, checked reads and lexical scoring. The guarded observer
includes exact lookup and span construction for qualified tasks, and
window selection for ordinary tasks. Each cell is a median of 15
samples from five rotated launches.

| Brick Math task | Original line scoring | Guarded line scoring | Original checked reads | Guarded checked reads | Guarded observer |
| --- | ---: | ---: | ---: | ---: | ---: |
| BigRational::zero | 116 μs | 518 μs | 577 μs | 552 μs | 313 μs |
| BigDecimal::dividedBy | 94 μs | 637 μs | 591 μs | 548 μs | 263 μs |
| BigInteger::fromBase | 103 μs | 534 μs | 509 μs | 532 μs | 307 μs |
| Manifest | 45 μs | 297 μs | 303 μs | 319 μs | 455 μs |
| Documentation | 76 μs | 427 μs | 485 μs | 468 μs | 710 μs |

Checked-read medians stayed close. Aligned line scoring was the
largest measured increase on the three qualified tasks. Window
selection was the largest added cost on the two ordinary tasks.

## Scoring-filter experiment

Apply the [existing initial-character filter](2026-12-01-php-line-score-results.md)
to the uninstrumented multiline prototype and leave owner ranking off
in both candidates. The filter skips normalization when a token's
first character cannot match a query term. The prior microbenchmark
and preserved payload hashes establish the equivalence checked here.

| Sweep | Original median | Multiline median | Filtered median | Filter overhead |
| --- | ---: | ---: | ---: | ---: |
| 1 | 3.590 ms | 4.392 ms | 4.072 ms | 13.43% |
| 2 | 3.398 ms | 4.290 ms | 4.133 ms | 21.63% |
| 3 | 3.287 ms | 4.022 ms | 3.905 ms | 18.80% |

The baseline is the previous original comparator. The filters reduced
the multiline medians by 2.9–7.3%. The first sweep covered 20 tasks
and the other two repeated Brick Math only. Each arm ran nine samples
per task per sweep, with rotated launch order. No scorer violations
were recorded and source digests stayed unchanged. These are
development measurements. Fresh qualification remains gated on
repeatable latency. [Samples and executable hashes](../../benchmarks/results/2026-12-01-brick-scoring.json)

## Reproduce

Prepare the baseline and multiline executables in a disposable worktree
with the [multiline instructions](2026-12-01-php-multiline-replay.md).
Use the same pinned source trees and existing optimized toolchain.

```powershell
$diag = 'E:/path/to/PR-26/benchmarks/diagnostics/php-syntax-20261201'
$filter = 'E:/path/to/PR-26/benchmarks/diagnostics/php-line-score-20261201/initial-filter.patch'
$scratch = (Get-Location).Path
$env:PYTHONPATH = $scratch
git apply --unidiff-zero "$diag/brick-profile.patch"
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe brick-profiled.exe
python "$diag/brick_profile.py" $scratch E:/php-lexer-trees
git apply --reverse --unidiff-zero "$diag/brick-profile.patch"
git apply --unidiff-zero $filter
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe brick-filter.exe
python "$diag/brick_filter.py" $scratch E:/php-lexer-trees
```

The existing benchmark guidance already covers paired timing
and payload parity. The profiling patch is diagnostic only.
