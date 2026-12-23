# Real Laravel repository retrieval diagnostic — 2026-12-23

## Scope and frozen protocol

This read-only model-free diagnostic uses the actual public
[MrPunyapal/basic-crud](https://github.com/MrPunyapal/basic-crud/tree/a1ee55cfbcad94c2ac83071fdd5b9649e36aad4b)
Laravel app, exact commit `a1ee55cfbcad94c2ac83071fdd5b9649e36aad4b`, tree
`aeba1fe01610e7ea158e9a6edd9b39342ed4a5dd`. Git archive SHA-256:
`49f90d9707dbdc7cad4bde1257be285a61707a108d6748de2a88d9cf3d3a7720`.
The 169 exported files matched their exact Git blob identities; two
export-ignored GitHub metadata files were absent. No PHP, dependency
installation, external request from app code, or model inference occurred.

The twelve developer questions and separate complete-file evidence oracle
were authored from source inspection and frozen at
`980832c768e5d0b40ff1aa9ce11f8f8ca1612db6` before running retrieval.
The executable source was committed at
`ad43630a0c717e5c3b11b26910df3581660ce5ca`. The same four-file,
8,192-source-byte cap (paths and separators included) applies to all three
arms. In each arm the ranked four are packed in order with whole-file exact
source only; truncated or over-budget files are skipped, no refill beyond
the ranked four. All 12 ground-truth required file sets fit individually
within this cap (largest 7,738 bytes). No tasks or results were dropped.
The question manifest alone enters retrieval, never the oracle.

Arms:

- **Flat lexical:** distinct-word matching of path and whole readable text,
  case-insensitive; rank at most four. Uses the same checked ignore traversal
  and public `Project::read` (32 KiB complete read bound). Larger/truncated
  files are not rankable in this arm. Production and the normalized lab may
  rank bounded larger prefixes; no arm receives partial-file evidence credit.
- **Production:** actual `context::retrieve` as used by default (not the
  selective baseline lab arm).
- **Normalized lab:** existing unmodified `retrieve_lab(..., Normalized)`
  (identifier normalization and expanded query terms with its existing score
  threshold). It remains experimental, not the shipped default.

Three repeated retrieval calls per task and arm, rotating order, produced
identical respective ranks, paths, whole payload hashes and budgets.
The neutral scan enumerated 161 eligible files. Selected source file hashes
were rechecked against the snapshot. Only paths, counts, digests and timing
are retained in the [raw categorical report](../../benchmarks/results/2026-12-23-basic-crud-retrieval.json).
No answer is evaluated in this diagnostic. Timings are debug-build,
host-specific and cached; not a comparative speed claim.

## Results

| Arm | Complete tasks / 12 | Required whole files / 33 | Total packed bytes | Empty contexts |
|---|---:|---:|---:|---:|
| Flat lexical | 1 | 3 | 79,811 | 0 |
| Production | 0 | 8 | 55,453 | 3 |
| Normalized lab | 4 | 19 | 59,696 | 0 |

| Developer task | Required files | Flat lexical | Production | Normalized lab |
|---|---:|---:|---:|---:|
| api-create | 4 | 0 | 1 | 1 |
| slug-update | 2 | 2 | 0 | 2 |
| feature-toggle | 4 | 0 | 2 | 2 |
| locale | 4 | 0 | 2 | 2 |
| image-storage | 1 | 0 | 0 | 1 |
| url-upload | 4 | 0 | 0 | 3 |
| sort-filter | 2 | 0 | 1 | 2 |
| query-restore | 2 | 0 | 0 | 2 |
| soft-delete | 4 | 0 | 0 | 1 |
| category | 2 | 1 | 1 | 1 |
| rtl | 2 | 0 | 1 | 1 |
| api-list | 2 | 0 | 0 | 1 |

The normalized lab recovered complete source evidence on slug update, image
storage, sorting/filtering and previous query restoration. Production reached
zero complete tasks and delivered empty packed contexts on slug update,
image storage and URL upload because its selected lock/translation files were
too large or incomplete. Normalized retrieved more required source files but
still omitted necessary evidence on eight tasks. It lost a particular
required file on feature-toggle (enum), locale (registration) and RTL (Settings)
relative to production while gaining a different required file in each task.
Do not claim no evidence regression, even though per-task hit counts did not
decrease in this sample.

This is **actual evidence of a retrieval improvement from the existing
experimental mechanism on one real Laravel app**, not evidence that the
small local model writes correct code or that TinyBuilder should enable the
lab as its default. 4/12 complete tasks, 19/33 required files is still
insufficient. The questions were authored by the operator, not externally
independent, and the repo is one application rather than a representative
sample. They were frozen before observing any retrieval results, and all
failures remain in the denominator. The previous 2/2 retrieval-neutral
synthetic pairs and eight consumed inference outcomes are unchanged.

## Next focused milestone

Treat this real-app diagnostic as development evidence, not new held-out
validation for changes based on these failures. Focus on the retrieval
bottleneck: bounded identifier-normalized candidate selection, avoiding
oversized non-source "hits" that exhaust rank slots, and following relevant
Laravel policy/model/controller/action references while retaining exact
evidence and safe bounds. Freeze any candidate and use a new, independent
set of developer requests on different public Laravel app lineages. Require
grounded evidence coverage without silently losing earlier required files;
then test the same 1.5B model under a separately approved paired experiment.
Do not tune or cherry-pick current questions to manufacture a success.

## Reproduction

Use a separately verified export of the exact public commit at
`SOURCE_ROOT` (no application execution):

```powershell
cargo test --offline --locked --manifest-path rust/Cargo.toml --example basic_crud_retrieval
cargo run --offline --locked --manifest-path rust/Cargo.toml --example basic_crud_retrieval -- SOURCE_ROOT
```

Match the actual source SHA-256s in the report against the snapshot.
Compare the packed paths (not ranked-but-omitted paths) with the separately
frozen [oracle](2026-12-23-basic-crud-retrieval-oracle.json); count a complete
task iff every required path appears. Check file and source-byte caps;
treat an empty/error result as zero delivered evidence, not a dropped case.

Report SHA-256 `7c7b8fdc4497c3ff9f69b4f5a60733d91770f79c39895e925baedd4a5c4ddc34`.
