# December 15, 2026 - independent review corrections

This ledger supersedes the [December 14 eligibility proposal](2026-12-14-runtime-eligibility.md)
for the corrected stack. Preserve earlier reports and failed controls at their
original revisions. The reviewed eight-commit tip was
`d5acd6a3c5788a99aa4f44d40141dea1c9026266`, tree `5c5ad51e28828f542007357a56b38e5fce62b391`.
The [direct inspection baseline and t16 regression](2026-12-14-runtime-contract.md)
remain in force. No release oracle or Phase 5 results changed.

## Evidence boundaries

- **Supported product** retains b12359, CLI, permissions and parser. Its only
  post-review correction is F2. Historical #46-48 reports cover their own code.
- **Experimental Windows example** uses b12658 at `03813c56e47f6cd7a9b9bc2ad8edcebed88ce342`.
  Its [identity verifier](../../rust/examples/smoke/identity.rs) binds the complete
  27-file inventory. Archive and Qwen 1.5B Q4_K_M were acquired and statically
  inspected. Model SHA-256 `cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046`,
  manifest `b5830a3d4a70624d0b6211629f810f402d51c7983a88a445c1df94d3ad74ee5c`.
  [Publisher metadata](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct/tree/2e1fd397ee46e1388853d2af2c993145b0f1098a)
  matched 151,643 base tokens, 151,387 ordered merges and 22 added IDs and
  spellings. The two tools-only braces and tool/infilling classifications do
  not affect the fixed no-tools 34-token case. Preserve the [conditional security
  assessment](https://github.com/MrPunyapal/TinyBuilder/pull/49) for that file only.
- **Model-free** fixtures demonstrate control behavior. Real runtime interoperability,
  inference and capability remain unverified. No bound build or launch authorized.

## Findings and review points

| Finding | Change and evidence | Limit |
| --- | --- | --- |
| F1 | [Cleanup](../../rust/examples/smoke/windows.rs) observes exact child status immediately before Job termination. [Policy](../../rust/examples/smoke/policy.rs) separates cleanup from execution. A previously exited child must have exited zero. A running child requires recorded membership, successful owned stop and marker `0x54425354`. [Matrix](../../rust/examples/runtime_smoke.rs) covers valid completion then exit 1 alone and with a living descendant, normal stop and cleanup after failures. Policy tests reject missing evidence. | Observation and termination are separate calls. An independent exit with the same marker inside that interval is indistinguishable. Cleanup alone cannot certify server success. |
| F2 | [Shared Windows module](../../rust/src/process_windows.rs) rejects truncated or interrupted enumeration, opens with suspend and limited query rights, checks thread owner and exact live child before resuming that handle. Both ownership_fences tests cover zero, mismatch, exit, unavailable wait and enumeration errors. | Previously the snapshot ID was trusted. Uncertainty now stops startup after suspended attach. A subsequent exit remains possible. |
| F3 | [Runner](../../benchmarks/runtime_contract.py) registers locked_fixture_inventory and both Windows ownership tests. [Regressions](../../tests/test_runtime_contract.py) cover absent rows, counts, status, tampering, summaries and relabeling. | Schema 5 checks recorded status, test summaries, rows and log hashes. Editable local evidence cannot authenticate a run. |
| F4 | [Approval](../../rust/examples/smoke/identity.rs) checks build pins then process elevation before record access. static_identity covers absent and malformed bindings, unarmed rejection, elevated and unknown token states. | A filtered token does not establish standard account membership. No network or replay proof. |
| F5 | This ledger and the release guidance separate historical and experimental evidence. | New source requires new review and record. |

## Verification procedure

Use a clean full-history checkout and cached locked dependencies. Use a fresh
ignored output directory. For focused checks omit `--full` from both commands.
Preserve all seven full or both focused logs beside the report.

`python -m benchmarks.runtime_contract build/review-15 --full`

`python -m benchmarks.runtime_contract build/review-15 --full --validate`

The runner reconstructs the historical extraction and checks the F2 module
blob separately. Full pass floors are 100 Rust, 300 Python, 30 acceptance and
six guidance tests. Report actual counts and explicit skips. Individual empty
Rust targets are allowed within the full suite. Quiet compileall may be silent.
Validate old schemas with their original checkouts only.

## Owner gates

Keep the earlier private proposal blocked. Require owner license and conditional
security acceptance, path and loader checks, fresh offline standard-user evidence
and a separately authorized build pinned to the final reviewed source and exact
private record. Cargo.lock SHA-256 in Git (LF) is
`d659f41c7a77c2af09f88b58c822f856c3a63414220e6718ca6241377373cea4`.
The Windows checkout (CRLF) is
`8c40cfd33be3904f3f7e47482af04ab7f85b8e2d5000b9a42aa9298bbd7c5215`.

Immediately before any separately approved launch independently recheck host,
isolation, account, inventory and driver. Match unexpired owner approval to exact
record and driver hashes, host, operator and one attempt ID. The sole operator
must exclusively consume the external register entry before launch. If uncertain,
stop. Failure or interruption consumes it. No automatic retries. The executable
remains technically reusable. Require separate review if procedural control is
insufficient.
