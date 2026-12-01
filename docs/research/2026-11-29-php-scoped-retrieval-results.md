# PHP owner lookup and excerpt boundary results

The [protocol and fixtures](2026-11-29-php-scoped-retrieval-protocol.md)
were frozen at `ae7cb6e`. The executable candidate was frozen before
confirmation at `2bdfe95b17a1930fb446f6eecb53ccbb8b17d694`. The Windows
release probe used for all three confirmation runs had SHA-256
`8c5cc070c7b65654fdd3b4f7b1da6348d4d18ed2d9963d9278bc5a6a32c30eb8`.

The two opt-ins work independently. `--scoped-php` recognizes an explicit
single `Class::method` definition request and can replace the aligned
excerpt with a bounded window containing the verified direct method of
a unique matching class in that checked file. The replacement preserves
all query terms present in the reference excerpt. `--complete-php-edge`
can include one standalone closing brace immediately after a clipped
return. It verifies the opener and brace depth outside strings and
comments, and charges the extra line and label bytes against the existing
file cap. It preserves other regions and their source order.

## Frozen confirmation

Three paired sweeps used 24 prompts across eight new synthetic lineages.
Each arm gave the same task-level recall across the sweeps.

| Arm | Complete tasks | Required spans | Qualified tasks | Mixed tasks | Short controls |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original normalized | 8/24 | 16/32 | 0/8 | 0/8 | 8/8 |
| Frozen source reuse | 9/24 | 17/32 | 0/8 | 1/8 | 8/8 |
| Scope only | 17/24 | 25/32 | 8/8 | 1/8 | 8/8 |
| Boundary only | 16/24 | 24/32 | 0/8 | 8/8 | 8/8 |
| Combined | 24/24 | 32/32 | 8/8 | 8/8 | 8/8 |

The combined arm scored zero wrong-owner overlaps. It retained every
required span the source-reuse comparator delivered and preserved the
exact payloads of all eight short controls. Source integrity, exact bytes,
offsets, region and file limits, output stability and scope checks passed.
The combined arm emitted 10,494 charged context bytes across the corpus
and used up to 6.93 MiB peak observed working set.

| Sweep | Original median | Combined median / p95 | Median overhead |
| --- | ---: | ---: | ---: |
| [1](../../benchmarks/results/2026-11-29-php-scope-confirmation-1.json) | 4.05 ms | 4.41 / 5.64 ms | 8.9% |
| [2](../../benchmarks/results/2026-11-29-php-scope-confirmation-2.json) | 3.97 ms | 4.38 / 5.23 ms | 10.3% |
| [3](../../benchmarks/results/2026-11-29-php-scope-confirmation-3.json) | 4.11 ms | 4.50 / 5.27 ms | 9.6% |

All three sweeps passed the 90% recall and 20% median overhead gates
for this corpus. The [initial development run](../../benchmarks/results/2026-11-29-php-scope-development.json)
completed 12/12 tasks and missed the timing gate at 20.45% overhead.
After tightening brace guards, the
[frozen development run](../../benchmarks/results/2026-11-29-php-scope-development-frozen.json)
completed 12/12 at 7.14% overhead. Timing changed across host conditions,
so the development difference is not attributed to the guard fix.

A post-hoc replay of the [earlier broader corpus](2026-11-29-shared-line-masks-results.md)
matched its archived source-reuse evidence. The combined arm recovered the
Signals class-qualified method and the Settlement method tail. That raised
recall from 20/24 to 22/24 tasks and 27/32 to 29/32 spans, with no previously
retrieved required span lost. Returns and Audit remained incomplete.

## Boundaries and follow-up

The TinyBuilder design chat recommended namespace ambiguity and nested
block closure controls. Local Rust tests check those cases, along with
comments, strings, duplicate root owner names and a closed method
followed by a separate block. Complex signatures, global resolution
across files, inherited methods and namespace aliases require additional
evidence and are outside this scanner. The two corpora share a fixture
generator and structural patterns. They establish bounded lab evidence.
Keep both options opt-in and test independently authored repository
layouts before considering an integrated default. No PHP fixture code or
model ran.

## Reproduce

```powershell
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
python -m benchmarks.php_scope_measure --corpus development --lab rust/target/release/examples/retrieval_lab.exe --output new-scope-development.json
foreach ($offset in 0..2) {
    python -m benchmarks.php_scope_measure --corpus confirmation --order-offset $offset --lab rust/target/release/examples/retrieval_lab.exe --output "new-scope-confirmation-$offset.json"
}
cargo test --manifest-path rust/Cargo.toml --all-targets --locked --offline
```
