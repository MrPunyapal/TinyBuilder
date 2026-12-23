# Frozen Laravel factual pilot — actual Windows result, 2026-12-23

**NO-GO for semantic improvement with Qwen2.5-Coder-1.5B-Instruct Q4_K_M under this protocol.** Both arms scored 0/4 exact factual triples, 0/4 grounded successes and 6/12 matching components. The reference-aware arm supplied all required source in 4/4 cases versus 0/4 for lexical. This separates successful retrieval from unsuccessful reasoning; it does not prove a general coding failure, causal source reliance, or product readiness.

## Identity and protocol

- Frozen corpus/oracle: `67d376ccd0e0c4de98e54d91cc7a3ffc04c80d3e`.
- Executed source: `b356708c13b3b7137cb53c101a9ff404d86ffa6c`, tree `e5713e65deec7930222ed873665841d4c250d325`. Corrective CI-only archive allowlist commit `e063b010972a4f437403c1c204d6abfd91991ee5` did not change Rust, corpus, pins or oracle; its source distribution check passed before first launch. Local subset focused tests: 25/25 passed.
- Driver SHA-256: `cf4283f26bea9662420fff8fbe9c591e3a114d8f52e0f764022e679713857e1f`.
- Binding record SHA-256: `764e0794bd7ead58168748b1f8faf4552a265e51a6b06bf28ac6056b3067179c`.
- Private preflight SHA-256: `e1719bd5aa743d4dc9f8999565a1cadb212c8a8feb2b3e0f38034f9cc1885d80`.
- CPU-only RPC-disabled runtime SHA-256: `3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10`.
- Model SHA-256: `29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104`.
- Grammar SHA-256: `00531fbdc0a445d78fe42185ce60d0ed81bf655fb4029dbeae03b1bd2c3b5067`.
- One completion per frozen cell; identical model, grammar, seed, temperature, context budget and completion limit, different retrieval inputs. Three files / 1024 bytes per arm. No output text retained; the grader recorded component-match booleans, no model answer.
- Owner approved eight sequential completions; isolated private consent record SHA-256 `f9e65d9a3ee5eb3515a0b78207b72721e253638f05b6258943dd6e3ec0bc44c4`. Non-elevated potentially connected Windows host; containment is not proven. No candidate PHP execution, downloads, paid API calls, retries, or Codex turns.

## Results in chronological execution order

Component matches are decision / operator / helper. Elapsed is driver milliseconds including startup, request and shutdown; peak is monitored process-tree GiB.

| Run | Task | Arm | Complete evidence | Matches | Semantic answer | Prompt tokens | Elapsed ms | Peak GiB |
|---:|---|---|---|---|---|---:|---:|---:|
| 1 | E | lexical | no | 110 | incorrect | 309 | 2968 | 1.734 |
| 2 | E | laravel-references | yes | 110 | incorrect | 295 | 2980 | 1.742 |
| 3 | F | laravel-references | yes | 100 | incorrect | 281 | 2915 | 1.730 |
| 4 | F | lexical | no | 000 | incorrect | 294 | 2953 | 1.738 |
| 5 | G | lexical | no | 011 | incorrect | 330 | 3120 | 1.735 |
| 6 | G | laravel-references | yes | 011 | incorrect | 347 | 3185 | 1.737 |
| 7 | H | laravel-references | yes | 001 | incorrect | 347 | 3205 | 1.748 |
| 8 | H | lexical | no | 101 | incorrect | 330 | 3140 | 1.735 |

All eight finished with valid grammar, four completion tokens, no abstention, no unassessable answer, exit 0, and matching reservations, receipts, and distinct consumed markers. Each had six independent observer samples, an owned loopback listener, no residual runtime/listener, and verified process-tree cleanup. Maximum monitored working set 1.748 GiB. Driver elapsed 2915–3205 ms. No review-eligible private answer files exist. All eight trial IDs are permanently consumed; no reuse.

## Retained private evidence digests

The local operator independently reread all eight metrics and observation files, checked matching hashes, all receipts and absent private-answer artifacts. No raw outputs or private paths are included here.

| Attempt | Metrics SHA-256 | Independent observation SHA-256 |
|---|---|---|
| `ca12a7dfced04cd68bc4c60882344f76` | `eb184534ec0c1dd5a28192b414b3165e3f5d64e4c7e22ae7a0950f5da7941a8a` | `cd169a66da1fdd57b73df179da7bd65eef327cb2de286fe4115b06973d6fd185` |
| `ca129aec63734dafbf45b57e0861394e` | `91386f936f8fd047a61e8ff49fc2d73e61bd4fab488baa51f85672d5f304f78c` | `089a8dc4f50b6ea4bf3407df79b75a2d9d493e56f5a89dab0a42ad83e647ca0b` |
| `ca1214b3053841448bbd5702201e55a9` | `320412aaa0e3f69ac2617caa18a0c3557174e87a7fc2e83e9aa228afb454dd30` | `7284f98bcab405d69e4da62dca64171344b15c7548c6ea5e5dfd715df2fcd074` |
| `ca1236c71cd94efa84955fde6eba9c5d` | `0bb95d65bf9f4260c8f2f0baa856340ab7a565c4137ea9b0cd409429877946d7` | `ccd85f84431b4c0ad13ed74e98af91a70d333cded7a8627a92122acd1d50e1ca` |
| `ca12763ad3954ae39666dceab2824fb5` | `658881d141f321dbdb771c1d6f73ec88ee2fdc433393d1ee293e4cfa09562f49` | `ce03b5eb86196dd8c6ff43fa3f510ef7788178015fff11e5961100ed82603754` |
| `ca12f10821b5477e97c772aaf57f5b1d` | `dcb7fc4d4b82fa524fce2d72866583609d4cc74d66ac1964361c1b738f59ad3b` | `2d36b6e1f244fceb45adde561ea0f70e5d634e1bdae22e3e6844dbee0f95dd1c` |
| `ca12d86e259540738480f7c0718c19fc` | `543da885feecedbb67d58e1c8ba10d7cda6573b3ad9edd191ff4d508e69764c3` | `d0c590e6fb914594435330cfa45888cd68aed436307c04096c5d0875ba340b6b` |
| `ca12fceecc0048138e21d411544c4b41` | `a16a9ac8a1e81a17961302bf6c0ae2ec63547c8f4a215ce0826dd446abcfafe9` | `11f5b204bd607cec1a28952c7b5a7863729f301a58e600db941339de0128944a` |

## Decision

Do not rerun these cases, relax the grader, cherry-pick partial matches, increase the model size to claim that retrieval alone works, or present a grammar-constrained answer as evidence of app-building ability. Keep reference-aware retrieval as an experimental component: three held-out app corpus audits show deterministic retrieval improvements, not semantic intelligence. For a useful Laravel agent, the next experiment must isolate a reusable tool-assisted reasoning/editing mechanism: a genuinely unseen small app change, a frozen set of acceptance tests independent of the candidate, the same model and budget in the baseline and tool-assisted arms, and an explicit separate execution/containment gate. Until that is qualified, no application-building or release claim is justified.
