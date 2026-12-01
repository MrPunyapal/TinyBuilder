# PHP scanner syntax ablations

Hold integration. The combined prototype recovered seven exact tasks
and restored the SMTP evidence span. It reached 17/20 complete tasks
and 18/20 spans on the newer known corpus. The 18/20 complete-task
threshold and 20% project latency threshold still failed.

Four scratch binaries were built at
`902f35701eeaf52d584a375912f9bb1b7b372e8b`. The three independent
changes retain existing modes and limits:

- Accept horizontal whitespace between the tokens of the inline
  strict-types header. Three PHPStan methods gained exact ownership.
- Skip standalone no-argument attributes with a valid qualified name
  in code mode. Three Brick Math methods regained exact ownership.
- Accept simple curly interpolation of a single variable inside a
  quoted string. PHPMailer's SMTP method regained exact ownership and
  its complete required span.

| Arm | Known 24 exact tasks | Known 20 exact tasks | Known 20 spans |
| --- | ---: | ---: | ---: |
| Guarded scanner and ranking | 22/24 | 10/20 | 17/20 |
| Header whitespace only | 22/24 | 13/20 | 17/20 |
| Standalone attributes only | 22/24 | 13/20 | 17/20 |
| Simple interpolation only | 22/24 | 11/20 | 18/20 |
| All three | 22/24 | 17/20 | 18/20 |

All 11 disposable controls passed, including actual PHP exits, both
line-comment forms, malformed headers, attribute arguments and nested
interpolation. In one rotated sweep of both cohorts, each arm returned
stable payloads over nine samples per task. The combined prototype
preserved ordinary payloads and every guarded-scanner reference span.
The pinned source trees remained unchanged and the scorer found zero
wrong owners or returned evidence violations.

For the combined arm, aggregate median overhead on the 20-task replay
was 8.06%, and Brick Math reached 21.21%. Across the earlier 24 tasks,
the highest project overhead was 11.76% on Guzzle. These timings are
development observations on one replay. The 20-task misses were a
multiline Ramsey UUID signature, the Ramsey README lookup, and
PHPMailer's address parser. Two earlier tasks still fell back on
advanced interpolation. The first release qualification stays unchanged.
[Raw timings, payload hashes and binary SHA-256](../../benchmarks/results/2026-12-01-php-syntax-ablation.json)

## Reproduce

Run in a disposable checkout at the measured head. Use the same Rust
toolchain and the two existing pinned source folders under separate
paths. Use this report commit's diagnostics directory for the scripts.

```powershell
$diag = 'E:/path/to/PR-26/benchmarks/diagnostics/php-syntax-20261201'
$scratch = (Get-Location).Path
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe baseline.exe
foreach ($variant in 'header','attribute','interpolation','header-attribute-interpolation') {
    python "$diag/variant.py" $variant
    cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
    Copy-Item rust/target/release/examples/retrieval_lab.exe "$variant.exe"
}
$env:PYTHONPATH = $scratch
python "$diag/controls.py" $scratch
python "$diag/compare.py" $scratch E:/php-independent-trees E:/php-lexer-trees
```

The existing benchmark skill already covers this comparison method.
Keep the tested syntax changes isolated. A multiline signature
experiment needs a bounded header reader and controls that reject
ambiguous or unfinished signatures before fresh confirmation.
