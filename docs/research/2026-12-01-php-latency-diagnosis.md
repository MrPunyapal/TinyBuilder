# PHP retrieval latency diagnosis

Experiments on Windows at lab head
`bea4fdb89821fe65d69bf11c4b4d0c9b765a5824` used the same six pinned
upstream trees as the [byte-budget replay](2026-11-30-php-method-bytes-results.md).
The proposed line-mask reuse saved time on Illuminate Collections and
still missed the per-project gate in all three sweeps. Keep the current
experimental lab options. The tested patch was confined to a disposable
worktree.

## Stage diagnosis

The release example was measured before and after adding diagnostic
timers. Five Collections cases and five arms were paired across five
launches per binary per case and arm, with three measurements per
launch. All 25 case/arm payloads matched in both stage sweeps. Pinned
source inventory snapshots were unchanged. Stages are in-process and
exclude startup and JSON serialization. The ranking timer covers
inventory enumeration, checked reads and lexical scoring together.
The separate excerpt timer covers the selected-file reads and
construction. The observer timer covers PHP namespace resolution or
window selection according to the path used. Read time includes path
resolution and decoding. Compute time is calculated on each sample
before taking the median. [Raw samples](../../benchmarks/results/2026-12-01-php-latency.json)

| Collections task | Original read | Aligned read | Original excerpt compute | Aligned excerpt compute | Namespace observer |
| --- | ---: | ---: | ---: | ---: | ---: |
| Collection::all | 583 μs | 641 μs | 325 μs | 903 μs | 424 μs |
| LazyCollection::all | 619 μs | 629 μs | 333 μs | 895 μs | 399 μs |
| Arr::get | 613 μs | 627 μs | 559 μs | 1,470 μs | 634 μs |
| Manifest | 427 μs | 457 μs | 215 μs | 596 μs | 719 μs |
| Ordinary source | 552 μs | 619 μs | 369 μs | 924 μs | 1,036 μs |

Ranking varied between samples with no consistent increase. On all five
cases, the aligned path spent more time constructing the excerpt after
the read. The two ordinary tasks also paid a separate window-selection
cost. The existing shared-mask arm provides timing context, but omits
PHP scope and edge options. Use the matched experiment below to estimate
the effect of sharing masks with those options enabled.

## Matched mask experiment

The candidate changed one argument in `retrieve_lab_php_windows`
from `RegionSource::Reuse` to `RegionSource::ShareMasks`. Both paths
used the same query, ranking, structural hints, and checked snapshot.
Three uninstrumented sweeps each covered 30 tasks in six pinned
repositories, with nine samples per arm and task and rotated order.
The candidate matched the frozen byte arm's full payload hashes in
all 90 task comparisons, including all six previously recovered methods
and the remaining Composer Semver miss. The trees matched their pinned
digests and remained unchanged. Peak sampled candidate working set
was 13,295,616 bytes (12.68 MiB).

| Sweep | Collections original | Frozen byte arm | Shared-mask candidate | Candidate overhead vs. original | Overall overhead |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 3.568 ms | 4.622 ms | 4.469 ms | 25.25% | 19.98% |
| 2 | 3.549 ms | 4.366 ms | 4.285 ms | 20.74% | 15.41% |
| 3 | 3.352 ms | 4.415 ms | 4.139 ms | 23.48% | 6.42% |

Relative to the frozen byte arm, Collections improved 1.9–6.3% across
sweeps. The proposed 20% per-project constraint still failed. The
profile and replay justify examining aligned line scoring separately
before another optimization attempt. New independent PHP fixtures
remain necessary for qualification.

The first measurement driver keyed archived records by display name and
reported an apparent parity failure. Laravel Config and Cache both
have a `framework-Repository-get` display name. The two current
binaries agreed on the Config payload in a direct comparison. The
driver now uses repository, name and required path, and asserts unique
keys before comparing all cases. Required paths remain in the scorer.
A separate ordered audit reverified all 270 archived comparator hashes
from the November 30 report.

## Reproduce

Use a disposable checkout at the measured head and the existing pinned
source trees. Build the release example with the same Rust toolchain for
all three binaries. Copy each build to the scratch directory before the
next build. Run the commands from the disposable checkout.

```powershell
$scratch = 'E:/new-php-latency-results'
$pinned = 'E:/php-public-qualification-688cd0c'
$evidence = 'E:/path/to/PR-26/benchmarks/diagnostics/php-latency-20261201'
New-Item -ItemType Directory -Path $scratch
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe "$scratch/frozen.exe"
git apply --unidiff-zero "$evidence/profile.patch"
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe "$scratch/profiled_read.exe"
git apply --reverse --unidiff-zero "$evidence/profile.patch"
$window = 'rust/src/context/multi_region.rs'
$body = [IO.File]::ReadAllText((Resolve-Path $window))
$old = 'retrieve_regions(project, task, limit, symbol, RegionSource::Reuse, windows)'
$new = $old.Replace('::Reuse', '::ShareMasks')
[IO.File]::WriteAllText((Resolve-Path $window), $body.Replace($old, $new))
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe "$scratch/mask_candidate.exe"
$env:PYTHONPATH = (Get-Location).Path
python "$evidence/profile.py" $scratch $pinned
python "$evidence/compare.py" $scratch $pinned
```
