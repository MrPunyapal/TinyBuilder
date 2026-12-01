# Identifier normalization and line scoring

The first-character filter reduced isolated line-scoring time by
24.5–33.1% on the five selected Illuminate Collections cases and did
not clear the 20% end-to-end latency limit. The prototype stayed in a
disposable worktree at `d67f221d5d02085d309d0312804085990b7d3578`.
No retrieval implementation change is part of this checkpoint.

## Isolated measurement

The previous profile showed additional excerpt computation after the
checked read. This follow-up used the long-file paths returned by the
frozen aligned retriever for five Collections prompts. Source-only
replay kept scorer-owned expected paths out of retrieval. The profiler
extracted the actual tokenizer, query normalization and mask functions
from the experimental Rust source. It timed line iteration, identifier
normalization with term emission, and full scoring in separate passes
over the same checked-in public input. The normalization-only pass
uses a black-box callback. The difference between passes estimates
the effect of lookup and accumulation with a different compiler
call site. These measurements do not give an exact CPU-time partition.
Each row is the median of 17 rotated samples after four warm-up
cycles, with eight scans per sample. [Previous stage diagnosis](2026-12-01-php-latency-diagnosis.md)
· [Raw samples](../../benchmarks/results/2026-12-01-php-line-score.json)

| Collections task | Scored lines | Normalize and emit | Frozen score | Filtered score |
| --- | ---: | ---: | ---: | ---: |
| Collection::all | 4,018 | 496.6 μs | 636.0 μs | 480.2 μs |
| LazyCollection::all | 4,018 | 491.3 μs | 665.1 μs | 483.2 μs |
| Arr::get | 6,612 | 846.4 μs | 1,153.7 μs | 820.3 μs |
| Manifest | 2,594 | 335.9 μs | 466.5 μs | 334.6 μs |
| Ordinary source | 4,018 | 492.4 μs | 684.1 μs | 457.4 μs |

For aligned excerpt scoring, the candidate precomputes the ASCII
initials of the normalized query terms. It rejects an identifier
before case conversion, inflection handling and map lookup when the
first character cannot match. Both inflection rules preserve the first
ASCII character after lowercasing. The filter uses the existing
tokenizer's boundaries and applies only to aligned line scoring. The
ranking and standalone split-window pass keep their previous scoring
paths. Exact mask equality held on all 21,260 inspected line
observations and focused controls for UTF-8, CRLF, acronyms, digits,
inflected words, and 79–81 byte identifiers.

## End-to-end retrieval

Three uninstrumented sweeps held the pinned six-repository corpus,
ranking, scope and byte budget fixed. Each sweep paired 30 tasks
across the original normalized arm, the frozen byte-budget arm and
the candidate with byte-budget evidence. Nine samples per task and
arm used rotated launch order. All 90 candidate payload digests
matched the frozen and archived byte-budget payloads, including the
six recovered methods. Pinned trees remained unchanged. The frozen
executable SHA-256 begins `061b6c92`, and the candidate begins
`4a9e8752`. The raw evidence records their full hashes. Candidate
peak sampled working set was 13,832,192 bytes (13.19 MiB).

| Sweep | Collections original | Frozen byte arm | Filtered byte arm | Overhead vs. original | Overall overhead |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 3.444 ms | 4.702 ms | 4.605 ms | 33.71% | 10.85% |
| 2 | 3.374 ms | 4.773 ms | 4.537 ms | 34.47% | 3.64% |
| 3 | 3.454 ms | 4.943 ms | 4.394 ms | 27.21% | 10.59% |

Collections was 2.1–11.1% faster than the frozen byte-budget arm.
Overall candidate timing against that arm varied from 13.9% faster
to 4.1% slower. Each project outside Collections met 20% in all
sweeps. The filter still misses the Collections gate. These are
replays of a corpus used for diagnosis and do not qualify the option
for integration. The independent methodology audit recommends holding
integration and using a new frozen confirmation suite for any future
promotion. Its 12-task proposal is a design, with no measured recall.
[Full archived audit](https://github.com/MrPunyapal/TinyBuilder/blob/cca424e9c32344d01c9d0d969e96ab79030145da/docs/research/2026-11-28-retrieval-v22-audit.md)

## Reproduce

Run from a disposable checkout at the measured head. Supply the existing
pinned source trees and the path to the diagnostics directory from this
PR. Build the reference and candidate with the same Rust toolchain and
copy the reference executable before applying the patch. The scripts
use a separate scratch directory for artifacts.

```powershell
$scratch = 'E:/new-php-line-score-results'
$pinned = 'E:/php-public-qualification-688cd0c'
$diag = 'E:/path/to/PR-26/benchmarks/diagnostics/php-line-score-20261201'
New-Item -ItemType Directory -Path $scratch
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe "$scratch/frozen.exe"
git apply --unidiff-zero "$diag/initial-filter.patch"
python "$diag/profile_source.py" rust/src/context.rs "$scratch/line_score_profile.rs"
rustc --edition 2021 -C opt-level=3 -C codegen-units=1 "$scratch/line_score_profile.rs" -o "$scratch/line_score_profile.exe"
$env:PYTHONPATH = (Get-Location).Path
python "$diag/line_score_profile.py" $scratch "$pinned/collections"
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe "$scratch/initial_filter.exe"
$driver = [IO.File]::ReadAllText((Resolve-Path benchmarks/diagnostics/php-latency-20261201/compare.py))
$driver = $driver.Replace('mask_candidate','initial_filter').Replace('mask_comparison.json','initial_filter_comparison.json')
[IO.File]::WriteAllText("$scratch/compare.py",$driver)
python "$scratch/compare.py" $scratch $pinned
```
