# PHP v2 full score on the pinned four-repository benchmark

Build `5ebb8ae8bf308634f429ea7e133932a9ccd6e661` finished
20/20 exact-evidence tasks and 20/20 required spans in all three
sweeps. It recovered exact owners and complete method regions for
`AMQPChannel::queue_bind` and `Image::calculateCutout`. These were the
only changed payloads against the previous opt-in build. Windows
optimized example SHA-256 was
`9bffc65d9b07823948d871b2f92149f086f9ab2c2879b771c41b2cc15a48833a`.

The bounded signature reader accepts untyped parameters, simple
union types, an allowlist of literal defaults, an omitted final
comma, and a standalone opening brace. It rejects duplicate names,
missing separators, evaluated defaults, malformed union forms and
PHP mode exits. The signature length caps still apply. All 71 Rust
tests and 20 CLI boundary controls passed. The scorer reported zero
wrong owners, evidence-scope violations or budget violations.
The source inventories stayed unchanged.

| Sweep | Complete tasks | Required spans | Aggregate overhead | Highest project overhead |
| --- | ---: | ---: | ---: | ---: |
| 1 | 20/20 | 20/20 | +3.18% | +5.47% (Nette Utils) |
| 2 | 20/20 | 20/20 | +4.97% | +9.69% (php-amqplib) |
| 3 | 20/20 | 20/20 | +4.55% | +7.34% (Nette Utils) |

The earlier 20-task cohort remained at 18/20 on tasks and spans.
Every payload in that cohort matched the previous opt-in build.
Brick Math overhead was 15.46%, 6.95% and 10.46% across the
three development sweeps. The 20/20 result verifies fixes for
known cases. Independent retrieval and the native release gate
require their own evidence. [Raw observations](../../benchmarks/results/2026-12-01-php-v2-full-score.json)

## Reproduce

Build the exact commit above as `specialized.exe` in the benchmark
scratch directory. Use the original normalized `baseline.exe` and
the previous opt-in binary from code commit `1529618` as
`integrated.exe`. Follow the executable staging and scorer commands
in the [previous report](2026-12-01-php-v2-specialization.md). Run both
pinned cohorts. The `--fresh-mask` flag retains its established name
and selects the four-repository manifest, now used for regression.

The existing benchmark guidance covers paired measurements and
keeping development replay separate from independent confirmation.
