# Multi-region retrieval confirmation results

Decision: keep multi-region retrieval opt-in in the lab. The candidate
missed complete-task recall, span recall and the repeatable latency gate
on a fresh set of authored synthetic sources. This is retrieval evidence
only.

The Rust candidate was frozen at
`44037156dd1ae20803e6627a01c5decf83f217c7`. The
[fixtures and measurement protocol](2026-11-28-multi-region-confirmation-protocol.md)
were committed at `9aee974b079c802624f588bbe8101db4fac0f73d` before execution.
The three sweeps used the same release binary and 24 prompts across six
lineages on Windows 11 x64, build 26300, with an Intel i7-12700H and
Python 3.12.14. Binary SHA-256:
`26d2c3f71cc1b40642d5328649b346fc9c2cfdb3b814274f694f3fe69a0add97`.

## Evidence delivery

All three sweeps delivered identical task-level evidence.

| Arm | Complete tasks | Required spans | Documentation | Distant tasks | Repeated identifier | Context bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original normalized | 11/24 | 25/45 | 11/12 | 0/12 | 0/6 | 257,886 |
| Identifier-aligned | 11/24 | 26/45 | 12/12 | 0/12 | 0/6 | 258,021 |
| Multi-region | 16/24 | 37/45 | 12/12 | 5/12 | 0/6 | 194,478 |

The candidate completed five of six distant prompts that described distinct
requirements. It missed one of the two definitions in every repeated-name
prompt, consistent with the selector crediting distinct query terms only
once. It missed the settlement rounding span on the invoice distinct prompt.
The Tide short-file setting was missed by every arm, indicating a shared
file-retrieval miss. There were no paired documentation or control losses.
All exact-byte, coordinate, budget, returned-path and source-integrity checks
passed. These checks cover the materialized inventories and emitted evidence.

## Latency

| Sweep | Original median / p95 | Aligned median / p95 | Candidate median / p95 | Median overhead vs original | Median overhead vs aligned |
| --- | ---: | ---: | ---: | ---: | ---: |
| [1](../../benchmarks/results/2026-11-28-multi-region-confirmation-1.json) | 2.77 / 3.33 ms | 3.16 / 3.56 ms | 3.64 / 4.21 ms | 31.7% | 15.4% |
| [2](../../benchmarks/results/2026-11-28-multi-region-confirmation-2.json) | 2.69 / 3.45 ms | 3.05 / 3.45 ms | 3.58 / 4.17 ms | 33.2% | 17.3% |
| [3](../../benchmarks/results/2026-11-28-multi-region-confirmation-3.json) | 2.67 / 3.28 ms | 2.98 / 3.39 ms | 3.48 / 4.01 ms | 30.2% | 16.9% |

Each sweep took nine timed calls per task and arm across three process
starts. The candidate's maximum observed working set across sweeps was
about 6.74 MiB. The 20% gate uses original normalized as its denominator.
The favorable comparison against identifier alignment does not change the
gate. The sources are compact synthetic repositories and timing covers one
development host. No models or fixture code ran.

A future development experiment can isolate the cost of the extra source
read and test whether bounded repeated-occurrence selection improves
coverage without flooding context. Use new development fixtures for that
work and reserve a separate confirmation set. The current evidence is
insufficient to justify live inference with this candidate.

## Reproduce in PowerShell

Use an output location containing no existing reports. The scorer preserves
previous evidence by refusing to overwrite an output.

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
$lab = Resolve-Path rust/target/release/examples/retrieval_lab.exe
foreach ($offset in 0..2) {
    python -m benchmarks.multi_region_measure --confirmation --order-offset $offset --lab $lab.Path --output "confirmation-$offset.json"
}
```
