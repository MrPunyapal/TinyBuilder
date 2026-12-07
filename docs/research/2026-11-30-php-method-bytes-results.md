# PHP method evidence under a byte budget

The experimental byte-budget arm recovered all six methods previously
omitted by the 16-line cutoff. Keep the arm opt-in. It met the aggregate
latency limit in all three sweeps, while Illuminate Collections exceeded
the per-project limit each time.

The [frozen protocol](2026-11-30-php-method-bytes-protocol.md) and scorers
are at `b15392981d100ce5c2cb6e51eb1e5622825b695c`. The candidate is at
`8291963bc5948f09b5632391baeba12f569c3f55`. The measured Windows release
example has SHA-256
`061b6c9264b5167fa10a95446c5e254485b7da45c44a44a4fcdea61366467d1d`.

## Correctness

All seven fresh development cases passed. The arm returned complete
methods at the 12,288-byte limit, including the range label in the
budget. One byte over the limit produced an explicit omission. When
two owners remained possible and one method was oversized, both
candidate identities remained visible. Separate Rust tests cover UTF-8
with CRLF at the byte boundary and fallback for an unsupported
multi-namespace file. [Development data](../../benchmarks/results/2026-11-30-php-method-bytes-development.json)

Each replay across six pinned upstream trees returned 29/30 complete
tasks and 29/30 exact spans. Original normalized retrieval returned
26/30, and the line-limited namespace and ranking arms each returned
23/30. The byte arm completed all 18 qualified tasks and 11/12 ordinary
tasks. The remaining miss was Composer Semver's ordinary intersection
lookup. The replay recovered Composer Semver's Bound::compareTo and
VersionParser::normalize, League Container's has, Symfony Console's
Application::find, Illuminate Collections' Arr::get, and Laravel Cache's
Repository::get.

All ordinary namespace payloads were preserved. The 270 comparison
payload hashes across the three runs matched the archived baseline.
The scorer found zero wrong-owner or scope violations, no losses of
reference evidence, and no source mutations. The upstream corpus
informed the change, so these runs measure recovery and regression.
Promotion requires fresh independent evidence.

## Windows replay measurements

| Sweep | Original median | Namespace median | Byte median | Byte p95 | Median overhead vs. original | Illuminate Collections | League Container |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5.313 ms | 5.862 ms | 5.777 ms | 143.058 ms | 8.7% | 41.2% | 21.0% |
| 2 | 4.990 ms | 5.421 ms | 5.482 ms | 145.798 ms | 9.9% | 27.1% | 10.4% |
| 3 | 5.225 ms | 5.989 ms | 5.986 ms | 158.307 ms | 14.6% | 43.0% | 8.5% |

Project columns show median overhead against original normalized
retrieval. Within Illuminate Collections, the incremental change
against the namespace arm ranged from -1.7% to +3.2%. All other
projects stayed within the 20% limit, except League Container in the
first sweep. The arm delivered 262,026 context bytes per sweep versus
250,660 for the namespace comparator. Highest sampled working set
was 12,562,432 bytes (11.98 MiB). These are local retrieval probe
measurements. [Sweep 1](../../benchmarks/results/2026-11-30-php-method-bytes-upstream-1.json)
· [Sweep 2](../../benchmarks/results/2026-11-30-php-method-bytes-upstream-2.json)
· [Sweep 3](../../benchmarks/results/2026-11-30-php-method-bytes-upstream-3.json)

## Reproduce on Windows

Use a fresh output directory outside the repository. The preparation
command is needed only if the pinned upstream source trees are absent.

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
$lab = Resolve-Path rust/target/release/examples/retrieval_lab.exe
$source = 'E:/new-php-upstream-snapshots'
$results = Join-Path ([System.IO.Path]::GetTempPath()) ([guid]::NewGuid())
New-Item -ItemType Directory -Path $results
python -m benchmarks.php_byte_evidence_measure --lab $lab --output "$results/development.json"
python -m benchmarks.php_upstream_measure --source-root $source --prepare-only
foreach ($offset in 0..2) {
    python -m benchmarks.php_upstream_measure --byte-methods --source-root $source --lab $lab --order-offset $offset --output "$results/upstream-$offset.json"
}
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```
