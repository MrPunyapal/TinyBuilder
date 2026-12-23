# Anchored edit: frozen real-app preview, before inference

Adapter protocol `a6426952b4c4e97c632d0674c5efddff086a5464`, initial implementation `0d186e3ac41c89779c386442224fa165154d09dd`, frozen tasks and separate behavior tests `cc2ed00cb226d077c99182a75ef39cee566f5a2d`. Four independent starting states at PingCRM commit `59c77d038f47758417119c28d840025caa9aac6d`, MIT: contacts pagination, phone search, organization city search, contact ordering. Exact file digests verified via the manifest; test source is not in the requests. No candidate emitted, executed, or applied.

Initial full anchor table preview `a6fb902d65e81977d545f8af94d242e35d204b57` failed the static 4096-token context gate on I: 4204 prompt + 256 completion. J/K/L anchored prompts were 3034/2288/3022 respectively. This is a negative mechanical result, not a model answer. Retained unchanged original preview; no tasks dropped. Generic compact representation only: prefix every editable source line with the original ordinal ID, or zero when ineligible. No source text is removed, reordered, or repeated; read-only supporting files are unchanged. Tests verify byte-for-byte reversibility including CRLF and no final newline, identical ID assignments and same exact baseline request hashes. No task-specific changes, no result-based selection and no live trials.

Static metadata tokenizer matched all eight prior frozen factual prompt vectors before counting these new rendered prompts. This is not native runtime tokenization qualification; actual runtime preflight must match exactly before any completion.

| Task | Arm | Source bytes | Eligible anchors | Prompt tokens | Completion cap | Fits 4096 |
|---|---|---:|---:|---:|---:|---|
| I | exact | 6822 | 63 | 1950 | 256 | yes |
| I | anchor-compact | 6822 | 63 | 2422 | 256 | yes |
| J | exact | 6822 | 32 | 1954 | 256 | yes |
| J | anchor-compact | 6822 | 32 | 2156 | 256 | yes |
| K | exact | 5252 | 23 | 1542 | 256 | yes |
| K | anchor-compact | 5252 | 23 | 1682 | 256 | yes |
| L | exact | 6822 | 32 | 1942 | 256 | yes |
| L | anchor-compact | 6822 | 32 | 2144 | 256 | yes |

All eight fit statically. No new inference, PHP execution or model download. Seven focused model-free adapter tests passed; independent PHP acceptance tests are written but not executed. The next gate is a trusted, isolated Laravel test environment with reproducible dependencies and baseline/reference/negative controls. Candidate execution remains prohibited until separately qualified and authorized. Even successful patch admission is not semantic success.
