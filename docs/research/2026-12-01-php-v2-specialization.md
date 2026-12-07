# PHP v2 scanner specialization and literal prefilter

The final opt-in build met the 20% Brick Math limit in all three
paired sweeps and preserved the four-repository result. The
previous build also cleared the limit in those same sweeps.
Timing variation still limits conclusions about speedup.

Code commit `29020b82cfb74d1a5a04d95d2101704d7a4afd56` specializes
the scoring and lexical scan routines by retrieval mode.
The exact-identifier prefilter at
`152961800966a18fb3d80e3cf4c7ea9072222c60` skips extended
owner verification when a required literal identifier is absent
from the already checked snapshot. It keeps the lexical fallback.
The Windows final executable SHA-256 is
`eca705c02add13df0f1ee23d68be6123c24aa0edb463a6de06eafc1a6132105e`
The baseline is the integrated executable from
the [previous verification](2026-12-01-php-v2-integration.md) for
payload parity, and the original normalized arm for the 20% cap.

| Build | Brick Math overhead across three sweeps | Sweeps within 20% |
| --- | --- | ---: |
| Scratch specialization | 16.18%, 17.22%, 12.66% | 3/3 |
| Committed specialization | 12.56%, 23.45%, 21.28% | 1/3 |
| Specialization and literal prefilter | 13.02%, 17.48%, 12.24% | 3/3 |

The comparisons used the existing 20 development tasks followed
by two Brick Math repeats, with nine samples per task and arm per
sweep. Each build also replayed 20 frozen four-repository tasks
in three sweeps. Across all three builds, all 270 task-sweep
payloads matched the previous integrated arm. Every complete
20-task repeat returned 18/20 exact-evidence tasks and spans.
There were zero scorer-reported wrong owners or evidence violations.
Source hashes stayed stable.

For the final build the highest project overhead on the
four-repository replay was 8.01%, and aggregate overhead was
7.21%, 3.85% and 0.20%. The replay reused the previously frozen
manifest, so it measures port parity and performance stability.
The previous integrated Brick medians in the final paired series
were 4.094 ms, 4.171 ms and 4.143 ms. The new medians were
4.131 ms, 4.342 ms and 4.116 ms. This evidence establishes that
the final binary passed the limit in this run. It does not
establish that specialization or the prefilter reduced wall
time consistently. The feature remains opt-in.
[Raw comparisons](../../benchmarks/results/2026-12-01-php-v2-specialization.json)

## Reproduce

Store the existing original normalized comparator as
`baseline.exe` and the previous PR example as `integrated.exe`.
Build the current code commit and copy its example as
`specialized.exe`. Both PHP v2 binaries run with the same flags.
The source folders are the existing pinned inert trees.

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
$env:PYTHONPATH = (Get-Location).Path
$diag = 'benchmarks/diagnostics/php-syntax-20261201'
python "$diag/compare_specialization.py" E:/scratch-binaries E:/php-lexer-trees
python "$diag/compare_specialization.py" E:/scratch-binaries E:/php-mask-trees --fresh-mask
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```

The existing benchmark guidance already covers the controlled
comparisons and preservation of negative timing results.
