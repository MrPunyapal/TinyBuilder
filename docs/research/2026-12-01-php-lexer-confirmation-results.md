# Guarded PHP scanner results

Hold integration. The combined experimental scanner and ranker reached
22/24 exact-evidence tasks on the development replay and fell to
10/20 on four fresh packages. It lost one previously covered source
span and exceeded the project latency cap on Brick Math in two sweeps.
The implementation is exposed in the retrieval lab only.
[Frozen confirmation protocol](2026-12-01-php-lexer-confirmation-protocol.md)

The experiment was frozen at
`ce837af56722e4027f50549cbe76400f675fe1a2` before the fresh runs. The
Windows release example SHA-256 was
`b893b396b9fcd931f9afb62c9061551ef97c959ff6535280d1eeffd9d74d92e8`.
`--lex-php` uses guarded mode scanning with the existing byte budget.
`--rank-byte-php-owner` applies the existing verified-owner ranking
bonus with that budget. Each flag can run independently.

## Known-corpus recovery

The guarded scanner accepts the plain opening tag and the observed
inline `declare(strict_types=1);` form. It recognizes close-tag text in
regular quoted strings and block comments. It rejects real close tags
in code or after line comments. It falls back on attributes, heredoc,
advanced interpolation, and halt-compiler syntax.

| Arm | Exact owner tasks | Ordinary tasks | Full source spans |
| --- | ---: | ---: | ---: |
| Frozen byte budget | 6/16 | 8/8 | 20/24 |
| Guarded lexer only | 13/16 | 8/8 | 23/24 |
| Byte-budget owner ranking only | 7/16 | 8/8 | 21/24 |
| Guarded lexer and ranking | 14/16 | 8/8 | 24/24 |

The lexer recovered the PHP-Parser printer and Twig environment close-tag
string cases. It left advanced interpolated strings in the Monolog
formatter and PHP-Parser traverser unresolved. The ranking-only arm
recovered the Guzzle stream method. It was the only task whose payload
changed when ranking was enabled alongside the guarded scanner. All
48 original and byte-budget payloads matched the earlier archive.
[Recovery replay](../../benchmarks/results/2026-12-01-php-lexer-known-recovery.json)

## Fresh confirmation

All three fresh sweeps agreed on the 100 task-arm payloads. The original
source trees matched their frozen digests and stayed unchanged. The
tests covered 116 Ramsey UUID files, 19 Brick Math files, 93 PHPStan
PHPDoc Parser files and 72 PHPMailer files.

| Arm | Exact owner tasks | Ordinary tasks | Full source spans |
| --- | ---: | ---: | ---: |
| Original normalized | — | 7/8 | 16/20 |
| Frozen byte budget | 7/12 | 7/8 | 18/20 |
| Guarded lexer only | 3/12 | 7/8 | 17/20 |
| Byte-budget owner ranking only | 7/12 | 7/8 | 18/20 |
| Guarded lexer and ranking | 3/12 | 7/8 | 17/20 |

The combined candidate preserved ordinary outputs and had zero wrong
owners, reported evidence-scope, budget or stability violations. It
missed both 18/20 gates and the reference-span preservation gate.
Ranking changed none of the fresh payloads for either scanner.

Three Brick Math declarations lost exact ownership because their files
contain PHP attributes. Their fallback excerpts covered the required
ranges. PHPMailer's SMTP file has advanced interpolation outside
`startTLS`, and the fallback excerpt missed its method span. PHPStan
uses the spaced header `<?php declare(strict_types = 1);`, outside the
candidate's accepted literal. Ramsey's long method has a multiline
signature. These misses stayed in the denominators.

| Sweep | Combined median | Combined p95 | Overall overhead vs. original | Brick Math overhead |
| --- | ---: | ---: | ---: | ---: |
| 1 | 8.828 ms | 11.036 ms | 9.35% | 22.89% |
| 2 | 8.746 ms | 10.562 ms | 5.72% | 22.97% |
| 3 | 8.624 ms | 11.045 ms | 6.12% | 19.90% |

All other projects stayed within the latency limit. The combined
candidate returned 507,095 bytes per sweep, versus 327,069 for the
frozen byte arm. Its maximum sampled working set was 8,368,128 bytes
(7.98 MiB). The existing qualification oracles stay frozen.
[Sweep 1](../../benchmarks/results/2026-12-01-php-lexer-confirmation-1.json)
· [Sweep 2](../../benchmarks/results/2026-12-01-php-lexer-confirmation-2.json)
· [Sweep 3](../../benchmarks/results/2026-12-01-php-lexer-confirmation-3.json)

## Reproduce

Use the fresh commands in the [protocol](2026-12-01-php-lexer-confirmation-protocol.md).
For the development replay, supply the four pinned trees from the
earlier 24-task corpus.

```powershell
python -m benchmarks.php_upstream_measure --fresh-confirmation --lexer-candidate --byte-methods --source-root E:/php-independent-trees --lab rust/target/release/examples/retrieval_lab.exe --output lexer-known.json
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```

Any follow-up should address benign header whitespace, attribute
prefixes and interpolation separately. Include unsupported syntax
elsewhere in the same file so recovered methods can be assessed
alongside fallbacks and lost source evidence.
