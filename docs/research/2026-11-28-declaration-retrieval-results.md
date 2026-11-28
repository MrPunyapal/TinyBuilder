# PHP declaration-pair development results

The opt-in PHP variant recovered 3/3 explicit pairs. The frozen three-region
selector recovered 0/3. All nine controls preserved the exact previous
evidence, and none of the labeled comments, strings, callers or similar names
overlapped a candidate region. This supports a narrow development result.
The variant still missed the 20% latency gate versus original normalized.

The [protocol and fixtures](2026-11-28-declaration-retrieval-protocol.md) were
frozen at `6307b018daf51af4fee35b6d9dd76bf428874620`. Controls score preservation
of the original evidence, including three queries whose requested pair the
experimental grammar cannot establish. The 12/12 aggregate therefore includes
nine preservation controls. Only three cases measure pair retrieval.

| Arm | Pairs | Complete tasks and controls | Required spans | Median / p95 | Context bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original normalized | 0/3 | 9/12 | 12/15 | 2.12 / 2.76 ms | 147,108 |
| Identifier-aligned | 0/3 | 9/12 | 12/15 | 2.34 / 2.70 ms | 147,108 |
| Frozen multi-region | 0/3 | 9/12 | 12/15 | 2.79 / 2.95 ms | 147,108 |
| PHP declaration pairs | 3/3 | 12/12 | 15/15 | 2.94 / 3.40 ms | 111,876 |

The declaration variant added 5.1% median latency over the frozen split
selector and 38.4% over original normalized on this Windows sweep. Peak
observed working set for the declaration arm was about 6.67 MiB. Scope,
exact bytes, budgets and source-integrity checks passed. A separate run
matched all 24 historical confirmation cases across the three original
arms, excluding timing and memory. No PHP or models ran.
[Task-level data](../../benchmarks/results/2026-11-28-declaration-retrieval-development.json)

## Scope

The variant is confined to the retrieval lab and activates on a direct
request for two definitions or declarations of one unqualified ASCII
symbol. It looks for two exact one-line signatures in one already-ranked
long PHP file, allowing the body brace on the signature line or the next
line. An additional matching header or unsupported recognized signature
falls back. Block comments, strings and ordinary calls cannot create a
candidate header in the tested forms. The rule does not resolve PHP
class scope, count syntactically unconventional declarations exhaustively
or determine where a whole function body ends. It preserves the existing
term evidence, byte limits, file ranking and partial-source metadata.

The TinyBuilder design chat suggested class qualification, multiline
strings and multiline signatures as negative controls. The parser tests
cover those boundaries. Casing aliases, attributes sharing a signature line
and multi-file declaration pairs remain outside this experiment.

## Reproduce

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
python -m benchmarks.multi_region_measure --declarations --lab rust/target/release/examples/retrieval_lab.exe --output new-declaration-report.json
```
