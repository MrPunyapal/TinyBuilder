# PHP retrieval v2 lab integration verification

The opt-in `--php-retrieval-v2` arm is available in the Rust
`retrieval_lab` example with the byte-budget prerequisites.
It combines the measured extended grammar, first-character
scoring filter and shared line masks. The owner ranking bonus
is off in this arm. The release CLI remains outside this work.

Windows release build source
`d63182f5c3ce4c2de242babbe9a96a77b0ef82ad` produced SHA-256
`caece4737167bba601d2bc236eb1873bae5358f5a612037d1462de42872ab26e`.
All 20 boundary controls passed on that binary, along with both
CLI flag checks. The Rust suite passed 70 tests. A replay of the
five prior arms matched 120/120 archived task-arm payloads.

## Frozen four-repository replay

This replays the [previously frozen confirmation](2026-12-01-php-mask-confirmation-results.md)
against the integrated binary. All 60 integrated task-sweep
payloads matched both the archived disposable candidate and the
paired filter-only binary. Each sweep returned 18/20 exact-evidence
tasks and 18/20 spans. All ordinary evidence remained present.
There were zero scorer-reported ownership, budget, scope or
stability violations. The two known unsupported signatures in
php-amqplib and Nette remained unresolved.

| Sweep | Original median | Integrated median | Aggregate overhead | Highest project overhead |
| --- | ---: | ---: | ---: | ---: |
| 1 | 5.844 ms | 5.704 ms | −2.39% | +5.74% (php-amqplib) |
| 2 | 5.724 ms | 5.662 ms | −1.07% | +10.69% (php-amqplib) |
| 3 | 5.417 ms | 5.947 ms | +9.77% | +9.13% (php-amqplib) |

## Brick Math development replay

The integrated binary took 19.77%, 22.31% and 31.62% more time
than original normalized retrieval in the first three sweeps.
To compare the port directly, the disposable and integrated
binaries then ran in the same rotated sweeps. They produced
identical evidence. The third integrated sweep still exceeded
the development latency limit.

| Paired sweep | Original median | Disposable median | Integrated median | Integrated overhead |
| --- | ---: | ---: | ---: | ---: |
| 1 | 3.484 ms | 3.942 ms | 3.987 ms | 14.44% |
| 2 | 3.606 ms | 4.058 ms | 4.111 ms | 14.00% |
| 3 | 3.437 ms | 4.001 ms | 4.183 ms | 21.70% |

The four-repository gate passed on the integrated build. Repeated
Brick Math latency remains an open performance issue. Leave the
PR in draft for laboratory integration review.
[All task-level observations](../../benchmarks/results/2026-12-01-php-v2-integration.json)

## Reproduce

Build from the exact code commit above. Store the resulting example
as `integrated.exe` alongside the `baseline.exe`, `brick-filter.exe`
and `brick-masks.exe` artifacts from the
[preceding protocol](2026-12-01-php-mask-confirmation-protocol.md).
Run from the repository with the diagnostic scripts on this PR and
the pinned source trees outside the repository.

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
$env:PYTHONPATH = (Get-Location).Path
$diag = 'benchmarks/diagnostics/php-syntax-20261201'
python "$diag/controls.py" E:/scratch-binaries --integrated
python "$diag/multiline_controls.py" E:/scratch-binaries --integrated
python "$diag/brick_filter.py" E:/scratch-binaries E:/php-mask-trees --fresh-mask --integrated
python "$diag/brick_filter.py" E:/scratch-binaries E:/php-lexer-trees --compare-masks --integrated
python "$diag/brick_paired.py" E:/scratch-binaries E:/php-lexer-trees
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```

The benchmark guidance already covers exact build and payload
comparisons. No new method was required.
