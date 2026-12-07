# Fresh upstream PHP confirmation results

**Hold integration.** The existing byte-budget retriever completed
14/24 tasks under the frozen evidence rule and delivered 20/24 annotated
source spans. The gates required 22/24 for each measure. Results were
identical across all three sweeps for every task and arm. The new
repositories were outside the earlier development corpus.
[Frozen protocol](2026-12-01-php-fresh-confirmation-protocol.md)

The corpus, scorer and gate were frozen at
`6ea806e0ee224f30ccfcc494dd51f18fa53b3b16` before retrieval. The
unmodified Windows release example matched the preregistered SHA-256
`061b6c9264b5167fa10a95446c5e254485b7da45c44a44a4fcdea61366467d1d`.
Pinned archives contained 35 Guzzle PSR-7 files, 125 Monolog files,
269 PHP-Parser files and 227 Twig files. Inventories did not change.

| Arm | Raw source spans | Exact qualified tasks | Ordinary tasks | Documentation |
| --- | ---: | ---: | ---: | ---: |
| Original normalized | 19/24 | — | 7/8 | 3/4 |
| Line-limited namespace | 15/24 | 1/16 | 8/8 | 4/4 |
| Exact-owner rank with line limit | 16/24 | 2/16 | 8/8 | 4/4 |
| Namespace with method byte budget | 20/24 | 6/16 | 8/8 | 4/4 |

The original arm does not produce owner metadata. For the candidate,
six unresolved qualified requests still returned the required span
through their fallback excerpt. These earned span credit. The
candidate restored five complete methods withheld by the 16-line
cutoff. Ordinary outputs matched the namespace comparator, and all
ordinary spans from the original comparator were retained. The
scorer flagged zero wrong owners, evidence-scope, budget or stability
violations.

## Windows timing

| Sweep | Candidate median | Candidate p95 | Median overhead | Highest project overhead |
| --- | ---: | ---: | ---: | ---: |
| 1 | 12.694 ms | 21.608 ms | +1.37% | +16.88% (Guzzle PSR-7) |
| 2 | 13.013 ms | 22.302 ms | −2.97% | +15.69% (Guzzle PSR-7) |
| 3 | 12.939 ms | 22.334 ms | +1.81% | +19.33% (Guzzle PSR-7) |

All project medians stayed within 20% of the original arm in these
sweeps. Context totaled 443,567 bytes per sweep versus 600,875 for
original normalized retrieval. Highest sampled candidate working set
was 10,366,976 bytes (9.89 MiB).
[Sweep 1](../../benchmarks/results/2026-12-01-php-fresh-confirmation-1.json)
· [Sweep 2](../../benchmarks/results/2026-12-01-php-fresh-confirmation-2.json)
· [Sweep 3](../../benchmarks/results/2026-12-01-php-fresh-confirmation-3.json)

## Ten unresolved qualified requests

- The unboosted arm did not select the Guzzle `Stream::getContents`
  file. The separate rank arm selected its exact method.
- All four Monolog and all four PHP-Parser targets were selected.
  Their files begin with `<?php declare(strict_types=1);`. The scanner
  accepts an opening line containing only `<?php`. The printer file
  also contains a PHP close-tag sequence inside a regex string, which
  triggers the scanner's conservative whole-source guard.
- Twig's `Environment::createTemplate` target was selected. A PHP
  close-tag sequence inside a string elsewhere in the class triggers
  the same guard.

The original result remains the independent confirmation for the
frozen binary. Any fix guided by these cases must be recorded as a
development experiment.

## Development-only header diagnostic

After all three frozen sweeps, the disposable Rust experiment added
`<?php declare(strict_types=1);` to the accepted first-line literals in
`php_source` in `rust/src/context/multi_region/structural.rs`. It kept
the close-tag and heredoc guards. The release example SHA-256 was
`8c39e61ef5750c5dd03bac9ad70eec45f98bda6de11fc18d6d2cc06988193263`.
One source-only replay recovered all four Monolog cases and three
PHP-Parser cases. The byte-budget arm reached 13/16 exact qualified
tasks, 8/8 ordinary tasks and 21/24 spans. Ordinary byte-budget
payloads and all original normalized payloads matched the frozen run.
No wrong owners or budget violations were observed. The three
remaining misses were Guzzle's unselected stream target, PHP-Parser's
printer close-tag literal and Twig's environment close-tag literal.
The line-limited comparator omitted five additional verified bodies
after the header change and returned 11/24 spans. This demonstrates
that recognizing the owner can displace usable fallback excerpts
when the method exceeds the line limit.
[Diagnostic replay](../../benchmarks/results/2026-12-01-php-strict-header-diagnostic.json)

This replay used the corpus that exposed the blocker. It confirms
the header effect and remains below the original 22/24 gate.
The Rust change remains in the disposable experiment. Future work
must distinguish close-tag-like text in strings and comments from
actual lexical transitions and preserve conservative rejection of
unsupported syntax before another independent confirmation.

## Reproduce

Use the commands and pinned executable identity from the
[frozen protocol](2026-12-01-php-fresh-confirmation-protocol.md).
The scorer accepts `--fresh-confirmation --byte-methods` without
changing the default historical corpus.
