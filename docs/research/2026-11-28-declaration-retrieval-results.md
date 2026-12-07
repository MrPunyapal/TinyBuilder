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

## Matched source-reuse ablation

The matched [protocol](2026-11-28-declaration-retrieval-protocol.md) was
frozen at `8682e9b`. The separate `--reuse-source` switch passes the
same checked snapshot to the region selector during aligned excerpt
collection. It removes a second path resolution, open, bounded read and
decode. The file ranker still performs its existing scan. A source
scan stopped at the existing cap is ineligible for split evidence. The
native CLI and the frozen comparator continue using their existing
retrieval choices.

The reused variant matched declaration-arm path order, evidence bytes,
coordinates, labels and completeness on all 12 cases in all three
sweeps. It retained all 3/3 declaration pairs and all nine controls.
No labeled distractor appeared. The reused variant's peak observed
working set across the sweeps was 6.64 MiB.

| Sweep | Original median | Declaration median | Reused median / p95 | Median savings vs declaration | Reused overhead vs original |
| --- | ---: | ---: | ---: | ---: | ---: |
| [1](../../benchmarks/results/2026-11-28-declaration-retrieval-reuse-1.json) | 3.31 ms | 4.44 ms | 4.27 / 6.14 ms | 3.6% | 29.0% |
| [2](../../benchmarks/results/2026-11-28-declaration-retrieval-reuse-2.json) | 2.97 ms | 3.89 ms | 3.55 / 4.27 ms | 8.7% | 19.6% |
| [3](../../benchmarks/results/2026-11-28-declaration-retrieval-reuse-3.json) | 2.64 ms | 3.79 ms | 3.57 / 4.13 ms | 5.8% | 35.4% |

Two sweeps still exceeded the 20% target. The p95 increased on the
first sweep compared to the declaration comparator. Keep both flags
opt-in. The next performance experiment can reuse per-line term masks
across aligned excerpt selection and multi-region scoring, then measure
it on fresh development fixtures. A broader PHP corpus with multiline
signatures and class-scoped requests is needed before qualification.

The historical arms matched the archived evidence on all 24 confirmation
cases after this refactor. Local tests also exercise the capped-read
fallback and preservation of a complete short file in the same run.
No model or PHP fixture code ran.

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
foreach ($offset in 0..2) {
    python -m benchmarks.multi_region_measure --declarations --reuse-source --order-offset $offset --lab rust/target/release/examples/retrieval_lab.exe --output "new-reuse-report-$offset.json"
}
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```
