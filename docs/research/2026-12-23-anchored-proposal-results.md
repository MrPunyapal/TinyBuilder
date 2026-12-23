# Real Laravel anchored edit proposal pilot — NO-GO, 2026-12-23

Both arms produced **zero admitted edits** on four independent frozen PingCRM tasks. Exact text: two rejected, two truncated; compact anchor: four truncated. All eight runtimes passed the technical, identity, input-token, response-accounting, external-observation and cleanup gates. Native runtime transport worked, but neither method produced an admissible edit. No candidate survived to score for semantic correctness. Do not report a semantic improvement, full app-building ability, or qualified candidate containment. The anchored method was not better on admission in this small pilot.

## Identity and scope

- Frozen tasks and independent tests: `cc2ed00cb226d077c99182a75ef39cee566f5a2d`. Separate audited Laravel 13.49.0 evaluator with four correct reference passes, eight original app passes and eight expected unmodified/wrong failures on `fc8bd0d0ab7e5eb41bbd4031d18eda35ad83411a`. The candidate-admission gate remains unqualified.
- Executed source `d8da1937e400b84f52cd65978c6df08afc50e648`; tree `d758b6a43f79a9842c034fd2164c9ef42dd68b1e`; 336 offline tests passed and three ignored.
- Driver SHA-256 `79f5e7598a5e23bb82f76b1e6716e1b5555a77a94bfba9f7dae28bb216cc4fa4`; record `a9f689adce05cee111e59f87a767ff7cd413d04e61c72f7c763b9605ce3486eb`; preflight `06a1e1b722fc999dd6e1fe3a6e150abf57be64cb4a89f5a7653a94ddab8c0679`.
- Same CPU-only RPC-disabled server `3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10`, same 1.5B Q4_K_M model `29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104`. Fixed seed 1, temp 0, context 4096, 256 completion-token cap, paired identical source content; grammar differs only by response syntax.
- The owner authorized eight sequential proposal-only completions with inert retention if admitted, not candidate execution. Consent ledger digest `a5d24e9e7844c3a959c6a1b473f8ac1bcf481b54af94844d30041c69e50acc81`. Connected non-elevated Windows risk disclosed; this is not network containment qualification. No model downloads, retries, generated-code execution, paid API or Codex turns.

## Exact chronological results

| # | Task | Arm | Mechanical status | Prompt tokens | Completion tokens | Driver elapsed ms | Peak GiB |
|---:|---|---|---|---:|---:|---:|---:|
| 1 | I | exact | rejected | 1950 | 38 | 12312 | 1.762 |
| 2 | I | anchor-compact | truncated | 2422 | 256 | 24144 | 1.761 |
| 3 | J | anchor-compact | truncated | 2156 | 256 | 21946 | 1.760 |
| 4 | J | exact | truncated | 1954 | 256 | 20608 | 1.760 |
| 5 | K | exact | truncated | 1542 | 256 | 18201 | 1.766 |
| 6 | K | anchor-compact | truncated | 1682 | 256 | 18958 | 1.760 |
| 7 | L | anchor-compact | truncated | 2144 | 256 | 21929 | 1.762 |
| 8 | L | exact | rejected | 1942 | 77 | 13524 | 1.759 |

All four compact-anchor outputs exhausted the generation budget. Two exact outputs stopped but did not pass strict mechanical validation. Since invalid/truncated raw outputs are deliberately discarded, the precise content and reason for their invalidity are **unknown**; cannot claim looping or actual PHP correctness. No private proposal files exist. All reservations, markers and receipts are permanently consumed and verified. The operator independently checked metrics digests against observations, every runtime exited, every owned listener released, and no matching residual process remained.

## Retained evidence digests

| Attempt | Metrics SHA-256 | Independent observation SHA-256 |
|---|---|---|
| `ca13b20491f4449da8731273dc67671f` | `241be65a3755c399cd6966db5fa2b263aae6ed7a27ba8bd70247b677cc014d4b` | `d168f0d67ff29da1d8f2c08ff5b9359a0a57d51eaeff6d012d143921bcc74531` |
| `ca1303a6ebde468c9e5913530f7efa13` | `941126b929a16e486ef8ddacd25c311a53d860138d1034f9f745f8ffaa4464fa` | `38780c3cf318548efbd1a6119b08c5c35c202876ee6d69a911019171ea415abb` |
| `ca13d7ac0a1a489e8745bfa039f48fd6` | `5908d7134ecd7282405132598d92441b1f29d96e508091a0e3909a9de6d30444` | `4be354adf424c4b18eeac76239fa27f5695449723cd8f83102b2cec225833038` |
| `ca1331c4959f47b2b76a53d25e557e2d` | `8c2138537a50fec0f690a6207631ccbe7bd0f5fd8c0dab96ac0c77765c12eb24` | `b26e63504a4978bf5a4e64cab2cf928523cba9511b4c42e50518515367ddce70` |
| `ca13cd1421cf4ad8b7d4708938d86791` | `fe1e118904065ad2a596d6b0d6a56055da7f65674ea9bcff44591ea971128c13` | `e2912e513533798cd9c4945be967fecb0244fd56a4e62780ae25eb25f3cc3c9e` |
| `ca13594c19754e32abd132d3fa7f4a93` | `e50db4cd07af4e3e8bd89fed6ccc904a33663ccc27a2996d7c2de5ad7b15c9c5` | `48b6ee7cb32c7cd8ba911d81ed4b965fc66f4d66729c6e94592fa94ea30a2eaa` |
| `ca13e99ac3074d8f9022541007fa67e3` | `c23e6465211c5a3b1f181319c784587ef43cd6b2983660a2b7184584b6553ed1` | `45058356faa5c76b568ca0f053dd3b45881924d18822696b81edfee111096dc6` |
| `ca139dca44e6431a9309783cb40f4e54` | `ed85246a954c1c108a6b95f6ef0601d5db3b070b256c70f36c91ab0e31eb79ef` | `d6d5ab8e4a6c4da96eb131e030d0a22b8f05d59b4fbcf2e575737f347ddc71b9` |

## Decision

Stop this experimental configuration. More retrieval, longer generation budgets or a retry on these same tasks would not establish a useful coding mechanism and must not be represented as progress. The independent Laravel behavioral oracle is reusable. A new experiment, if warranted, must use a new frozen held-out corpus and a materially distinct mechanism such as deterministic, general syntax-aware Laravel edits or a model selecting a verified operation and arguments; no task-specific answer injection, hidden tests in the prompt or gold-derived suggestions. A standalone deterministic scaffold builder is useful to Laravel developers even without a model, but is not evidence of model intelligence. Independent acceptance tests and the candidate isolation gate remain required before executing any model proposal. Preserve the negative results and do not publish TinyBuilder as a useful local coding agent on this evidence.
