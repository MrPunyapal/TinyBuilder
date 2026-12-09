# Phase 5.3 — Does delegation save supervisor effort?

Status: design proposal for owner review. Parent Phase 5.2 fe2b40ebdfd6032d933f1ddb27fc3192ea59b7b9; Phase 5.1 ba86c8b6abf7aaf8760c3b1011fed3d674c16473. This proposal introduces no client, worker or protocol changes.

## Question and evidence

For a bounded repository question, does an evidence-backed TinyBuilder answer spare the supervising agent a search or follow-up read while preserving answer quality? The Phase 5.2 warm 24-task series used 19,911 modeled bytes for direct inspection, 41,464 for verbose delegation and 35,737 for the smallest delegated format. It also found two lexical correctness misses. These are controls and negative results to retain, not targets to tune against. Phase 5.3 changes the research question from wire compression to the work a supervisor must perform.

MCP 2025-06-18 defines structuredContent and recommends a serialized JSON text block for backward compatibility. The server sends both representations. It cannot tell which reaches the model. Codex documents schema and tool-output budgets. Claude Code documents output warnings and replacement of oversized text results with a file reference. Neither establishes exact projection for our pinned executable or a specific installed client. A displayed transcript, debug log, response wire record and actual model-request payload are distinct observations.

References: [MCP tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools), [Codex configuration](https://developers.openai.com/codex/config-reference/), [Claude Code MCP output limits](https://code.claude.com/docs/en/mcp#mcp-output-limits-and-warnings).

## Smallest experiment, after separate authorization

Use injected streams and a deterministic simulated supervisor. One fixture-only worker, the current verbose MCP envelope and no real supervising model. Freeze the following before running: source files and snapshot digest, task manifest, access scopes, development/confirmation split, gold evidence sets, answer formatter, policy, projection profiles, limits, stop rules and metric definitions. Keep gold outside worker and supervisor. Use three new public synthetic lineages, with small and medium file fanout and structurally independent symbol patterns. Reuse the Phase 5.2 suite only to check historical preservation.

Proposed confirmation set: 24 scored cases in a 2 × 3 design, four per cell. The task classes are single-site lookup, multi-file explicit references, and literal behavior or test discovery. For each class use small scope (two reasonably short files) and moderate scope (six files with decoys), within the current eight-file and 32 KiB authorized scan bounds. Keep lineages spread across both scope groups. Freeze six separate abstention controls, including incompatible scope, stale snapshot, misleading strings, ambiguous or incomplete evidence, unsupported behavior and projected evidence cut mid-result. Have an independent reviewer confirm tasks and gold before scoring. Use a separate small development set for the routing rule.

| Arm | Scripted procedure |
|---|---|
| Direct | Deterministic search over the same authorized snapshot, followed by a bounded read for each distinct candidate path needed to establish exact evidence. Add a strong comparator that can return trusted matching excerpts from a single call. |
| Delegated | One TinyBuilder inspection call. The supervisor checks each received excerpt and identity with the same verifier. If the result abstains or lacks required citations, use the direct procedure within the same total budget. Count the failed first call and all fallback work. |
| Routed | Apply the frozen policy below before the first call. Preserve final answer requirements and budgets. Report which arm was chosen, route overhead and any fallback. |

Each arm receives the same request fields, authorized paths, snapshot, deadline surrogate, answer schema and evidence limits. The supervisor stops after a complete verified answer, explicit abstention, or budget exhaustion. Gold is used only after that decision. Do not force separate reads when the direct comparator can return sufficient excerpts already. Apply the same integrity verification to both arms and charge any additional reads or digest checks. Report cold (one task per session) and warm (one setup for 24) separately, with order rotated across repetitions and paired by exact task. Performance timers cover the same start and stop events for each arm. No timings count as model reasoning effort.

## Projection profiles

Apply each profile to the same captured synthetic JSON-RPC frames. The adapter uses two purpose-made canary fields or markers in test fixtures, plus a common citation marker, so the decoder can tell which representation reached the simulated recipient. Keep the production structured/text evidence equivalent. Each profile must preserve material evidence or explicitly report incomplete evidence and abstain or recover. An intentionally divergent pair is an offline negative control that must be detected or rejected. Do not introduce a divergent result in the production adapter.

| Profile | What the simulated supervisor receives |
|---|---|
| Structured only | Canonical structured outcome once. |
| Text only | The serialized text content as received. Decode locally only where the simulated host policy explicitly permits it. |
| Both | Both representations, including any repetition. |
| Budgeted | A fixed deterministic cap. Record what was omitted, and require abstention or a charged follow-up when citations no longer verify. |
| Deferred output | A synthetic local handle that has no authority outside the fixture harness. Charge the follow-up read and count all bytes required to obtain the complete result. |

Record visible schema/description in a separate column and repeat with it included once and once per call as sensitivity bounds. Do not interpret any of the five profiles as observed Codex or Claude behavior. Marker appearance in a UI is not proof of model exposure. If an eventual client does not expose the model-request boundary through a supported diagnostic, mark that layer unknown and stop short of a projection claim.

## Metrics and decision gate

| Layer | Capture |
|---|---|
| Wire | Exact UTF-8 frame lengths for initialize, discovery, call, reply, framing and any follow-ups. |
| Host | Client-local storage/reference overhead and decoder, filter and verification time. Keep local tool-result metadata separate. |
| Simulated supervisor | Exact projected UTF-8 bytes, source excerpts, duplicated evidence, visible schema bytes, and truncation/handle flags. |
| Supervisor effort | Counts of searches, reads, verification actions, delegation calls, fallback calls and distinct files opened. Report each count and total calls. These are deterministic proxies, not measured cognition. |
| Worker effort | Source bytes and distinct files scanned, hash/verification operations, and mechanical time. Report separately from supervisor effort. |
| Correctness | Exact status and canonical evidence equality with the frozen oracle, false evidence, missing citations, correct abstention, and budget overruns. |
| Actual tokens and quality | Unavailable in this pilot. Only a separately authorized run with a pinned model and supported usage or exact request instrumentation may supply these measures. Do not infer tokens from bytes or use elapsed time to infer reasoning. |

Prespecify a positive result as zero authorization or provenance failures, all six abstentions correct, no per-task regression: every task answered correctly by the strong direct comparator must remain correct in the delegated and routed arms, and at least one median supervisor call saved against the search/read comparator on the moderate-scope eligible tasks. Compare separately against the one-call direct comparator. If both take one call, delegation needs a measurable reduction in follow-up reads or verification work to justify preferring it. Report a tie as a tie. As a secondary check, projected bytes must fall or remain equal in at least one single-representation profile without an increase in follow-up calls or weakened evidence. Publish medians, per-task outcomes, misses, routing decisions and cold/warm totals. Keep selected-task metrics alongside results for the full suite so routing cannot hide unsupported tasks. When evidence or counts are insufficient, mark the hypothesis unresolved. If direct wins, retain it as the default. These are proposed criteria to approve and freeze before execution.

## Routing policy to evaluate

Validate the owner-approved immutable snapshot and scope first. Route direct for a known single-file lookup, an unsupported task kind, an owner-approved snapshot unavailable to the worker, or a scope beyond the worker budget. A stale or unauthorized snapshot or scope is denied, with no direct fallback outside the approved boundary. A supported question with an exact identifier, bounded multi-file scope and expected result that can fit in one reply may be delegated once. An abstention or missing citation grants no additional authority. Abort on stale identity, replay or authorization errors. For ordinary evidence insufficiency, the supervisor may use one pre-budgeted direct fallback within the same approved scope. Permit no recursive delegation. Freeze the rule and eligible task set on development cases before confirmation. Eligibility depends only on request metadata and trusted scope. It cannot use gold, model answers or observed confirmation outcomes.

## Future decisions

1. Approve the offline pilot scope, frozen criteria and positive/negative stopping rules before writing or running its harness. This design may be reviewed with no config installation, runtime or new PR.
2. If the offline comparison warrants it, separately authorize one fixture-only interoperability check per pinned client version. Use an isolated profile with a reviewed executable, public fixture snapshot, explicit tool approval, no project config changes, no credentials or external services unless expressly approved, supported redacted instrumentation, and cleanup. Check initialization, discovery, a bounded result with citations, closure, and the actual observation layer. If this requires a hosted model, agree first on provider, public data, cost cap and retention.
3. Run a later supervising-model A/B only after explicit authorization for model/provider, public corpus, held-out tasks, usage capture, repeat budget and cost. Report actual model input/output usage only where supported, and separate interactive quality from the offline proxy.
4. Real TinyBuilder inference, a broker, per-client runtime scheduling, evaluator execution and release remain separate qualifications. Freeze #42 and #43 at the reviewed commits until an owner chooses an integration path.
