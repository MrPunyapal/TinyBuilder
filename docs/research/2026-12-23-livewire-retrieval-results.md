# Second real Laravel app — budget-aware retrieval diagnostic, 2026-12-23

The [budget-aware normalized protocol](2026-12-23-budgeted-normalized-protocol.md)
was committed at `2334ac7413b81dd58f4e7fb70535a1fc8850d3b4`. The
opt-in lab candidate was frozen after six synthetic development tests at
`cc463df73caa55f94f0d4c1dd863d96b7126a0ef`, before selecting this app
and authoring its questions.

## Source and procedure

Public [MrPunyapal/livewire-chat-app](https://github.com/MrPunyapal/livewire-chat-app/tree/92572230f7d5ea3a2ff8d9f9e4fa3ba45bacf352)
commit `92572230f7d5ea3a2ff8d9f9e4fa3ba45bacf352`,
tree `8874e9a92a3968aeb4404eb94da99fd31f65704b`,
archive SHA-256 `58317017e76563fc7f2acbcfa8bf729028f264aeccc9540f22196a300b0ce45b`.
The 199 exported files match exact Git blob identities; two export-ignored
GitHub metadata files were absent. The questions and separate oracle were
frozen at `7b01368f0c0eb5c25e726d668ea931e722298299`;
the probe was frozen at `a7903eb94087c8a255b18a5105c832dc407fa3b2`.
This is a second app lineage with questions authored after candidate freeze
and before retrieval, **not independently authored by a separate reviewer**.

All 12 questions and 32 required source files were scored. Every required set
fits individually within the four-file, 8,192-byte complete-source cap
(the cap includes paths and separators). No case was dropped or replaced.
The same three previous arms and one new lab-only budget-aware arm share the
packer. The latter admits up to 32 normalized-ranked candidates while applying
the final byte and file cap. No ranking rules, term weights or oracle changed.
For budget-aware rows, `ranked` lists admitted paths, not the entire
underlying candidate order; the `considered` and `skipped` counters expose
the bounded scan. Neutral control has the existing 32 KiB complete-read
bound; production and normalized may rank larger bounded prefixes, but
no arm gets credit for truncated data.

Four rotated repeated measurements per task and arm produced stable exact
ranked/packed paths, hashes and budget accounting. Neutral traversal counted
189 eligible files. Full packed-file hashes were verified against the
snapshot. No application code, model, inference or Codex turn ran.

## Results

| Arm | Complete / 12 | Required files / 32 | Total packed bytes | Empty |
|---|---:|---:|---:|---:|
| flat-lexical | 0 | 3 | 73,810 | 0 |
| production | 0 | 5 | 67,734 | 0 |
| normalized-lab | 1 | 17 | 66,120 | 0 |
| budgeted-normalized | 2 | 19 | 82,907 | 0 |

| Developer task | Required source files | Flat lexical | Production | Normalized | Budgeted normalized |
|---|---:|---:|---:|---:|---:|
| create-message | 4 | 1 | 1 | 2 | 2 |
| edit-message | 2 | 1 | 1 | 2 | 2 |
| delete-message | 3 | 0 | 0 | 2 | 3 |
| favorite-toggle | 3 | 0 | 1 | 1 | 1 |
| favorite-filter | 2 | 0 | 1 | 1 | 1 |
| create-room | 3 | 0 | 0 | 1 | 1 |
| room-search | 2 | 0 | 0 | 1 | 1 |
| profile-permission | 2 | 1 | 0 | 1 | 1 |
| profile-image | 3 | 0 | 0 | 2 | 2 |
| add-members | 2 | 0 | 0 | 1 | 1 |
| message-reply | 3 | 0 | 1 | 1 | 2 |
| chat-entry | 3 | 0 | 0 | 2 | 2 |

Budget-aware admission recovered the Chat model in delete-message, making
that task complete, and Save component in message-reply, increasing its
required coverage from 1/3 to 2/3. No normalized-lab required file was lost
in this app. The budget candidate picked two more necessary files overall
and one more complete task, but ten tasks still lack complete evidence.
It reached the 32-candidate limit on favorite-toggle, favorite-filter and
profile-image without further necessary coverage. Packed bytes rose from
66,120 to 82,907 (+25.4%). Debug-build per-task median-of-four then median
across tasks: normalized 61.419 ms vs budgeted 62.150 ms; approximately 1.2%
observed increase, not a release performance guarantee.

The result confirms a modest **incremental retrieval mechanism** improvement
under a common source cap on a second real app. It does not establish
retaining all necessary source in production, semantic accuracy, a safe default
or app-building capability. These two public apps have the same owner;
broader independent evaluation, including no-evidence questions, remains
necessary. Original current production behavior and previous experiments
remain unchanged. Do not choose only these improved tasks for a model trial.

## Next decision

The existing normalization is the larger observed gain; budget-aware
admission improves it slightly, but ranking still misses important cross-file
definitions. Do not widen the memory/context budgets or spend inference
on cases without adequate evidence. A separate narrow candidate to resolve
verified local PHP class references (including direct relationship and
controller/action/model links) is a more relevant next research direction.
Freeze development controls and a different real-app test before measuring.
No live inference is authorized by this report.

Reproduce the offline probe against a separately verified snapshot:

```powershell
cargo test --offline --locked --manifest-path rust/Cargo.toml --lib context::budgeted
cargo test --offline --locked --manifest-path rust/Cargo.toml --example livewire_retrieval
cargo run --offline --locked --manifest-path rust/Cargo.toml --example livewire_retrieval -- SOURCE_ROOT
```

Raw categorical [report](../../benchmarks/results/2026-12-23-livewire-retrieval.json)
SHA-256 `2705c2cec61cdac71c07c4a522756095888357d5f106658a4c8dae705db65072`. Compare delivered whole files to the separately frozen
[oracle](2026-12-23-livewire-retrieval-oracle.json).
