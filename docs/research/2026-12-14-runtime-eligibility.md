# Runtime eligibility ledger, 14 December 2026

**Hold live approval and integration.** Continue the [Phase 2 ledger and 21-field packet](2026-12-14-runtime-phase2.md#conditional-owner-packet).
Leave b12359 in the repository for model-free evidence. Prefer b12658 as the minimum
replacement to evaluate for these three advisories. An upstream fix does not qualify
a binary. The driver still requires b12359.

## Review reconciliation

The [maintainer handoff](https://chatgpt.com/c/6b0972f4-24cc-83ee-9465-d17ae5c4355b)
marked external review pending. Neither draft had reviewer findings or threads.
The separate review could not be located in the available active or archived chats.
The following is a fresh scoped source review of draft 47. Reconcile any later
external findings separately. Local correction commit `e19e18f3bf7a1c878a069aaf3a3befc484aa5d4e`.

| Boundary | Disposition and regression evidence |
| --- | --- |
| Strict response | Retained recursive duplicate rejection, object and exact completion shape, alias/build, cold usage and independent count checks. A tiny positive duration could overflow the derived rate, allowing infinity on both sides of the tolerance comparison. [Require a finite expectation](../../rust/examples/smoke/contract.rs). |
| Launch | [Approval](../../rust/examples/smoke/identity.rs) checks the compile-time record digest before any driver, record or model I/O. The unarmed test calls this function with a nonexistent record and observes `unarmed build`. Only success can pass pins to the [driver](../../rust/examples/runtime_smoke.rs). Fixture launches use the current executable. The source binding compares a build-provided string with the record. Independent build provenance and external driver approval remain essential. |
| Cancellation and telemetry | Recheck after suspended sampling before resume. The before case now verifies no resume. A missing measurement during worker startup now signals the reader, joins it and retains the resource stop. The trusted matrix also checks partial response, parse, cleanup, timeout, mismatch and success. Cancellation is cooperative. An OS call may race a signal, so post-resume and final gates still apply. |
| Ownership and cleanup | Same suspended attach and Job handle, no PID-based kill. On attach failure keep the child suspended and reject. [Cleanup](../../rust/examples/smoke/windows.rs) previously treated an unreadable initial Job list as nonempty and could later certify success. Retain the initial result, terminate only the owned Job on uncertainty and [reject](../../rust/examples/smoke/policy.rs) missing initial evidence or an unexplained exit. Require zero members, exit, listener release, close, join and deadline. Sampling can miss peaks. |
| Local controls | Changing only the suite label could turn the focused record into a structurally valid full record. [Schema 4](../../benchmarks/runtime_contract.py) binds the two or seven required log digests and rechecks local files. [Tests](../../tests/test_runtime_contract.py) cover relabeling, modification and missing logs. Preserve schema 3 at its original commit. Neither format authenticates the operator or prevents coordinated replacement of evidence. |

## Advisory disposition

VulnCheck CNA ranges use inclusive lower and exclusive upper bounds. Compare each
linked fix as base against [b12359](https://github.com/ggml-org/llama.cpp/releases/tag/b12359)
`b1b770d90d94cad9e9ea5b993bdbc383a522fb28` and
[b12658](https://github.com/ggml-org/llama.cpp/releases/tag/b12658)
`03813c56e47f6cd7a9b9bc2ad8edcebed88ce342` via GitHub compare.
The old tip is an ancestor of all three fixes. Each fix is the merge base with
the proposed tip, or the tip itself. No inference from build numbers alone.

| CNA record and affected builds | Fix and ancestry, old then proposed tip relative to fix | Exposure under the fixed operation |
| --- | --- | --- |
| [CVE-2026-137057](https://cveawg.mitre.org/api/cve/CVE-2026-137057) b7118 to before b12604 | [46eb1742db6d2caec1bfa848c5702b1bdcc815e5](https://github.com/ggml-org/llama.cpp/commit/46eb1742db6d2caec1bfa848c5702b1bdcc815e5) bounds grammar sequence arithmetic. Behind 245, ahead 54. | Parser underflow. The single plain chat body requests no grammar, schema, response format or tools. [Request conversion](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-common.cpp#L1423-L1630) can also receive [template-generated constraints](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/common/chat.cpp#L1899-L1939). [Sampling](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/common/sampling.cpp#L216-L278) depends on the resulting grammar. Direct path unlikely. Effective template, implicit grammar and exclusive access remain unverified. |
| [CVE-2026-133710](https://cveawg.mitre.org/api/cve/CVE-2026-133710) b11003 to before b12556 | [50518b64c6f2191a116d2760042f106c4b3387d7](https://github.com/ggml-org/llama.cpp/commit/50518b64c6f2191a116d2760042f106c4b3387d7) corrects HRM Text cache sizing. Behind 197, ahead 102. | Heap write risk during loading, before request checks. [Loader dispatch](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/src/llama-model.cpp#L339-L412) uses metadata. [Qwen2 and HRM Text are distinct](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/src/llama-arch.cpp#L34-L150). Low exposure conditional on exact verified Qwen2 metadata and immutable single-file loading with no alternate model. File incomplete. |
| [CVE-2026-137567](https://cveawg.mitre.org/api/cve/CVE-2026-137567) b11450 to before b12658 | [03813c56e47f6cd7a9b9bc2ad8edcebed88ce342](https://github.com/ggml-org/llama.cpp/commit/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342) validates RPC tensor requests. Behind 299, identical. | RPC server copy-tensor out-of-bounds write. The [Windows release workflow](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/.github/workflows/release.yml#L38) enables RPC and dynamic backends. [Registry](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/ggml/src/ggml-backend-reg.cpp#L585) can load the locally present, selected RPC DLL. [Client endpoints](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/common/arg.cpp#L2643-L2652) differ from the [dedicated RPC listener](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/rpc/rpc-server.cpp#L197-L250). Only HTTP server startup is expected. The standalone RPC program is excluded. Loaded modules and all listeners are unproven. The designated HTTP port check alone cannot exclude RPC. |

Keeping b12359 saves contract and inventory work but leaves three known affected
paths and conditional assumptions. A separately reviewed b12658 transition closes
all three at source. Before adopting, refresh advisories and review release provenance,
Windows build flags, loader closure, licensing, startup flags, auth, Jinja, tokenizer,
response and timing compatibility against that exact revision. Rebind and test only
the affected lab contract. Require a separate decision for any supported-product change.

## Artifact and identity checklist

Reuse the [original evidence](2026-12-14-runtime-smoke.md) and [private record template](2026-12-14-runtime-phase2.md#conditional-owner-packet).
Eleven fields have proposed values for the old experiment. Ten remain open.
Do not populate the private record from assumptions.

| Fields | Existing evidence and remaining action |
| --- | --- |
| `platform` | windows-x64. Verify the designated host separately. |
| `license`, `model`, `model_revision`, `model_sha256`, `model_bytes`, `quantization` | Publisher expectations below. Verify the complete file independently. |
| `runtime`, `runtime_source`, `manifest_sha256` | Historical b12359 values only. Replace all three together after pin review. |
| `source` | Phase 2 code `685bb81c05560bd251be81b612849525a3b31949` is historical. Freeze the final clean, reviewed source including corrections and any approved pin change. |
| `offline_verified`, `license_reviewed`, `advisories_reviewed` | Keep false pending existing isolated standard-user Windows 11 x64 i7-12700H host with about 15.6 GiB RAM, license and notice review, and security acceptance of the exact build and dependencies. No provisioning or settings changes. |
| `runtime_root`, `model_path`, `build_info` | Missing trusted absolute private fixed-drive paths and independently derived exact build string. Verify stable parents, ACLs, no links or reparse points and maintain file locks through teardown. |
| `template_sha256`, `prompt_sha256`, `tokenizer_sha256`, `prompt_ids` | Missing independent reference. Reconcile GGUF metadata against pinned publisher vocab, merges, special IDs and Jinja bytes. Record reference implementation/version and byte serialization. Hash the tokenizer material, exact template and rendered fixed user prompt with generation suffix separately. Compare ordered IDs with add_special and parse_special enabled, then count and usage. Server self-agreement alone is insufficient. |

- [Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/tree/f86cb2c1fa58255f8052cc32aeede1b7482d4361)
  `f86cb2c1fa58255f8052cc32aeede1b7482d4361`, [Apache-2.0](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/blob/f86cb2c1fa58255f8052cc32aeede1b7482d4361/LICENSE),
  `qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`, 1,117,320,768 bytes, SHA-256
  `cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046`.
  Existing 33,542,369-byte partial remains ineligible and unhashed.
- Historical Windows CPU archive b12359, 25,097,509 bytes, SHA-256
  `837c1655e87df3b66989f4be33a792a1399c785bf259038dc75c900096683e69` previously verified.
  Loose directory has 28 extras and no manifest. Expected manifest
  `14e4d644a3ea6a082171bbe707bb705e3bfee1e01988943741a880fa89242693`
  was reconstructed in memory. See [server and implementation identities](../../rust/examples/smoke/identity.rs).
- Proposed `llama-b12658-bin-win-cpu-x64.zip`, 25,100,249 bytes, SHA-256
  `4d4d84a55dc6cf47ae22b3ff8b933b2f889e98452977924cf17dc409b620b6a8`
  from [release metadata](https://api.github.com/repos/ggml-org/llama.cpp/releases/tags/b12658).
  Missing verified archive, clean private inventory and new exact manifest. Never transfer old digests.
- For the chosen build require every path, byte count and digest. The old [allowlist](../../acceptance/package_native.py#L42-L47)
  selected one server, four notices and 22 DLLs including implementation, common,
  llama, mtmd, OpenMP, ggml, base, RPC and 14 CPU variants. Reconcile static imports,
  delay loads, backend selection, OS and CRT dependencies, trusted SystemRoot,
  System32, working directory and DLL search locations. Resolve unexpected loads
  before approval. Static evidence cannot attest actual loaded paths.
- Missing owner-approved driver. Record compiler, lockfile, build environment,
  clean source, compile-time source/record/manifest bindings and resulting external
  executable digest separately. The prior unarmed binary and a caller-supplied hash confer no consent.

## Integration checkpoint

Main `d509cc202b163d0cee3ded35c600c08865c65733` is an ancestor of
[draft 46](https://github.com/MrPunyapal/TinyBuilder/pull/46) `87701b1004f2b4e7cd0300352120683dbb8b303b`,
itself an ancestor of [draft 47](https://github.com/MrPunyapal/TinyBuilder/pull/47)
`8c47f068ec9353b7d9ed0e7f34fccddb4b52c0f1`. Original CI 9/9 and 8/8 includes
one push run each. Phase 2 full report SHA-256
`36c1afae6026abd1fa6d28a0473236e11f125ab4ec923d69ad96d851f076e889`
validated at draft 47. Preserved matched reports remain byte-identical
`864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c`,
330 trials, no semantic observations. No historical replay.

Draft 46 factors the same 180-second readiness deadline and adds test modules.
Draft 47 extracts unchanged Windows code, mechanically reconstructed by preflight.
The lab stays outside the CLI. [Native packaging](../../acceptance/package_native.py#L218-L221)
copies the named product binary. No release recipe, oracle, dependencies or supported
parser changes. Direct inspection remains the baseline.

Keep both drafts untouched. After owner approval, submit one combined main-targeted
draft preserving ancestry, refresh the base and verify the exact head and merge result.
Require all eight PR workflows on that candidate.

- Agent guidance checks / validate and Python checks / test on 3.10, 3.12 and 3.13.
- Native deterministic checks and Rust native rewrite, each on Windows 2022 x64,
  macOS 15 ARM64 and Ubuntu 24.04 x64.
- Mock transport boundary controls, Scripted runtime session controls and Historical
  and corrected evidence lanes, each historical-evidence and corrected-regression.
- [Candidate security evidence](../../.github/workflows/candidate-security.yml) /
  `cargo-advisories` on Ubuntu 24.04, including audit tests, lock audit and evidence.
  This is the additional main-only PR gate absent on draft 47. It provides no
  llama.cpp clearance. `patched-runtime` is manual. Archive filters do not match.
  A Python push run is separate. CI builds distributions, so no dispatch here.

## Next authorization packets, all pending

1. **Acquisition and staging only.** Prefer existing complete owner-supplied files.
   Otherwise request explicit permission for the exact Qwen file above and, after
   runtime selection, the single chosen CPU archive from the named publishers into
   private owner-designated empty locations. Specify any missing reference tokenizer
   files and revisions separately before acquisition. Verify sizes, hashes and notices
   before safe selective extraction of the verified archive. Inventory and inspect
   metadata offline. Stop on mismatch. No executable launch, build, provisioning,
   packaging, paid access or inference.
2. **Separate build decision.** After independent security, host and artifact review,
   approve the chosen pin and contract changes separately. Complete and review all
   21 fields privately. Authorize only a reproducible bound build, then independently
   approve its digest. No execution under that approval.
3. **Future live decision only.** Replace the historical runtime reference in the
   [conditional packet](2026-12-14-runtime-phase2.md#conditional-owner-packet) only
   with an explicitly approved pin. Name source, private record SHA-256, driver SHA-256
   and host. One CPU attempt, one slot, context 4096, one non-streaming
   `Reply with exactly OK.`, seed 1, temperature 0, reserve 16. Preserve all probes,
   strict OK and cold zero-cache accounting, 180/5/120/5 seconds within 310,
   stop at 4 GiB combined working set or below 2 GiB available. Reject missing
   telemetry, cancellation, late results or uncertain cleanup. No generation retries,
   tools, external access, candidate execution or further campaigns. A pass would leave release qualification open.
