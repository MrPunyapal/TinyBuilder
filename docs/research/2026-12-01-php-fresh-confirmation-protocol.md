# Frozen protocol for fresh upstream PHP confirmation

Freeze the four public release commits, source inventory hashes, prompts,
gold spans, scorer and configuration before any retrieval run. The
frozen release-example executable from the November 30 replay is
`061b6c9264b5167fa10a95446c5e254485b7da45c44a44a4fcdea61366467d1d`.
Evaluate the existing byte-budget arm and the original normalized,
line-limited namespace and owner-rank arms. The diagnostic line-mask
and initial-character prototypes are outside this experiment.

## Source and selection

| Package | Release | Commit | License |
| --- | --- | --- | --- |
| [Guzzle PSR-7](https://github.com/guzzle/psr7/tree/21dc724a0583619cd1652f673303492272778051) | 2.8.0 | `21dc724a0583619cd1652f673303492272778051` | MIT |
| [Monolog](https://github.com/Seldaek/monolog/tree/10d85740180ecba7896c87e06a166e0c95a0e3b6) | 3.9.0 | `10d85740180ecba7896c87e06a166e0c95a0e3b6` | MIT |
| [PHP-Parser](https://github.com/nikic/PHP-Parser/tree/447a020a1f875a434d62f2a401f53b82a396e494) | v5.4.0 | `447a020a1f875a434d62f2a401f53b82a396e494` | BSD-3-Clause |
| [Twig](https://github.com/twigphp/Twig/tree/3468920399451a384bef53cf7996965f7cd40183) | v3.20.0 | `3468920399451a384bef53cf7996965f7cd40183` | BSD-3-Clause |

These repository lineages were absent from the earlier six pinned
upstream trees. They cover HTTP messages, logging, parsing and
templates. Use the official immutable release-commit source archives
with their export exclusions. Store each tree outside the TinyBuilder
checkout. Read and validate the source as inert text. The evaluator
manifest stays outside the source roots.

Select four directly declared methods across four classes per package
from their source before retrieval. Use one 4–16 line method, two
17–48 line methods, and one method at least 49 lines long. Each method
and range label must fit the existing 12 KiB budget. A complete owner
answer requires the exact namespace, class and method and all lines
from declaration through closing brace. The two ordinary tasks per
project cover its Composer manifest and a README passage. Gold is the
source span, with no package name or expected content in the prompt.
The denominator is 24 tasks and 24 required spans, including 16
qualified and eight ordinary tasks.

## Gates and measurement

Run three sweeps with rotated launch order. Per sweep, take nine
samples per task and arm across three launches. Require at least
22/24 complete tasks and 22/24 complete spans, zero wrong owners, no
loss of original ordinary spans or line-limited reference spans, and
exact ordinary payload parity with the line-limited namespace arm.
Require the existing budgets, coordinates and complete/partial flags
to pass the scorer, stable payloads and unchanged pinned source
trees. Returned evidence is checked against approved source paths.
This check does not observe every internal read.

Apply the existing 20% bound against original normalized retrieval
to the aggregate median and every project's median in each sweep.
Record misses even when the aggregate passes and preserve raw timing
samples. Separate wrong owners, unresolved owners and omitted method
evidence. A successful result would establish fresh-source evidence
for these selected cases. The experiment does not revisit failures
from the earlier development corpus or qualify release behavior.

```powershell
python -m benchmarks.php_upstream_measure --fresh-confirmation --source-root E:/php-independent-trees --prepare-only
foreach ($offset in 0..2) {
    python -m benchmarks.php_upstream_measure --fresh-confirmation --byte-methods --source-root E:/php-independent-trees --lab rust/target/release/examples/retrieval_lab.exe --order-offset $offset --output "fresh-$offset.json"
}
```
