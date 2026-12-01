# Scoring filter and mask reuse confirmation results

The combined prototype passed the frozen 20-task PHP confirmation.
All three sweeps delivered 18/20 complete tasks and 18/20 required
spans, with no reported evidence or ownership violations. This is
qualification of the measured retrieval experiment.
[Frozen protocol](2026-12-01-php-mask-confirmation-protocol.md)

The Windows candidate and scorer were frozen at
`3a07a0cfa1e6360ec0fa30e50ca176dbbf7ebe7c` before fresh retrieval.
Candidate SHA-256 was
`b44095d9ccfc52c5d63cf615179e3a01bf5714da27b6e42e354125c3c1bac342`.
The only change from the preceding binary was enabling reuse of the
existing aligned line masks for the PHP window fallback.

| Development sweep | Brick original | Filter alone | Filter and masks | Combined overhead |
| --- | ---: | ---: | ---: | ---: |
| 1 | 3.520 ms | 4.373 ms | 3.947 ms | 12.13% |
| 2 | 3.366 ms | 4.078 ms | 3.905 ms | 16.01% |
| 3 | 3.739 ms | 4.333 ms | 4.154 ms | 11.10% |

All 30 development payloads matched the filter. Fresh work used four
separate pinned repositories with 26 Doctrine Collections, 298 League
CommonMark, 75 php-amqplib and 37 Nette Utils files. Both candidates
agreed on all 60 payload comparisons across the three sweeps. Ordinary
source coverage was 8/8 and preserved every ordinary span returned by
the original. Owners were exact on 10/12 qualified requests. All
20 disposable scanner boundary controls passed on the exact binary.

| Fresh sweep | Original median | Filter and masks | Aggregate overhead | Highest project overhead |
| --- | ---: | ---: | ---: | ---: |
| 1 | 5.565 ms | 5.886 ms | +5.77% | +6.58% (php-amqplib) |
| 2 | 5.505 ms | 5.499 ms | −0.12% | +7.27% (php-amqplib) |
| 3 | 5.422 ms | 5.712 ms | +5.34% | +3.50% (php-amqplib) |

Both remaining misses were present with the scoring filter alone.
The unfiltered normalized arm incidentally returned all 20 raw spans,
including these two, without verifying ownership. The experimental
scanner separately failed to resolve:

- `AMQPChannel::queue_bind`, with untyped multiline parameters,
  multiple default forms, and no trailing comma on the final parameter.
- `Image::calculateCutout`, with union-typed multiline parameters
  and an opening brace on a separate line.

The inventories remained unchanged. Payloads were stable across
repeats. The prototype was measured in the disposable worktree.
Integration into a maintained experimental path requires a separate
code review and evidence for the resulting binary. The normal
product CLI and release qualification oracles remain unchanged.
[Raw development and fresh observations](../../benchmarks/results/2026-12-01-php-mask-confirmation.json)

Reproduction commands, pins and limits are in the
[frozen protocol](2026-12-01-php-mask-confirmation-protocol.md).
The existing benchmark guidance covers this paired method.
