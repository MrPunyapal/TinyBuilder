# Windows runtime smoke driver, 2026-12-14

**Live execution blocked.** Keep the standalone preview on hold. The only executable
verified here is an unarmed Rust example. It exercised a synthetic peer. No GGUF was
opened, hashed, loaded or downloaded. No runtime was launched or staged.

## Resume ledger

| Task | State | Evidence and next gate |
| --- | --- | --- |
| 1 | Reviewed | All ten files at `cd4c753fe9bc7befddf06075543b07d9fa2ab76d`. [Findings and prior failures](2026-12-14-runtime-contract.md#independent-review-of-cd4c753fe9bc7befddf06075543b07d9fa2ab76d). |
| 2 | Corrected | [Draft 46](https://github.com/MrPunyapal/TinyBuilder/pull/46) frozen at `87701b1004f2b4e7cd0300352120683dbb8b303b`, 23 local controls and nine successful workflow runs. |
| 3 | Tested | [contract.rs](../../rust/examples/smoke/contract.rs) 19-97 rejects duplicate keys recursively, malformed JSON, positional shapes and trailing data. |
| 4 | Tested | Same file 114-201 and tests 215 onward enforce completion identity, one assistant choice and closed metadata. |
| 5 | Tested with simulated counts | [wire.rs](../../rust/examples/smoke/wire.rs) 225-303 reconciles the rendered prompt, token IDs, count and usage. Independent real tokenizer evidence pending. |
| 6 | Tested | [policy.rs](../../rust/examples/smoke/policy.rs) 13-27 and [wire.rs](../../rust/examples/smoke/wire.rs) 88-224 enforce monotonic budgets. Exact boundary and later are failures. |
| 7 | Tested on fixtures | [Driver](../../rust/examples/runtime_smoke.rs) 160-250 and 301 onward. Cancellation before sending, on a stalled partial response, during decoding and during cleanup. |
| 8 | Tested | [windows.rs](../../rust/examples/smoke/windows.rs) 199-289 reports exit, forced termination, Job members, listener release, handle close and deadline. Uncertainty rejects the result. |
| 9 | Tested on Windows x64 | Same file 79-197 checks creation time, membership and sampled memory and CPU. No hard memory limit. |
| 10 | Implemented | One Windows example. [Fixture](../../rust/examples/smoke/fixture.rs) verifies the ordered probes and one fixed request. Live path unarmed. |
| 11 | Blocked | [Preflight](../../rust/examples/smoke/identity.rs) 30-209 requires binary and file identities. See advisory and availability review below. |
| 12 | Verification | Exact head, local counts and CI links travel with the [stacked draft](https://github.com/MrPunyapal/TinyBuilder/pulls?q=is%3Apr+head%3Acodex%2Fruntime-smoke). No merge. |

Main `d509cc202b163d0cee3ded35c600c08865c65733`. This branch stacks on corrected
draft 46. Changes to the supported client are limited to extracting the existing
Windows module for shared use. [The runner](../../benchmarks/runtime_contract.py)
reconstructs the old module and compares it to the reviewed Git source. It rejects
unrelated paths and checks preserved archives. The product parser, startup policy,
command surface, release oracle, dependencies and frozen Phase 5 results are unchanged.
Strong direct inspection remains the baseline.

## Repeatable verification

Use a clean full-history checkout with cached locked dependencies. Use a fresh ignored
directory per run. The full suite includes the focused controls. Use the same suite
selector when validating. The report records platform, commits and test outcomes.
It cannot authenticate the host. Keep raw logs local.

```text
python -m benchmarks.runtime_contract build/phase2-full --full
python -m benchmarks.runtime_contract build/phase2-full --full --validate
cargo build --manifest-path rust/Cargo.toml --locked --offline --release --example runtime_smoke
rust\target\release\examples\runtime_smoke.exe --fixture ok
```

Source `685bb81c05560bd251be81b612849525a3b31949`. Windows x64 MSVC, rustc and
Cargo 1.96.1. Cargo.lock SHA-256 `8c40cfd33be3904f3f7e47482af04ab7f85b8e2d5000b9a42aa9298bbd7c5215`.
Local unarmed release example, 606,208 bytes, SHA-256
`67509c5468165446ce787e8365579f75b0d0c602eb60c2263e4cf71665b21b5d`.
This build cannot be armed at runtime. A future bound build has a different identity.

### Windows rehearsal

Nine example tests passed including the helper. The first matrix run expected two processes
and saw three. A diagnostic rerun identified a Job-owned Windows console host. We now count
every member and verify exactly one outside monitor. No process was excluded to reduce totals.

| Fixture argument | Expected and observed | Wall ms | Cleanup ms | Samples |
| --- | --- | ---: | ---: | ---: |
| ok | Complete | 305 | 11 | 4 |
| before | Cancelled | 94 | 11 | 1 |
| blocked | Cancelled | 429 | 11 | 3 |
| parse | Cancelled | 283 | 11 | 2 |
| cleanup | Cancelled | 311 | 11 | 4 |
| timeout | Deadline | 686 | 12 | 6 |
| mismatch | Token mismatch before generation | 305 | 12 | 2 |

All seven release example runs observed forced owner termination, zero remaining Job members,
child exit, listener release, handle closure and worker completion. Only `ok` exited zero.
That case sent 170 request bytes and sampled a peak combined working set of 19,668,992 bytes.
The token numbers and server timings are synthetic. No inference speed or model RAM can be
inferred. Separately, a normal exit test checked an unrelated listener without terminating it.
The recorded times describe one machine and run. The test process is neither a sandbox nor
proof of llama.cpp cancellation.

## Pinned protocol and limits

[b12359](https://github.com/ggml-org/llama.cpp/releases/tag/b12359) resolves to
`b1b770d90d94cad9e9ea5b993bdbc383a522fb28`. See the
[chat serializer](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-task.cpp#L357-L451),
[ID and timing fields](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-common.cpp#L145-L189)
and [timing formulas](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-common.h#L466-L504).
This is a deliberately narrow subset. It requires timings even though the server can omit
them. Reject verbose metadata, probabilistic output fields, speculative counters, chunked
or compressed bodies, streams, duplicate headers and unknown completion fields.

- Require a positive creation time, `chat.completion`, `chatcmpl-` followed by 32 ASCII
  alphanumerics, exact fresh alias, exact approved build fingerprint, index zero, role
  assistant, finish stop and only the two characters `OK`. No tool calls or reasoning keys.
  The server creates the ID. It is not a client nonce. Use a fresh owned connection and
  verify the server-side tuple before each credential. No connection reuse or redirects.
- Require exact positive integer prompt and completion counts and their sum. Reject cache
  reuse on this fresh run. `prompt_tokens_details.cached_tokens` and `timings.cache_n`
  must both equal zero. Reconcile prompt and prediction counts with timings. Validate
  rates using generation steps equal to completion count minus one. Only derived timing
  floats allow rounding tolerance. There is no token tolerance.
- For the fixed request, independently render the approved Jinja template with generation
  suffix and tokenize with the pinned vocabulary, merges and special IDs before approving.
  Record the UTF-8 template and rendered prompt hashes and ordered IDs privately. Check
  [properties](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-context.cpp#L5697-L5734),
  [template and tokenizer](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-context.cpp#L6439-L6504)
  using `add_special=true` and `parse_special=true`, then
  [input token count](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server-context.cpp#L7280-L7299).
  Reject any difference before inference. The tokenizer hash is an approval declaration
  tied to the whole GGUF digest. This driver does not independently parse GGUF metadata.
- Each connection is IPv4 loopback, HTTP/1.1, identity JSON, explicit length and EOF.
  Health, two denial checks, authenticated properties and model list precede token checks.
  Maximum headers 32 KiB, body 2 MiB, auxiliary request 4 KiB, completion request 256 bytes.
  The only retry is readiness. Each CPU session starts fresh.
- Startup 180 s, probes for token reconciliation 5 s, completion 120 s, cleanup 5 s,
  total 310 s from spawn. File verification precedes that budget. Connect and established
  tuple checks each have at most 2 s. Monotonic checks guard I/O, decoded output and
  supervisor acceptance. The fixture uses a 20 s outer deadline and a 400 ms timeout
  scenario. Reject late success even when content matches. A system call can return late.
  The checks cannot guarantee OS scheduling latency.
- The owner supervises the transport thread and samples on a 100 ms wait plus collection
  time. Ctrl+C or Ctrl+Break sets cancellation. A stalled peer test signals the supervisor
  after a partial response. The owner terminates only its Job, including on timeout.
  Incomplete cleanup invalidates output. Stop at 4 GiB combined working set or below 2 GiB
  available physical memory, on missing telemetry or on inconsistent membership. The
  32-member query fails closed on truncation. Track process creation identities and CPU
  deltas in 100 ns units, peak sampled working set and private bytes per process and
  simultaneous sums including the driver. Sequential sampling can miss spikes and count
  shared pages twice. First-token latency is null for this non-streaming protocol.

## Prerequisites and advisory review

Use the [original record](2026-12-14-runtime-smoke.md) for model comparison, the three
binary hashes and subsequent gates. The new invocation below replaces the proposed
`Runtime::start_bounded` call. The existing product path cannot expose raw JSON to the
strict decoder and has no owner cancellation result. This example calls the same Windows
ownership primitives, signs no binaries and does not alter the product transport.

- The authorized cache had only `download.part`, 33,542,369 bytes. No complete approved
  model path was confirmed. No weight digest was computed. Require the exact
  [publisher file](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/tree/f86cb2c1fa58255f8052cc32aeede1b7482d4361)
  and [Apache-2.0 terms](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/blob/f86cb2c1fa58255f8052cc32aeede1b7482d4361/LICENSE).
  Local provenance, NOTICE review and tokenizer reconciliation remain pending.
- Windows CPU archive, server executable and implementation DLL digests matched the original
  record. Reconstructing the expected manifest in memory using the existing selection rule,
  22 libraries, one executable and four notices gave the historical digest below.
  The loose directory has 28 extra entries and no runtime manifest. It is ineligible.
  No installation, packaging or extraction was performed.
- The [upstream advisory index](https://github.com/ggml-org/llama.cpp/security/advisories)
  is only one source. The pin contains the changes linked by
  [server PR 32133](https://github.com/ggml-org/llama.cpp/pull/32133) and
  [GGUF PR 31336](https://github.com/ggml-org/llama.cpp/pull/31336).
  A separate [NVD search](https://services.nvd.nist.gov/rest/json/cves/2.0?keywordSearch=llama.cpp)
  found affected ranges including b12359 for
  [grammar handling](https://nvd.nist.gov/vuln/detail/CVE-2026-137057),
  [HRM text](https://nvd.nist.gov/vuln/detail/CVE-2026-133710) and
  [RPC](https://nvd.nist.gov/vuln/detail/CVE-2026-137567).
  Git ancestry places their fixes `46eb1742`, `50518b64` and `03813c56` after the pin.
  This request selects Qwen2, no explicit grammar and no RPC. That does not establish
  unreachability. Require independent advisory disposition before approval. Any new runtime
  requires its own reviewed pin and contract. Do not substitute one automatically.

## Conditional owner packet

**Do not approve this template yet.** Null means unknown or unapproved. Complete the 21
fields locally, using exact absolute fixed-drive paths on an already isolated Windows 11
x64 i7-12700H host with approximately 15.6 GiB RAM. No host changes. File locks deny
normal concurrent write and delete access. Require trusted directories and loader search
paths throughout. Handle locks alone do not eliminate ancestor replacement risks.

```json
{
  "platform": "windows-x64",
  "source": "685bb81c05560bd251be81b612849525a3b31949",
  "offline_verified": false,
  "advisories_reviewed": false,
  "license_reviewed": false,
  "license": "Apache-2.0",
  "model": "Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF",
  "model_revision": "f86cb2c1fa58255f8052cc32aeede1b7482d4361",
  "model_sha256": "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
  "model_bytes": 1117320768,
  "quantization": "Q4_K_M",
  "runtime": "b12359",
  "runtime_source": "b1b770d90d94cad9e9ea5b993bdbc383a522fb28",
  "manifest_sha256": "14e4d644a3ea6a082171bbe707bb705e3bfee1e01988943741a880fa89242693",
  "runtime_root": null,
  "model_path": null,
  "build_info": null,
  "template_sha256": null,
  "prompt_sha256": null,
  "tokenizer_sha256": null,
  "prompt_ids": null
}
```

For a separate approved build, bind the reviewed source, exact private record bytes and
manifest at compile time via `TINYBUILDER_SMOKE_SOURCE`, `TINYBUILDER_SMOKE_RECORD_SHA256`
and `TINYBUILDER_RUNTIME_MANIFEST_SHA256`. Record the new executable SHA-256 separately
and review the build and dependencies. This avoids embedding a digest of a binary inside
itself. Approval is external to this program. Never accept a self-declared checksum as
owner consent. No live build or completed private record exists here.

Only after sign-off, the invocation is `runtime_smoke.exe --approved <private-record-path> <approved-driver-sha256>`.
The driver sets a fresh environment-only API key. It adds `--parallel 1` because
[automatic mode selects four slots](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/tools/server/server.cpp#L129-L133).
It verifies one slot and a 4,096-token effective context. The exact supervised child and
sole generation body are shown below. Never invoke the child separately.

```text
llama-server.exe --model <verified-path> --host 127.0.0.1 --port <ephemeral> --alias <fresh-alias> --device none --n-gpu-layers 0 --offline --no-agent --no-webui-mcp-proxy --no-webui --no-slots --jinja --log-disable --ctx-size 4096 --parallel 1
```

```json
{"max_tokens":16,"messages":[{"content":"Reply with exactly OK.","role":"user"}],"model":"<fresh-alias>","seed":1,"stream":false,"temperature":0.0}
```

> I approve one Windows x64 CPU attempt for private record SHA-256 [record] and
> bound driver SHA-256 [driver] at the reviewed source, after independent security
> disposition. Use only the named existing Qwen 1.5B Q4_K_M and b12359 inventory.
> Enforce this packet's limits, one synthetic non-streaming completion and verified
> cleanup. Stop on any uncertainty. No downloads, external network, tools, retries
> of generation, candidate execution, configuration changes or further campaigns.

Keep the sanitized local identity, timing, usage, sample and cleanup report. No smoke
outcome grants release approval. First resolve the advisory and artifact blockers.
Then require the unchanged genuine-read gate, clean-machine evidence, independent
review and a separate matched reasoning evaluation.
