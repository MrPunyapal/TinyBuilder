# TinyBuilder project status

## December 20, 2026 | Draft native tooling migration

[PR #53](https://github.com/MrPunyapal/TinyBuilder/pull/53) moves the active
build, package checks, scripted evidence and workflows to Rust. See the
[migration record](research/2026-12-20-native-tooling.md) for the preserved
base, limits and review gates. Use [native tooling](../tooling/README.md)
on this branch. Older Python commands below are historical. No live attempt,
new runtime authorization or qualification is implied by this work.

## December 18, 2026 | Milestone A.1, first live failure

The one private Windows development attempt at [1b4a79c](https://github.com/MrPunyapal/TinyBuilder/commit/1b4a79c95c4ec49de7351261555f28e8091cb20a)
returned `operation_failed`. The child resumed, the worker started and joined,
and ten samples stayed within the observed memory limits. The child was still
running when the supervisor stopped it. The Job emptied and the listener was
released. The attempt is spent. Preserve the private outcome and marker.

**Cause unknown.** The [original classifier](https://github.com/MrPunyapal/TinyBuilder/blob/1b4a79c95c4ec49de7351261555f28e8091cb20a/rust/examples/smoke/driver.rs#L232-L261)
discarded unmapped errors and reported completion details only on success.
Child output was disabled. The server token-source label came from the pins.
No retained observation proves even a successful health check. Elapsed time
cannot identify the last endpoint, runtime compatibility or model quality.

| Original failure paths | What the evidence establishes |
| --- | --- |
| Initial sample, resume or worker start | Repeated supervision samples and resume exclude these. Worker disconnect via panic conflicts with successful join. |
| Later monitoring | Job membership, identity, telemetry or arithmetic errors remain possible. A budget stop had its own outcome. |
| Any request | Listener or connection ownership, TCP inspection, I/O, status, framing, size and object shape errors were generic. Invalid JSON had a separate rejection. |
| Startup and authentication | Health status, either negative probe, authenticated properties, slot, context, alias, build, template and model listing remain unresolved. |
| Template and tokenizer | Rendering or token ID mismatch and count request failure remain possible. The fixed 34-token reference fits the budget. A count mismatch had its own outcome. |
| Chat | Transport, field sets, timing types, counts and durations could fail generically. Identity, choice and usage conflicts had a separate rejection. |

The b12658 [routes](https://github.com/ggml-org/llama.cpp/blob/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342/tools/server/server.cpp#L178-L211),
[authentication](https://github.com/ggml-org/llama.cpp/blob/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342/tools/server/server-http.cpp#L337-L416)
and [completion serializer](https://github.com/ggml-org/llama.cpp/blob/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342/tools/server/server-task.cpp#L415-L449)
give no basis to rank those causes or change the protocol.

The [shared supervisor](../rust/examples/smoke/driver.rs) now retains
`failure` alongside any `cleanup_failure`. [Diagnostics](../rust/examples/smoke/diagnostic.rs)
use fixed labels, optional transport phase, numeric OS and HTTP codes and
allowlisted error types when decoding succeeded. Rejected statuses still
stop at the header. No raw peer text, credentials, paths or answer are
included in diagnostics. Cleanup uncertainty still prevents acceptance.

The frozen Windows example tests below now pass 15 strict and 17 development
tests, including shared cases and synthetic failures. Strict qualification
remains paused. A new development attempt needs a fresh ID, register and
record for the new source, separate construction approval, independent binary
verification and separate single-use launch approval.

## December 18, 2026 | Milestone A, model-free development contract

[Foundation #51](https://github.com/MrPunyapal/TinyBuilder/pull/51) landed at
`a54b418b78227324142f6089ac0596248562e15a`. The new
[development example](../rust/examples/runtime_development.rs) is a separate
Windows x64 experiment. It shares the [supervisor](../rust/examples/smoke/driver.rs)
and locked artifact checks with the strict example. The latter still requires
its original offline record and bindings. Historical reports remain tied to
their original candidates. The CLI and TUI expose neither experiment.

- Scope is one fixed Qwen 1.5B Q4_K_M request on b12658. A connected host
  permits residual local file and outbound access by the native process.
  Authenticated loopback, the runtime's offline option and Job supervision
  do not isolate the host. Keep untrusted inputs, tools and agents out.
- The development record has exactly `policy` (`connected-development-v1`),
  `connected_host_risk_accepted`, `trusted_loader_verified` (both true),
  `attempt_id` (fresh 32 lowercase hex digits) and `identity` (the 20 common
  [identity fields](../rust/examples/smoke/identity.rs), excluding
  `offline_verified`). Verify current custody, paths, ancestors, permissions
  and loader trust before attesting. Use a new private record and exact
  source. Never convert or reuse an old approval.
- Only a separately approved build may bind `TINYBUILDER_DEV_V1_RECORD_SHA256`,
  `TINYBUILDER_DEV_V1_MANIFEST_SHA256` and `TINYBUILDER_DEV_V1_SOURCE`.
  Independently verify its digest before separate single-use launch consent.
  The sole invocation shape is `--development-v1 RECORD DRIVER_SHA256 ATTEMPT_ID`.
  The operator maintains the external register. Before spawn the driver
  exclusively creates and flushes `tinybuilder-development-ATTEMPT_ID.used`
  beside the pinned model. Keep it even on failure. This guards against
  accidental reuse under trusted custody. It cannot prevent deliberate deletion.
- Model-free Windows tests use
  `cargo test --frozen --manifest-path rust/Cargo.toml --example runtime_smoke --example runtime_development`.
  The two example harnesses passed 11 and 13 tests respectively, including
  shared cases. Live completion, cancellation and resource usage remain open.

## December 17, 2026

[Runtime #49](https://github.com/MrPunyapal/TinyBuilder/pull/49) and
[native TUI #50](https://github.com/MrPunyapal/TinyBuilder/pull/50) are integrated
at [a787514](https://github.com/MrPunyapal/TinyBuilder/commit/a787514ac8c78e94f4ef706b8faa759f17eaf43d).
The seven project push workflows passed all 14 applicable jobs. The
[combined model-free report](NATIVE_TUI.md#combined-model-free-qualification)
covers the same tree. The native CLI supports inspection, search and reading.
The interactive [Rust TUI](NATIVE_TUI.md) shares these read-only operations.
It has no model session, editing, command execution or MCP client.

Strict qualification is paused before construction. The experimental b12658
path has static and model-free evidence only. The supported CLI keeps its
b12359 inference gate. Live token counts, completion quality, resource use
and cleanup with the real model remain unverified. No release is qualified.

## Actual Coding Intelligence v1 (proposed)

1. **A. Local inference.** Start with one fixed request to the retained Qwen
   1.5B model. Check authentication, token accounting, completion, latency,
   peak memory and cleanup. Verify live cancellation separately before
   relying on it. Record failed attempts.
2. **B. Repository intelligence.** Freeze independent reading and coding tasks
   and scoring rules first. Compare against direct inspection and deterministic
   retrieval. Report correctness, unsupported claims, abstentions, tokens,
   latency and resource use. Retain negative results. Smaller prompts alone
   do not demonstrate better answers.
3. **C. Native AI interface.** Reuse the shared Rust application for qualified
   inference. Keep answer display separate from permission requests.
4. **D. External agents.** Gate native MCP and delegation to Codex or Claude
   Code behind explicit consent. Compare quality and cost with direct work.
   Direct inspection led the [earlier pilot](research/2026-12-09-phase53-pilot.md).
5. **E. Coding actions.** Introduce reviewed edits and scoped execution in
   stages. Require per-action approval, containment and semantic evaluation
   before accepting generated changes.
6. **F. Distribution.** Replace [Python tooling](PYTHON_ROADMAP.md) as native
   equivalents prove parity. Retain reproducible research. Resolve dependency,
   terminal, packaging and [release gates](RELEASE_0_1.md) separately.

For A, propose a separate development contract for a non-elevated session
on a potentially connected host. Require explicit risk acceptance, verified
artifacts and loader paths, authenticated loopback, bounded resources,
timeouts, cancellation and owned process cleanup. Exclude external endpoints,
agents and tools. Keep the strict offline contract intact. Neither contract
confers release approval.

## December 16, 2026 (historical)

Runtime #49 had landed at `59a9cd9623fdea507769987ac5a656dc7c39b816`.
The TUI was then a separate draft. Earlier entries below describe the
decisions and gates in force at the time.

## December 15, 2026

[Review corrections and current owner gates](research/2026-12-15-review-corrections.md)
supersede earlier launch proposals. The product retains b12359. The b12658 lab
has model-free and static evidence only. Construction and inference remain blocked.

## December 14, 2026

See the [runtime eligibility ledger](research/2026-12-14-runtime-eligibility.md) for advisory disposition, local corrections and pending owner decisions.

Work resumed on [model-free runtime qualification](research/2026-12-14-runtime-contract.md).
The b12359 contract tests exercise the native transport with a trusted test
process. The [Phase 2 driver](research/2026-12-14-runtime-phase2.md) adds strict decoding,
owner cancellation and sampled Windows Job telemetry in a separate Rust example.
The supported CLI retains its original limitations. No runtime or model is qualified for release. The [one-request proposal](research/2026-12-14-runtime-smoke.md)
requires separate approval. Direct inspection remains the baseline.

## December 9, 2026

Phase 5 research is complete. Development is on pause. [PR #44](https://github.com/MrPunyapal/TinyBuilder/pull/44)
brought the reviewed work from #42 and #43 into
[main at 633be29](https://github.com/MrPunyapal/TinyBuilder/commit/633be2913e1c626c8e10649bd765ae5c1af3006a).
Six project CI workflows passed on that commit.

- The [compact formats](research/2026-12-09-efficient-evidence-delegation.md)
  used more bytes than direct inspection. In the
  [offline inspection study](research/2026-12-09-phase53-pilot.md), direct
  inspection answered 20 of 24 cases. Delegation and automatic routing each
  answered 19. Keep direct inspection as the default for these tasks and the
  other methods in the experiments.
- The [portable evaluator PR](https://github.com/MrPunyapal/TinyBuilder/pull/28)
  was closed as deferred. Its branch is preserved.
- The standalone 0.1 preview remains on hold. The
  [readiness plans](research/2026-12-08-evaluator-and-runtime-readiness.md)
  cover the pending runtime, clean-machine, and evaluator checks. Run candidates
  only after the evaluator is qualified and the owner approves.
- See [open pull requests](https://github.com/MrPunyapal/TinyBuilder/pulls)
  and [CI runs](https://github.com/MrPunyapal/TinyBuilder/actions) for live state.

The following sections preserve the December 7 snapshot.

## 2026-12-07 PR #27 schema finding

PR #27's callback batch decoder accepted a positional top-level Serde struct
sequence despite its documented object-only JSON schema. A local regression
reproduced acceptance at `05750c5230f853577682c57b4c7213913cfaaa42`; the
experimental fix now enforces object form for the batch and each replacement,
retains duplicate/unknown-field checks and rejects trailing JSON. The focused
test and full locked Rust tests passed locally. The standalone checkpoint's security
workflow failed on serde_json 1.0.140 advisories. The corrected integration
includes the dependency update and passed cross-platform CI at PR #40 head
84c2ec8c443c5b2189db1a074c44abf27fcb1ab8. This is isolated lab-protocol validation, not product or model
qualification.
See [multi-edit schema evidence](research/2026-11-28-multi-edit-v3.md).

## December 7 research milestone

The [normalized retrieval lab candidate](research/2026-11-27-retrieval-intelligence-v2.md)
reached 12/12 complete tasks in development. The
[independent confirmation](research/2026-11-28-retrieval-confirmation.md)
missed the proposed 90% gate with 38/45 complete positive tasks overall and
20/25 on Laravel. Keep the candidate in the lab. The maintainer owns
multi-edit infrastructure. The [excerpt alignment confirmation](research/2026-11-28-excerpt-confirmation.md)
found that neither new selector met the span or documentation gate.
Identifier alignment stays experimental at 25/28 spans with one
documentation regression. The [multi-region lab prototype](research/2026-11-28-multi-region-results.md)
recovered three distant-evidence tasks in development. Its
[independent confirmation](research/2026-11-28-multi-region-confirmation.md)
delivered 16/24 complete tasks and 37/45 spans. All six repeated-identifier
tasks remained incomplete. All three sweeps exceeded the 20% latency gate
against the original selector. Keep the prototype opt-in in the lab.
The [failure diagnosis](research/2026-11-28-multi-region-diagnosis.md)
separates repeated-symbol and mixed-intent window selection from the
compact-identifier ranking miss. The
[PHP declaration-pair experiment](research/2026-11-28-declaration-retrieval-results.md)
recovered all three development pairs and preserved nine controls. Using
the checked source snapshot reduced median latency in three paired
sweeps, but two still exceeded the original 20% gate. Keep both
experimental options in the retrieval lab. The
[broader PHP line-mask comparison](research/2026-11-29-shared-line-masks-results.md)
matched 648 paired outputs. Both source variants met the latency budget
on this corpus. Shared masks had inconsistent median savings, and recall
remained 20/24 tasks and 27/32 spans. Focus lab follow-up on scoped
retrieval and excerpt boundaries. The
[scoped PHP and boundary confirmation](research/2026-11-29-php-scoped-retrieval-results.md)
completed 24/24 focused synthetic tasks and 32/32 spans with 8.9â€“10.3%
median overhead. A replay on the earlier broader corpus recovered two
of four misses. Keep both flags in the lab pending structurally more
independent confirmation. The
[namespace lookup lab](research/2026-11-29-php-namespace-results.md)
identified the expected owners or ambiguity on all 11 positive tasks.
It keeps unsupported aliases and inherited methods unresolved. Its
results are explicitly scoped to the checked ranked files. The
[exact-owner ranking experiment](research/2026-11-29-php-owner-ranking-results.md)
recovered all 12 targeted confirmation tasks and 13 spans previously
buried by lexical distractors. It met the 20% timing limit on the
synthetic inventories and remains opt-in. The
[upstream ranking comparison](research/2026-11-29-php-upstream-ranking-results.md)
found identical namespace payloads with and without the boost. Both
completed 23/30 tasks. The
[byte-budget replay](research/2026-11-30-php-method-bytes-results.md)
recovered all six methods omitted by the 16-line cutoff and reached
29/30 tasks in all three sweeps. Illuminate Collections exceeded the
per-project latency limit in every sweep. Keep the byte-budget arm
opt-in and require a new independent corpus for promotion. The
[latency diagnosis](research/2026-12-01-php-latency-diagnosis.md)
identified additional aligned excerpt computation and PHP window
selection. Sharing line masks preserved 90/90 payloads and still
missed the Collections latency limit in all three sweeps. The
[line scoring experiment](research/2026-12-01-php-line-score-results.md)
reduced isolated scoring time while preserving 90/90 replay payloads.
Collections still exceeded the 20% project limit in all three runs.
The optimization remains an experiment. The
[fresh upstream PHP confirmation](research/2026-12-01-php-fresh-confirmation-results.md)
completed 14/24 tasks and delivered 20/24 spans. Timing passed all four
project gates. A single inline strict-types header diagnostic recovered
seven exact methods and remained below 22/24. Keep the byte-budget
option experimental. The
[guarded scanner and ranking experiment](research/2026-12-01-php-lexer-confirmation-results.md)
completed 22/24 development tasks and 10/20 on the fresh corpus.
Its conservative grammar lost one previously covered span. Two Brick Math
sweeps exceeded the latency limit. The
[syntax ablations](research/2026-12-01-php-syntax-ablation.md)
recovered seven exact tasks and the lost SMTP span. The combined
prototype reached 17/20 tasks and still missed the Brick Math
latency limit. The
[multiline prototype](research/2026-12-01-php-multiline-replay.md)
reached 18/20 tasks and spans on the replay. Brick Math still missed
the latency limit with and without owner ranking. A
[stage profile and scoring filter](research/2026-12-01-brick-scoring.md)
preserved all outputs and met the latency limit in two of three
sweeps. The
[combined scoring and mask candidate](research/2026-12-01-php-mask-confirmation-results.md)
passed 18/20 tasks and spans on four fresh repositories across
three sweeps. Worst project overhead was 7.27%. The result
qualified the disposable experiment for review. The
[opt-in PHP v2 lab build](research/2026-12-01-php-v2-integration.md)
matched all 60 archived payloads and passed the four-repository
gate. The
[specialized build and literal prefilter](research/2026-12-01-php-v2-specialization.md)
preserved all payloads and passed three paired Brick Math sweeps.
The prior build also passed in that series, so the performance
improvement remains inconclusive. The
[bounded signature replay](research/2026-12-01-php-v2-full-score.md)
reached 20/20 tasks and spans in all three pinned four-repository
sweeps. All project medians stayed within the latency cap. The
cases used to diagnose the fixes remain regression data.
Review the
[memory and runtime reuse plan](research/2026-11-28-inference-memory-review-plan.md)
before live inference. Semantic qualification still requires a separately
approved isolated evaluator.

| Workstream | Snapshot and next action |
| --- | --- |
| Native 0.1 | Main `ce28337552933a671a95d1ad30baa07cfe7cc2b7`; the product remains read-only and clean-host acceptance is open. |
| Patch lab [#18](https://github.com/MrPunyapal/TinyBuilder/pull/18) | Merged through ancestry at `3f78a2971e4acbe58bfdb44055fe4e22b2f3dfb4`. |
| Coding research [#20](https://github.com/MrPunyapal/TinyBuilder/pull/20) | Closed as superseded. Its evidence remains available through the original PR and the integrated lab. |
| Deep Research [#21](https://github.com/MrPunyapal/TinyBuilder/pull/21) | Merged at `4be34b7f737e29c1436fcb269dfd10295457740d`. |
| Agent onboarding [#22](https://github.com/MrPunyapal/TinyBuilder/pull/22) | Merged into main at `9d4343141bab4d710f7d16450105673c994d5c51`. Guidance CI passed. ChatGPT project settings and fresh local Codex automatic skill discovery remain unverified. |
| Integrated lab [#23](https://github.com/MrPunyapal/TinyBuilder/pull/23) | Merged at `ce28337552933a671a95d1ad30baa07cfe7cc2b7`. All seven workflows passed at the reviewed head `e1e68ae894e322641bb431de81c236081d8920cb`. Guest qualification remains open. |
| Model specialization [#24](https://github.com/MrPunyapal/TinyBuilder/pull/24) | Merged at `ff05f4ef232ebe161f69cbc8cf5dbe49b703fafd`; candidate dossiers only, no model downloads or training. Historical VM recommendation superseded on the personal Windows host. |
| Retrieval integration [#26](https://github.com/MrPunyapal/TinyBuilder/pull/26) | Opt-in lab integration. See the linked PR for merge status and the research notes for development and frozen confirmation results. |

## Evidence to read first

- [Release requirements](RELEASE_0_1.md), [clean-machine acceptance](CLEAN_MACHINE_ACCEPTANCE.md)
  and [release audit](research/2026-11-26-release-audit.md). Windows developer
  host 10/10 read gate is not clean-machine qualification.
- Exact-main CI: [native packages](https://github.com/MrPunyapal/TinyBuilder/actions/runs/45889820700),
  [candidate security evidence](https://github.com/MrPunyapal/TinyBuilder/actions/runs/45889820607),
  [native deterministic checks](https://github.com/MrPunyapal/TinyBuilder/actions/runs/45889820617),
  [Python checks](https://github.com/MrPunyapal/TinyBuilder/actions/runs/45889820603),
  [agent guidance checks](https://github.com/MrPunyapal/TinyBuilder/actions/runs/45889820615).
  All five succeeded. The package workflow lists non-expired Windows x64,
  Apple Silicon macOS and Linux x64 candidate artifacts; the maintainer did
  not download or inspect their inner archives. Use trusted artifact.json,
  inner archive SHA-256 and exact commit for offline acceptance; an outer
  Actions artifact digest is not the inner archive digest. No live model or
  clean-machine run was performed during this remote review.
- [Research vision at #20 snapshot](https://github.com/MrPunyapal/TinyBuilder/blob/c536508bdb1345b380ac2c88e01640120e70d25e/docs/VISION.md).
- [Coding v1 decisions at #21 snapshot](https://github.com/MrPunyapal/TinyBuilder/blob/7363b2dbd86d7fb7c6a5bc88820f83c836125f10/docs/research/2026-11-27-coding-v1-decisions.md),
  [research summary](https://github.com/MrPunyapal/TinyBuilder/blob/7363b2dbd86d7fb7c6a5bc88820f83c836125f10/docs/research/2026-11-27-research-summary.md)
  and [proposed roadmap](https://github.com/MrPunyapal/TinyBuilder/blob/7363b2dbd86d7fb7c6a5bc88820f83c836125f10/docs/research/2026-11-27-implementation-roadmap.md).
  These are pending repository review; consult newer reviewed versions if available.
- [Cross-file validation report](https://github.com/MrPunyapal/TinyBuilder/blob/c536508bdb1345b380ac2c88e01640120e70d25e/docs/research/2026-11-27-cross-file-validation.md):
  repository-reported 1.5B 0/6, research 3B 5/6; one-line repairs using multiple
  source files, not general multi-file editing. Replacement matching and
  irrelevant retrieved context are the leading diagnosed bottlenecks.
- [Coding Intelligence v1 matched experiment](https://github.com/MrPunyapal/TinyBuilder/blob/8dec0b35f73560820fd709014ddef5064386b56c/docs/research/2026-11-27-coding-v1-experiment.md):
  30 repository-reported trials, 3B exact-text 3/3, both models' model-selected
  line repairs 0/3 with supplied evidence, one operator-selected repair per
  model. Both retrieval strategies used the failing line protocol; selective
  lexical retrieval retained required files in all 12 retrieval trials and
  reduced observed median prompt tokens about 87%, not an established repair
  gain. Keep exact text as lab baseline; test retrieval under it separately.
  Incomplete responses lack usage/finish details; do not infer stop reason.
  [Corpus control evidence](https://github.com/MrPunyapal/TinyBuilder/blob/8dec0b35f73560820fd709014ddef5064386b56c/benchmarks/results/2026-11-27-coding-v1-corpus.json):
  12 tasks across three original applications with separate Git histories
  sharing a Laravel skeleton; seeded/wrong repairs fail and references pass.
  This is oracle validation, not model qualification or a private holdout.
  Broader contained model evaluation remains open; see subsequent private controls below.
  [Integrated branch Python CI](https://github.com/MrPunyapal/TinyBuilder/actions/runs/45890427075).

- [Exact-text retrieval ablation](https://github.com/MrPunyapal/TinyBuilder/blob/560e2ce7f04fb04fce288566cda5444a00232826/docs/research/2026-11-27-exact-retrieval-ablation.md):
  12 trials, required-file recall 12/12; 3B 3/3 per arm, 1.5B 0/3 per arm;
  median prompts 1,818 to 258. Narrow development fixtures only.
- [Source-ID comparison](https://github.com/MrPunyapal/TinyBuilder/blob/560e2ce7f04fb04fce288566cda5444a00232826/docs/research/2026-11-27-source-id-comparison.md):
  18 trials; source ID 0/3 each, all six PHP lint rejections; exact text 3/3
  for 3B, 0/3 for 1.5B. The initial blocked run is retained. Do not promote
  source IDs or repeat the same smoke ablation by default.
- [Adversarial corpus controls](https://github.com/MrPunyapal/TinyBuilder/blob/560e2ce7f04fb04fce288566cda5444a00232826/docs/research/2026-11-27-corpus-adversarial-controls.md):
  12 public and two private trusted-control tasks passed; no private live
  model score. [Contained evaluator](https://github.com/MrPunyapal/TinyBuilder/blob/4559cec5f62590ebccd440885ec2b998462dbde8/docs/research/2026-11-27-contained-php-evaluator.md):
  model-free infrastructure only, live guest unqualified, blocked probes
  now reported conservatively; candidate/infrastructure exit attribution open.
- [Phase 2 roadmap and maintainer decision](https://github.com/MrPunyapal/TinyBuilder/blob/74aba166d1ad38d87621b518638180fdfe85ae44/docs/research/2026-11-27-model-specialization-roadmap.md):
  conditional MiniCPM5-2B, Qwen3.5-2B and Granite 4.2-3B dossiers; Qwen3.5-4B
  only if justified. No measured ranking or local QLoRA feasibility.
- [Exact-main rehearsal](https://github.com/MrPunyapal/TinyBuilder/blob/560e2ce7f04fb04fce288566cda5444a00232826/docs/research/2026-11-27-exact-main-release-rehearsal.md):
  local agent reports three verified inner archives and Windows 10/10 genuine
  reads on an elevated development PC. Clean-host gates remain open.

## December 7 handoff

Recheck exact-head CI. The integrated lab retains the original proposal paths,
historical evidence and controls. Legacy generated-code execution is disabled.
All twelve public corpus tasks have bridge source (87 reference observations):
eight dependency-free and four real Laravel-dependent. Exact-lock and capability
preflight is required for the latter. Trusted control CI must pass; live guest
and private bridges remain separate gates. A separate real-HTTP route
validation bridge adds nine probes without changing the original PHPUnit
oracle; its trusted CI must pass. The public source-only campaign prepares
isolated model-facing source roots. The separate measurement runner makes
review-only model calls and records scope-only proposal readiness.
Continue retrieval-only measurement on additional public fixtures before
promoting a strategy. Keep proposal readiness separate from correctness.
Do not provision or modify the owner's personal Windows host; live guest
qualification remains blocked. Ordinary CI is not an isolation approval.
Do not execute arbitrary generated PHP on the ordinary host or transfer
private data without approval. Freeze development evaluation before private
confirmation; retain exact text plus selective lexical retrieval. Do not
repeat the completed smoke campaigns, download weights or train without
evidence and approval. Keep native clean-host qualification separate.

See [Agent guide](AGENT_GUIDE.md) for stable mission and authority boundaries,
and [knowledge-maintenance](../.agents/skills/tinybuilder-knowledge-maintenance/SKILL.md)
for how to keep this snapshot useful without accumulating stale duplicates.
