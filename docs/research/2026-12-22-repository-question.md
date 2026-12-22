# R1 · one Windows repository question · 2026-12-22

**Preparation only. Live use on hold.** Base `2954ae40a25b33729fe9f97d7d346851115cacdd`.
This is a public feasibility case for the [Windows follow-up](2026-12-22-windows-local.md).
No product change, package, release qualification, runtime execution or inference.
Never use b12359 for this experiment.

## Frozen case

Run from the root with cached locked dependencies.

```sh
cargo test --manifest-path rust/Cargo.toml --locked --offline --test repository_question
```

The [test](../../rust/tests/repository_question.rs) is the authoritative fixture,
question, request, reference IDs and scorer. It writes two LF files to a disposable
directory and passes only the question to Rust `context::retrieve`. Require just
`current.rs`, complete line 1. The other file defines OLD_ROUTE as /orchid-12.
Never compile the fixture. Never send test code, expected output or diagnostics.

One user message follows, including exactly one LF after the semicolon.

```text
Which file defines ACTIVE_ROUTE and what is its exact value?
Reply only with the relative path, a vertical bar and the string value without quotes or spaces.
Source: current.rs
pub const ACTIVE_ROUTE: &str = "/orchid-47";
```

Require exactly `current.rs|/orchid-47` (21 ASCII bytes, nine reference tokens)
in one stopped assistant choice. No trimming, markdown, tools or extra fields.
A wrong answer is a semantic failure even with good telemetry. Keep retrieval,
protocol, semantic result and cleanup separate. Retain failures and missing
measurements. Never score an incomplete observation as a pass.

| Frozen bytes | SHA-256 |
| --- | --- |
| Sorted compact file map | `7a8b82dddf431652fc24c7a1021a0c587f05c074ad80f8dc7ece6acc32f7a6cd` |
| Compact chat request, 376 bytes with test alias | `9704a065a08513106b94944087e42e2b298f7e19fbe13c552a54ac0f4341aa84` |
| Rendered prompt, 370 bytes | `e715afc61dea23e8dbb3629119853fba02dafe444edd7cb464eef43038670fc5` |
| 80 ordered IDs as compact JSON | `4aba9a82fb37a15434f2e677b340006a3190d1f0dc60b5de3f588c7e3e7acdd0` |

Offline metadata QA reproduced A.4's 34 IDs first. For R1, specialize the
[template](../../rust/examples/smoke/qwen/README.md) to one user without tools,
generation prefix on, no automatic BOS/EOS. Split out im_start and im_end
(151644, 151645), use Qwen2 ASCII pretokenization and byte BPE with the
lowest ranked adjacent pair, leftmost on ties. Require full byte round-trip.
The Rust test checks frozen bytes and ID digest without a tokenizer. Only
a future exact server comparison can establish runtime agreement.

## Identity and host review

- [b12658](https://github.com/ggml-org/llama.cpp/releases/tag/b12658)
  tag resolved to `03813c56e47f6cd7a9b9bc2ad8edcebed88ce342`.
  GitHub asset 785173692, llama-b12658-bin-win-cpu-x64.zip, 25,100,249 bytes,
  SHA-256 `4d4d84a55dc6cf47ae22b3ff8b933b2f889e98452977924cf17dc409b620b6a8`.
  Manifest `b5830a3d4a70624d0b6211629f810f402d51c7983a88a445c1df94d3ad74ee5c`
  matched all 27 files with no extras. Compared 23 PE files and LLVM OpenMP
  notice to ZIP entries. The three additional MIT notices match Git blobs at
  that commit (LICENSE, licenses/LICENSE-jsonhpp, vendor/cpp-httplib/LICENSE).
  Keep all four. Asset identity does not establish reproducible compilation.
- [Qwen2.5-Coder 1.5B Instruct GGUF](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/tree/f86cb2c1fa58255f8052cc32aeede1b7482d4361)
  Q4_K_M, 1,117,320,768 bytes, SHA-256
  `cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046`
  matches publisher LFS metadata. Apache-2.0 license blob
  `6634c8cc3133b3848ec74b9f275acaaa1ea618ab`. Local private scope only.
  Static header checks covered 26 metadata keys and 339 tensor extents,
  unique NUL-free names, max token bytes 256 (times 4096 fits signed 32-bit),
  no pooling_type key. Reconstructed 151,643 base vocabulary entries and
  151,387 ordered merges matched [publisher blobs](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct/tree/2e1fd397ee46e1388853d2af2c993145b0f1098a).
  Tokenizer metadata SHA-256 `db18a59f5f900ded3a1973ad90dabce36a3ef6df8b833779b0fa3bc74f0a5547`.
  No tools or infilling special IDs. No substitution.
- Existing Windows x64 host snapshot, non-elevated token, about 5,536 MiB
  free of 16,005 MiB and 90 GiB free disk. No matching llama, RPC server
  or development driver seen. Runtime and model ACL write grants inspected
  for owner, administrators and SYSTEM. Recheck immediately before use.
  A connected developer host provides no isolation guarantee.

## Advisory and DLL review, December 22

Refreshed [maintainer advisories](https://github.com/ggml-org/llama.cpp/security/advisories),
[cpp-httplib](https://github.com/yhirose/cpp-httplib/security/advisories),
[nlohmann](https://github.com/nlohmann/json/security/advisories) and
[NVD](https://services.nvd.nist.gov/rest/json/cves/2.0?keywordSearch=llama.cpp)
including modified records since December 14 for llama.cpp, ggml, cpp-httplib,
nlohmann, Qwen and libomp. Keyword coverage is incomplete by nature.

**New hold** [CVE-2026-155920](https://cveawg.mitre.org/api/cve/CVE-2026-155920)
includes b12658 in the affected RPC server range. The prior RPC fix at
b12658 does not resolve this finding. Retain the [earlier constraints](2026-12-15-review-corrections.md)
on GGUF and detokenization, no Mirostat, no shared RPC, no alternate models,
clients or arbitrary prompts. The new [pooling validation](https://github.com/ggml-org/llama.cpp/pull/35171)
postdates this pin. The fixed model lacks that key and R1 requests no embeddings.

The staged directory excludes ggml-rpc-server.exe but contains ggml-rpc.dll.
[Backend discovery](https://github.com/ggml-org/llama.cpp/blob/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342/ggml/src/ggml-backend-reg.cpp)
can load RPC and checks executable directory, CWD, possible build-time
backend directory and environment override. [RPC service startup](https://github.com/ggml-org/llama.cpp/blob/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342/ggml/src/ggml-rpc/ggml-rpc.cpp)
is separate. CPU flags alone cannot establish exclusion. **Require independent
review of RPC non-exposure and loader paths for these exact bytes before
binding a driver.** If unresolved, keep blocked and review a separate fixed
pin. Do not remove DLLs, alter the manifest or rely on HTTP auth for RPC.

[LoadLibraryW](https://github.com/ggml-org/llama.cpp/blob/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342/ggml/src/ggml-backend-dl.cpp)
leaves [Windows dependency resolution](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order)
relevant. Static DUMPBIN /DEPENDENTS across 23 PEs found seven local DLL
names, eleven CRT API sets and eight System32 names. advapi32, crypt32,
kernel32, msvcp140, psapi, vcruntime140, vcruntime140_1, ws2_32 and ucrtbase
matched retained hashes and showed valid signatures. This cannot attest
actual module loads, transitive dependencies or transient listeners. Require
trusted absolute paths, plain ancestors, no unexpected links, redirection,
extra files or writable search locations outside the reviewed trust boundary.
Fail closed on unknown provenance, module paths or extra listeners.

## Proposed launch contract, unarmed

A.4 source `8814ec53d6cc6bdb2bf6b6b0116c17e086c953da`. Rehashed its retained
driver (`3fc1e19120b106da79430eb10125c92bdc4490becd063db74a0e45f59b6f90b2`)
and record (`b6eb89cd810c81a41ec62a6bd19e53d5ef0c0c46fe6ebafb22fbeeaccf6e4c4d`).
One accepted OK, 2,765 ms wall, forced Job cleanup, zero remaining, listener
released. Consumed, no retry. Its [driver](../../rust/examples/runtime_development.rs)
and [response contract](../../rust/examples/smoke/contract.rs) pin different
input and output. Never run it for R1 or modify that evidence.

1. After independent security review and separate construction approval,
   prepare a distinct fixed R1 lab binding. Pin reviewed source/tree, lock,
   executable, private record, input, ID vector, oracle and host. Only replace
   A.4's case-specific values and separate answer scoring from envelope checks.
   No generic prompt option. Review negative and synthetic controls before
   launch. This PR supplies no armed binary, authorization, marker or reservation.
2. Require independent verification and fresh expiring owner launch approval
   naming those hashes, connected-host risk, operator and one new 32-hex
   attempt ID. Recheck integrity, account/token, process and memory headroom.
   Exclusively create and flush an external reservation, then a separate
   driver marker before spawn. Any interruption consumes the reservation.
   No retry. No shell. Proposed driver argv in a fresh private directory
   `[absolute R1 driver, --repository-question-v1, absolute record, driver SHA-256, attempt ID]`.
3. Reuse the [supervisor](../../rust/examples/smoke/driver.rs). Spawn only
   the pinned absolute llama-server.exe suspended, attach to kill-on-close
   Job before resume. CWD is its verified directory. Clear environment, set
   verified SystemRoot and WINDIR, PATH to runtime then System32, and a fresh
   48-character LLAMA_API_KEY. Null child streams. Exact child arguments
   (brackets indicate validated substitutions only)

   ```text
   --model [absolute GGUF] --host 127.0.0.1 --port [fresh loopback port] --alias [tinybuilder- plus 24 random alphanumerics] --device none --n-gpu-layers 0 --offline --no-agent --no-webui-mcp-proxy --no-webui --no-slots --jinja --log-disable --ctx-size 4096 --parallel 1
   ```

4. Verify driver and Job PID creation identities and ownership, check loopback
   listener owner before and after each exchange and independently monitor
   modules and IPv4/IPv6 listeners. Stop on ambiguity, unexpected processes,
   external traffic or any extra endpoint. Poll only public health. Missing
   and invalid bearer must each get 401 on /props. Require authenticated
   properties and model list, alias, one slot, 4096 context, b12658-03813c56e
   and effective template SHA-256
   `4e9918361c284a93880606d182d64da6a9fe97cdc1f5c5a78c1c8840444246fc`.
5. Compare exact serialized body after normalizing only the fresh model alias.
   Require authenticated /apply-template digest, /tokenize with both special
   flags true and all 80 IDs, /v1/chat/completions/input_tokens equal to 80.
   Send exactly one POST to /v1/chat/completions with that same chat body.
   No streaming, tools, actions, edits, commands or retries. Temperature 0,
   seed 1, max_tokens 16. Keep [wire](../../rust/examples/smoke/wire.rs)
   limits of 32 KiB headers and 2 MiB body, unique JSON keys, exact identity,
   one stop, 80 prompt tokens, zero cached, 1–16 generated and consistent
   totals and timings. Treat all output solely as data.
6. Bound startup to 180 s, template/token checks 5 s, completion 120 s,
   cleanup 5 s, total 310 s. Monitor driver plus Job working set below 4 GiB
   and available physical memory at least 2 GiB on the existing 100 ms
   polling schedule. Reject missing telemetry. On every exit cancel, stop
   only owned processes, join, verify exit, empty Job, listener release
   and handle closure independently. Preserve private bounded evidence,
   forced shutdown, hashes, peak memory, timings and all errors without
   credentials. A cleanup failure blocks acceptance even for an exact answer.

## Comparisons deferred

A separately authorized question-only arm removes the source suffix,
keeping the first two lines without a final LF, same model, runtime,
template, seed, sampling, limits, cold process and scoring. Reference
305 bytes, 60 IDs, rendered SHA-256
`aa44e5ede36b5bacadd32c04febc2f119585cfcc7c69ade321f021ee3ef3b659`.
This tests evidence access. Add an equal-budget blind file selection arm
to isolate ranking. Neither comparison runs under R1.

Later pre-register unseen independent Laravel/PHP, Rust and Go CRUD
repositories with matching route-to-handler-to-store questions, randomized
values and obsolete decoys. Keep gold paths outside model roots. Use the
same retrieval interface, paired tasks and balanced order. Report evidence
recall, exact path/value, abstentions, errors, blocked attempts, tokens,
latency and peak memory with paired uncertainty by repository. Keep R1
out of confirmation. One attempt cannot establish comparative benefit.
