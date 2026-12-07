# Guarded PHP scanner confirmation protocol

Freeze the five lab arms, evaluator, package commits and tasks before
measuring fresh sources. The Windows release example SHA-256 is
`b893b396b9fcd931f9afb62c9061551ef97c959ff6535280d1eeffd9d74d92e8`.
Use the frozen November 30 normalized and byte-budget behaviors as
reference arms. Measure guarded scanning, byte-budget owner ranking
and the two together. The combined candidate is fixed before the
fresh sweeps. Ranking and scanning decisions reuse existing checked
source and the four-file context cap.

| Package | Release | Commit |
| --- | --- | --- |
| [Ramsey UUID](https://github.com/ramsey/uuid/tree/fdf4dd4e2ff1813111bd0ad58d7a1ddbb5b56c28) | 4.8.1 | `fdf4dd4e2ff1813111bd0ad58d7a1ddbb5b56c28` |
| [Brick Math](https://github.com/brick/math/tree/fc7ed316430118cc7836bf45faff18d5dfc8de04) | 0.13.1 | `fc7ed316430118cc7836bf45faff18d5dfc8de04` |
| [PHPStan PHPDoc Parser](https://github.com/phpstan/phpdoc-parser/tree/9b30d6fd026b2c132b3985ce6b23bec09ab3aa68) | 2.1.0 | `9b30d6fd026b2c132b3985ce6b23bec09ab3aa68` |
| [PHPMailer](https://github.com/PHPMailer/PHPMailer/tree/bf74d75a1fde6beaa34a0ddae2ec5fce0f72a144) | v6.10.0 | `bf74d75a1fde6beaa34a0ddae2ec5fce0f72a144` |

The first three manifests specify MIT. PHPMailer's specifies
LGPL-2.1-only. Trees are external inert snapshots. Only pins,
metadata and scores are recorded in the repository.

Each package contributes three directly declared methods in separate
classes and two ordinary tasks. Required method ranges run from the
declaration through its closing brace and fit within 12 KiB including
the range label. Each package provides a 4–16, a 17–48 and a 49+
line method, a manifest lookup and a documentation lookup. Gold
cases remain in the scorer. The corpus includes a multiline
signature as selected from source. Unsupported forms and misses
remain in the denominator.

As in the [first fresh confirmation](2026-12-01-php-fresh-confirmation-protocol.md),
require 90% full evidence and 90% spans, which are each 18/20 for
this corpus. Require zero wrong owners and reported budget, evidence
scope or stability violations. Preserve ordinary payloads from
the byte-budget comparator, all originally covered ordinary spans
and every byte-budget reference span. Keep the 20% aggregate and
per-project latency caps against original normalized retrieval.
Run three rotated sweeps with three launches of three samples
per task per arm. Reports distinguish fallback source coverage
from exact qualified completion. Record any negative result.

The previously exposed 24 tasks form a separate recovery replay and
are excluded from these denominators. The parser's continued
conservative treatment of heredoc, advanced interpolation, attributes,
and real PHP mode exits is part of the deterministic test boundary.
PHP line comments permit close tags to switch out of PHP mode.
[PHP comment syntax](https://www.php.net/manual/en/language.basic-syntax.comments.php)
· [PHP string syntax](https://www.php.net/manual/en/language.types.string.php)

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
python -m benchmarks.php_upstream_measure --lexer-confirmation --source-root E:/php-lexer-trees --prepare-only
foreach ($offset in 0..2) {
    python -m benchmarks.php_upstream_measure --lexer-confirmation --byte-methods --source-root E:/php-lexer-trees --lab rust/target/release/examples/retrieval_lab.exe --order-offset $offset --output "lexer-fresh-$offset.json"
}
```
