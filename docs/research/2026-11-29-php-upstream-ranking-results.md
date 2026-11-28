# Independent upstream PHP ranking results

The [protocol and task manifest](2026-11-29-php-upstream-ranking-protocol.md)
were frozen before measurement at `764ec2df7b95f60c95165e7e6c28120a3878377c`.
The TinyBuilder candidate stayed at
`688cd0cad622060181953f06dd41f030f5903821`. The existing Windows lab binary
had SHA-256 `9575f076800f804e52c223f0126968fa1a56b88495eddf9acb2135cace07f5c3`,
which matches its prior benchmark. Upstream files were inspected as
inert source in a disposable external directory. No upstream files are
included in the repository.

## Retrieval outcome

| Check | Original normalized | Namespace | Namespace plus exact-owner boost |
| --- | ---: | ---: | ---: |
| Required spans delivered | 26/30 | 23/30 | 23/30 |
| Explicit owners identified | — | 18/18 | 18/18 |
| Complete qualified requests | — | 12/18 | 12/18 |
| Ordinary requests complete | 11/12 | 11/12 | 11/12 |
| Wrong owners reported | — | 0 | 0 |

Original normalized supplies lexical evidence without an exact-owner
verdict. Both namespace arms completed **23/30** tasks and missed the
90% task and span gates. All 90 paired namespace and boosted payloads
matched across the three runs after excluding time and memory. The
boost neither improved nor reduced recall against the namespace
comparator in these projects. It preserved every ordinary payload and
every required span that comparator emitted. Source digests, scope,
exact bytes, offsets, budgets and stability checks passed.

The namespace output omitted six methods longer than its fixed
16-line limit. The methods range from 21 to 113 lines and from 484 to
4,744 charged bytes including their range labels. All would fit the
existing 12 KiB file-byte budget. Original normalized delivered four of
those six spans and missed two. The namespace arms recovered the short
Laravel TestResponse method that original normalized missed. The lone
ordinary miss came from Composer Semver, where neither ranker selected
the intervals source for the intersection question. For Laravel's two
classes named Repository with a get method, both namespaces were
identified correctly, and the longer cache method was omitted.

## Pinned sources and latency

The per-project median is the median of five case medians. Each range
shows the three sweeps separately from the overall gate calculation.

| Upstream source | Files | Boost tasks complete | Original project median range | Boost project median range |
| --- | ---: | ---: | ---: | ---: |
| [Composer Semver](https://github.com/composer/semver/tree/e6f8ac797a0cb36d71d8aaf8388798dadb431c97) | 16 | 2/5 | 3.84–4.15 ms | 3.87–4.51 ms |
| [League Container](https://github.com/thephpleague/container/tree/4fee6c75b3368dba3682a67439b57f8e24ab3eb7) | 66 | 4/5 | 8.64–8.97 ms | 9.16–9.50 ms |
| [Symfony Console](https://github.com/symfony/console/tree/07ba36a7d7a74b105fc3a07c66a6640a3cc1d01a) | 188 | 4/5 | 16.69–17.55 ms | 17.34–18.76 ms |
| [Illuminate Collections](https://github.com/illuminate/collections/tree/cc8609149d9100ec65d1f9a2629aaa2cef70efe5) | 13 | 4/5 | 4.66–4.70 ms | 5.69–6.60 ms |
| [phpdotenv](https://github.com/vlucas/phpdotenv/tree/ba37876e98122ca15151247ce1187d20ee8bf4e0) | 43 | 5/5 | 6.33–6.39 ms | 6.27–6.70 ms |
| [Laravel Framework](https://github.com/laravel/framework/tree/1f4b7cde51ba36252dd71ee3e638e176e55549a9) | 1,957 | 4/5 | 217.29–223.63 ms | 218.92–224.68 ms |

| Sweep | Original median | Boost median / p95 | Boost overhead against original |
| --- | ---: | ---: | ---: |
| [1](../../benchmarks/results/2026-11-29-php-upstream-ranking-1.json) | 7.46 ms | 7.63 / 224.73 ms | 2.3% |
| [2](../../benchmarks/results/2026-11-29-php-upstream-ranking-2.json) | 7.63 ms | 8.08 / 220.45 ms | 6.0% |
| [3](../../benchmarks/results/2026-11-29-php-upstream-ranking-3.json) | 7.70 ms | 8.14 / 218.99 ms | 5.7% |

The aggregate median passed the 20% gate each time. Illuminate
Collections was about 22–40% slower by project median in these runs.
The boosted arm's maximum observed working set was 12.59 MiB. It
emitted 250,660 charged bytes per sweep, identical to the namespace
comparator. Original normalized emitted 821,381 bytes.

The design chat flagged shared ancestry. Illuminate Collections and
Laravel Framework are related. Their pinned Arr.php files are
byte-identical, and their pinned Collection.php and LazyCollection.php
files differ. Grouping the two related trees yields 76.0% macro
complete-task recall across five groups for the boosted arm. The
task-weighted 23/30 score is 76.7%. These are descriptive results for
selected methods and versions, with no statistical independence claim.

## Decision and reproduction

The documented acquisition command reproduced all six pinned tree hashes
in a separate disposable directory.

Keep the rank boost opt-in. The largest observed loss came from the
namespace evidence line limit. Compare a byte-budgeted method extraction
policy on new development examples before another upstream confirmation.
Preserve the evidence and permissions caps and check per-project latency.

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
python -m benchmarks.php_upstream_measure --source-root E:/new-php-upstream-snapshots --prepare-only
foreach ($offset in 0..2) {
    python -m benchmarks.php_upstream_measure --source-root E:/new-php-upstream-snapshots --lab rust/target/release/examples/retrieval_lab.exe --order-offset $offset --output "upstream-$offset.json"
}
```
