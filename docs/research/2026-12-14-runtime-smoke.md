# One-request proposal and model shortlist, 2026-12-14

**Decision pending. No launch authorized.** See the [control ledger](2026-12-14-runtime-contract.md).
Use the existing Windows CPU build and the 1.5B file only if each prerequisite below passes.
The historical packages and the local raw server directory are not approved launch targets.

## Ranked order for testing

The ranking prioritizes a short compatibility test. Published evaluations use different models,
templates, sampling and task budgets. They cannot establish TinyBuilder correctness or throughput.

1. **Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF, Q4_K_M.** First choice for a low-cost replay.
   [Publisher file and license](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/tree/f86cb2c1fa58255f8052cc32aeede1b7482d4361)
   at `f86cb2c1fa58255f8052cc32aeede1b7482d4361`, Apache-2.0,
   `qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`, 1,117,320,768 bytes,
   SHA-256 `cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046`.
   The [historical revision](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/tree/2ab9f8f42af02fc212effaef7c4850c885e965f4)
   gives the same LFS digest and size. Its LICENSE URL returned 404, hence the later pin.
   [1.54B, 28 layers](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct).
   The [Windows audit](2026-11-26-release-audit.md) recorded a separate 10/10 packaged read run,
   3.29 to 3.69 s readiness and about 2.44 GiB peak runtime working set.
   The [cross-file pilot](2026-11-27-cross-file-validation.md) recorded 0/6,
   median 1.86 s and peak 2.64 GiB. A cheap smoke pass would leave reasoning quality open.
2. **Qwen/Qwen2.5-Coder-3B-Instruct-GGUF, Q4_K_M.** Existing research comparator only.
   [Publisher files](https://huggingface.co/Qwen/Qwen2.5-Coder-3B-Instruct-GGUF/tree/f74adce6aa16316c625447af059dbebe4983757c)
   at `f74adce6aa16316c625447af059dbebe4983757c`, 2,104,932,800 bytes,
   `qwen2.5-coder-3b-instruct-q4_k_m.gguf`,
   SHA-256 `724fb256bec1ff062b2f65e4569e871ad2e95ab2a3989723d1769c54294730b7`.
   [3.09B, 36 layers](https://huggingface.co/Qwen/Qwen2.5-Coder-3B-Instruct).
   Review the [Qwen Research License](https://huggingface.co/Qwen/Qwen2.5-Coder-3B-Instruct-GGUF/blob/f74adce6aa16316c625447af059dbebe4983757c/LICENSE)
   and NOTICE conditions before any noncommercial research use. Exclude from public defaults.
   Historical cross-file pilot 5/6, median 7.36 s and peak 4.45 GiB.
   The current local file identity is unverified.
3. **Nanbeige/Nanbeige4.3-3B-GGUF.** Defer acquisition. [Official Q4_K_M](https://huggingface.co/Nanbeige/Nanbeige4.3-3B-GGUF/tree/fe50591c889c2beeb957f0bc39a9bec23783846f)
   at `fe50591c889c2beeb957f0bc39a9bec23783846f`, `Nanbeige4.3-3B-Q4_K_M.gguf`,
   2,793,675,360 bytes, SHA-256 `13e6af49c47760a4f05cb438ca6d0828ff351f937e9f3fd78ae87a54b23c67d8`.
   Apache-2.0 per publisher, verify conversion and notices before use.
   [Base](https://huggingface.co/Nanbeige/Nanbeige4.3-3B/tree/2840e39d4ab71e0b7fc34c9ee2b3acfcae134a12)
   reports 3B non-embedding parameters and [4,169,800,704 BF16 parameters](https://huggingface.co/api/models/Nanbeige/Nanbeige4.3-3B).
   The [configuration](https://huggingface.co/Nanbeige/Nanbeige4.3-3B/blob/2840e39d4ab71e0b7fc34c9ee2b3acfcae134a12/config.json)
   repeats 22 physical layers twice. b12359 has a [converter](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/conversion/nanbeige.py)
   and a [loop-aware graph](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/src/models/nanbeige.cpp).
   Its 44 logical layers increase KV and per-token work. The publisher's
   [GGUF guide](https://huggingface.co/Nanbeige/Nanbeige4.3-3B-GGUF/blob/fe50591c889c2beeb957f0bc39a9bec23783846f/README.md)
   names a minimum runtime version, recommends Q6_K (3.47 GiB), and describes an 8 GB tier
   for Q4_K_M with quantized KV. TinyBuilder does not select that KV setting. Version mapping,
   tensor layout, embedded Jinja, tool parser and termination on this pin remain unverified.
   The [model card](https://huggingface.co/Nanbeige/Nanbeige4.3-3B)
   reports LiveCodeBench v6 80.15 and AIME 2026 95.08. It advertises 524,288 context and
   suggests 65,536 new tokens for tool use or 131,072 for reasoning. These are ceilings,
   not observed output lengths. A later development test should first pass
   `chat_template_kwargs={"enable_thinking":false,"preserve_thinking":false}`, no tools,
   4,096 context and 128 new tokens. Count length stops as failures. Verify the rendered
   template changes before comparing with thinking enabled at the same total cap.
   XML is preferred for tool calls, JSON optional. Neither is permission to parse prose.
   b12359's reasoning budget requires compatible reasoning markers and separate validation.

Both Qwen models use the [Qwen2 architecture](https://github.com/ggml-org/llama.cpp/blob/b1b770d90d94cad9e9ea5b993bdbc383a522fb28/src/llama-arch.cpp)
and advertise 32,768 context. Their [1.5B](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct/blob/main/tokenizer_config.json)
and [3B](https://huggingface.co/Qwen/Qwen2.5-Coder-3B-Instruct/blob/main/tokenizer_config.json)
templates use ChatML boundaries and JSON within tool-call tags. Expect no separate thinking switch.
Verify the actual GGUF template and native tool conversion independently. The
[Qwen report](https://arxiv.org/html/2409.12186v3) gives Instruct HumanEval 70.7 and 84.1,
LiveCodeBench 6.1 and 10.8, respectively. Base-model GSM8K 65.8 and 75.7 is indirect reasoning
evidence only. No additional candidate resolves the current authentication, measurement or
evaluation prerequisites.

## Conditional Stage D authorization

> I authorize one local Windows x64 CPU smoke attempt under the December 14 packet.
> Use only the named existing Qwen 1.5B file and b12359 inventory. Verify the named local
> paths, approved runner and all pinned hashes first. Stop and report missing prerequisites
> without substitution. One synthetic completion, no tools, retries, external network,
> downloads, candidate execution, settings changes or further campaigns.

**Prerequisites before this approval can be exercised**

- Owner designates the exact local model and runtime paths privately. Only a partial download
  was visible in the checked TinyBuilder model cache. No complete file was confirmed there.
  Hash the named regular file once under a stable read handle, deny replacement through shutdown,
  verify byte count and publisher identity above. Reject links, reparse points and changes.
  Extract and hash tokenizer vocabulary, merges, special IDs and Jinja bytes. Reconcile them
  with the approved publisher metadata. Review license and notices before loading.
- Windows 11 x64, i7-12700H, about 15.6 GiB visible RAM, ordinary user on an already isolated
  offline host. No change to networking or security settings. Reject if isolation is unavailable.
  [b12359](https://github.com/ggml-org/llama.cpp/releases/tag/b12359)
  `b1b770d90d94cad9e9ea5b993bdbc383a522fb28`, Windows CPU x64 archive
  `837c1655e87df3b66989f4be33a792a1399c785bf259038dc75c900096683e69`.
  Local archive and loose file hashes were checked without launching or staging.
  Require `llama-server.exe` SHA-256 `38c5affb81c9a8f88f5538c7d11bc445e13bc46a2c6eda05694b8b31a8d45995`
  and `llama-server-impl.dll` `c81c23738405831cacda737e64ce8f08870d4f44beb63e3aa9515b3ad2e4286e`.
  Require the historically bound manifest `14e4d644a3ea6a082171bbe707bb705e3bfee1e01988943741a880fa89242693`
  and every named library digest. Verify loader paths, dependency inventory and current advisory
  status independently. Loose files alone fail this gate.
- Freeze the reviewed TinyBuilder source SHA, locked compiler/build, executable SHA-256, monitor
  and manifest binding in the approval record. The base is `d509cc202b163d0cee3ded35c600c08865c65733`.
  **A reviewed single-request driver and its binary digest are missing.** No current CLI command
  provides this constrained request, strict decoder and telemetry together. The future driver
  must expose the call below, protect secrets, enforce the outer deadline and validate the
  raw response before conversion to a JSON map. Return the completed identity record to the
  owner for sign-off. Never use an unbound development executable or substitute chat/edit mode.
- Require the model-free replay on the approved source, review of the open parser and timeout
  issues, verified job membership, sampler, cleanup and a dry cancellation rehearsal.

### Exact operation after approval

Use `Runtime::start_bounded(runtime_root, model_path, 4096)` once, with the native cleared
environment and generated `LLAMA_API_KEY`. The exact child argument vector is shown as text.
Placeholders denote the verified path, random free IPv4 port and fresh session alias.
Never start the process manually outside the owner.

```text
llama-server.exe --model <model_path> --host 127.0.0.1 --port <port> --alias <alias> --device none --n-gpu-layers 0 --offline --no-agent --no-webui-mcp-proxy --no-webui --no-slots --jinja --log-disable --ctx-size 4096
```

One slot in use, no concurrency or resident reuse. Verify effective context from properties,
as automatic slot selection may partition context. Permit only loopback health, missing and
invalid key checks, authenticated properties, models, template and token probes and this
single non-streaming `POST /v1/chat/completions` through the owned connection checks.

```json
{"max_tokens":16,"messages":[{"content":"Reply with exactly OK.","role":"user"}],"model":"<alias>","seed":1,"stream":false,"temperature":0.0}
```

Require body at most 256 bytes for the completion request, 32 KiB response headers and
2 MiB response body. Bound auxiliary requests to 4 KiB each. Reconcile rendered prompt,
generation suffix and special tokens against `/apply-template`, `/tokenize` and
`/v1/chat/completions/input_tokens` before generation. Require exact agreement including
cache accounting with reported prompt count after generation. Reserve 16 tokens within the
effective limit. No hidden truncation. Require one matching alias, one assistant choice,
`stop`, exact `OK`, no tools or reasoning and positive integer usage with consistent total.
Freeze the allowed envelope including documented metadata before launch. Fail on ambiguity.

### Telemetry and stopping rules

- One 310 s wall budget from process start, including 180 s startup, 5 s token checks,
  120 s completion and 5 s cleanup. Check a monotonic deadline after decoding and before
  admitting output. On cancellation, timeout, instrumentation loss, ownership doubt,
  malformed data or limit breach, invalidate the response and end the owned job immediately.
  Record failure even if a valid reply arrives later.
- Sample the supervisor, app and runtime tree together every 100 ms using job membership,
  process creation times, working set, private bytes and user/kernel CPU deltas. Include the
  monitor. Record baseline, load, ready, prefill, decode and exit timestamps, per-process
  peaks and high-water simultaneous sum. Stop at 4 GiB summed working set or below 2 GiB
  available system memory. Sampling misses spikes and can double-count shared pages.
  This is an observed stop policy, with no proven hard memory ceiling.
- Record startup to authenticated ready, request to final byte, server prompt and generation
  milliseconds, completion tokens per generation second and shutdown time. Report first-token
  latency as null for non-streaming unless measured inside the server. First byte is separate.
  Record missing metrics and block promotion if required measurements cannot be reconciled.
  Retain only sanitized identities, counts, timings, outcome and cleanup locally.
- Drop the owner, verify job empty, all recorded process identities gone, handles closed,
  listener absent and input digests stable. Never kill by port or recycled PID. If cleanup
  cannot be confirmed within 5 s, stop the campaign and report any survivor for review.

## Subsequent gates, separately authorized

E requires the [unchanged packaged read gate](../../acceptance/qualify_packaged_read.py)
with all ten genuine reads and both facts exact. Separate fresh versus resident experiments
need contamination controls, warmups and at least 30 paired requests per platform under the
[readiness plan](2026-12-08-evaluator-and-runtime-readiness.md).

F freezes new, lineage-disjoint public synthetic tasks, evidence spans, correct facts,
unanswerable controls and blind scoring before inspecting answers. Compare A strong direct
inspection with B the same ordered evidence plus a bounded model answer. Add C only after
independent development evidence justifies model selection under the same file and byte caps.
Rotate order, freeze settings and count every attempt. Report paired wins, losses, abstentions,
missing facts, unsupported claims and provenance by span alongside actual token counts, wall
time, peak tree memory, timeouts, cancellation and cleanup. Keep infrastructure failures in
the denominator separately. Require added correct answers without new unsupported claims or
paired safety regressions before proposing adoption. Never tune on Phase 5 or confirmation
answers. No generated code execution.
