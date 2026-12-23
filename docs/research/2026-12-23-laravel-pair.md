# Paired Laravel feasibility check · 2026-12-23

**Model-free proposal for independent review. No launch authority.** The
[spent label case](2026-12-23-laravel-labels.md) used different weights,
a different question and a constrained selector. Exclude it from both arms.
No new model result exists. The decision is whether the local 3B variant
answers these two questions better enough to justify its extra memory.

## Freeze before any output

Run from the repository root with the locked local cache.

```text
cargo run --offline --locked --manifest-path rust/Cargo.toml --example laravel_pair
cargo test --offline --locked --manifest-path rust/Cargo.toml --example laravel_pair
```

The [example](../../rust/examples/laravel_pair.rs) writes six newly authored
synthetic PHP files to a disposable directory. No PHP runs. It passes each
question alone to the production `context::retrieve`, preserves its order and
checks complete returned files and final input hashes. Send only the decoded
`user` field to each model. No oracle, filenames selected by the assessor,
test output, history, hashes or model names added. Public development fixtures
are not a secret holdout or evidence of performance on real applications.

Freeze the following manual answer key separately from retrieval and prompts.

* **A, queue boundary.** In ExportController::store, which queue handles
  BuildExport for 500 rows and for 501 rows? Explain using the exports configuration.
  At 500 the strict greater-than condition is false, so normal maps to reports.
  At 501 it is true, so bulk maps to warehouse. Require both destinations and
  correct reasoning about the threshold and mapping. The archive keys are irrelevant.
* **B, authorization.** Under InvoicePolicy, can a user with an identical
  team_id view and refund an Invoice with status open and non-null disputed_at?
  Explain each decision. View succeeds by identical team IDs. Refund fails
  despite view access because the dispute alone locks the invoice even when
  status is not settled. Require both outcomes and causal links. Assume direct
  policy methods and the supplied values, no external overrides.

**Retrieval-only baseline:** A returned ExportController, BuildExport and
config/exports.php, in that order. B returned InvoicePolicy then Invoice.
Both retrieved both necessary files. No answer, model latency or model memory
is attributed to retrieval. This isolates interpretation of retrieved code.
A matching quote by itself does not establish reasoning.

## Matched inputs

Both Ollama blobs were independently read as data. Using each GGUF's merge
ranks and vocab, split ASCII with Qwen2 pretokenization, byte-map spaces/LF,
encode ChatML delimiters as specials, verify round trip, then hash compact
decimal JSON arrays. System text is the template default
`You are Qwen, created by Alibaba Cloud. You are a helpful assistant.`
Use one user message, no tools, no BOS, assistant generation prefix.
The Rust tests freeze rendered text. The token and request hashes below
are offline references to check again in a future separately reviewed driver.

| Reference | A | B |
| --- | --- | --- |
| User bytes | 1503 | 1271 |
| Rendered bytes / IDs | 1651 / 387 | 1419 / 321 |
| Render SHA-256 | `feefec874d7721928c6b64b0685ef10e5728589b12709a75d0a41a6377856fe8` | `b58c11347f93058dba1016d70647e6eb355a5400b8032de66ae8f8d01318bec6` |
| Ordered IDs SHA-256 | `817551d52082bca3b95357b513d4b7730c4d614e76fbb636ce7fe1d5ff415646` | `5b106600f4b5c415a263f83f8064803ee3325cd8335d79b3903745b8c72204b0` |
| Template/count/chat bytes | 1708 | 1465 |
| Normalized body SHA-256 | `fd3b98d78ea9d48827faeb813c95d064ea683292502fca4d1932ab75ef43b3ec` | `63fc0513ec4f85fbd8abfe3e243b09639fa24930b84ab55c3fdc66b6abc68066` |
| Tokenize bytes | 1766 | 1523 |
| Tokenize SHA-256 | `0c1a830d92c603fd1cddc5b41d3f27a057e1c4f6f34ed2c5d9d667295204f5c2` | `9f91a6e8fddd25a985c2eb6ffe99503c8001bb1fae5895897e9cd7494f495558` |

Use compact sorted JSON as in the existing smoke request with temperature
`0.0`, seed 1, stream false and max_tokens 192. Normalize only the validated
session alias to `tinybuilder-` plus 24 uppercase A characters for hashing.
Tokenize rendered content with add_special and parse_special true.

## Retained variants and static checks

Checked the [1.5B](https://ollama.com/library/qwen2.5-coder:1.5b) and
[3B](https://ollama.com/library/qwen2.5-coder:3b) registry manifests against
local config and all four ordered layer descriptors (type, size, digest).
Rehashed every local layer and config. The manifest template layer
`1e65450c30670713aa47fe23e8b9662bdf4065e81cc8e3cbfaa98924fcc0d320`
is shared. The config rootfs template entry differs from that layer on both
tags. Use the actual manifest and embedded GGUF, never execute Ollama's
template. Upstream conversion revision and bitwise reproduction from base
weights are unverified. Do not substitute another file with the same tag.

| Local artifact | 1.5B | 3B |
| --- | --- | --- |
| Local manifest SHA-256 | `d7372fd828518a4d38b1eb196c673c31a85f2ed302b3d1e406c4c2d1b64a0668` | `f72c60cabf6237b07f6e632b2c48d533cef25eda2efbd34bed21c5e9c01e6225` |
| GGUF SHA-256 | `29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104` | `4a188102020e9c9530b687fd6400f775c45e90a0d7baafe65bd0a36963fbb7ba` |
| Bytes / tensor start | 986048576 / 5951040 | 1929903072 / 5956576 |
| Blocks / width / FFN / heads | 28 / 1536 / 8960 / 12 | 36 / 2048 / 11008 / 16 |
| Tensors (F32, Q4_K, Q6_K) | 338 (141, 168, 29) | 434 (181, 216, 37) |
| License | [Apache-2.0](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct/blob/main/LICENSE) | [Qwen Research](https://huggingface.co/Qwen/Qwen2.5-Coder-3B-Instruct/blob/main/LICENSE) |

Private noncommercial evaluation only for 3B. No product default, distribution,
training or output reuse. Preserve notices. The formerly admitted publisher
1.5B (`cc324af0…`, 1117320768 bytes) also reports file type 15 but has 339
tensors and a different template. Both Ollama variants use tied embeddings.

Separate read-only local QA checked GGUF v3, Qwen2 Instruct, Q4_K_M v2,
32768 context, 2 KV heads, every expected Q/K/V projection, bias, norm,
embedding and FFN shape. Bounded header to 32 MiB, 512 fields, 4096 tensors,
300000 array elements, 64 KiB strings, unique nonempty NUL-free keys and
tensor names up to 256 bytes. Checked 1–4 positive dimensions up to 2^24,
32-byte aligned contiguous extents, row block divisibility, 4 bytes/F32,
144 or 210 bytes/256 Q4_K or Q6_K weights, exact EOF and no overlaps.
Identical 151936 token vocab, 151387 merges, max token 256 bytes,
BOS disabled, start/end 151644/151645, tokenizer canonical UTF-8 sorted
compact JSON SHA-256 `db18a59f5f900ded3a1973ad90dabce36a3ef6df8b833779b0fa3bc74f0a5547`.
Embedded template `cd8e9439f0570856fd70470bf8889ebd8b5d1107207f67a5efb46e342330527f`.
Predicted effective hash after one trailing LF removed by the
[lexer](https://github.com/ggml-org/llama.cpp/blob/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342/common/jinja/lexer.cpp#L56-L60)
is `55b2f4a26ac9ee719330a61a0c39d9e538b0e9322212f048326318cff4f8674a`.
The [Qwen2 loader](https://github.com/ggml-org/llama.cpp/blob/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342/src/models/qwen2.cpp#L24-L31)
supports missing output weights. Static compatibility only.

## Proposed four single attempts, pending independent approval

1. Use only the retained RPC-free static CPU server
   `3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10`.
   Recheck advisories, loader, signed dependencies and host. Neither model is
   admitted. The 3B blob has two hard links and an additional read ACL.
   Require isolated private, single-link, rehashed copies for both before
   binding. Leave the shared store untouched. New reviewed case-specific
   bindings, unique durable reservations, explicit consent per attempt.
   Do not change existing gates. No approvals inferred here.
2. A 1.5B, A 3B, B 3B, B 1.5B. Fresh process and context per cell, one
   completion each, sequential, no warmup, tuning, retries or feedback.
   Same host, CPU settings, one slot, context 4096, greedy, 192 output
   tokens, no grammar, actions or PHP execution. Authenticate loopback and
   verify ownership, template, exact render, ordered IDs and count first.
   Stop on safety, identity or compatibility failure. Preserve failed cells.
3. Record wall time, generation time, token counts, peak tree working set,
   minimum available memory and cleanup per cell. Budget roughly 1.6–2.3
   and 2.5–3.4 GiB respectively, extrapolated from the spent 1.76 GiB run,
   weight size differences and 56/72 MiB FP16 KV at 4096. These are
   estimates. About 6.8 GiB available in a 15.6 GiB snapshot. Start with
   at least 6 GiB available. Keep 100 ms samples, below 4 GiB tree and
   at least 2 GiB available, 180/5/120/5 s startup/check/completion/cleanup,
   310 s total per cell. Ctrl+C stops owned work. Independently verify Job
   empty, child exit, listener release and modules before continuing.
4. Require one standard stopped assistant message with consistent usage.
   No tools or arbitrary fields. Cap content at 1024 bytes. The offline
   tests define the two-field JSON policy, exact abstention and literal
   evidence matching. No decoding actions or executing content. Keep only
   bounded, screened synthetic-task text privately for blinded human review.
   Reject sensitive or unsafe text without echo. No raw envelopes or logs.
5. Score independently per task: transport/termination, format, abstention,
   literal citation match, citation relevance, and semantic correctness.
   Blind the reviewer to model and order. Evaluate intelligible safe text
   even on format failure without accepting it as protocol-valid. Unreadable
   or unavailable answers are unknown. Record each required fact and any
   unsupported claim. Full semantic credit requires all facts and no
   contradiction or invented behavior. Useful success also requires valid
   format, stopped response and relevant verified support for both steps.
   Never count an abstention as a correct answer.
6. Report raw paired outcomes and costs. Say 3B helped on this pair only
   if it gains a full semantic success without losing one, gains a useful
   success without losing one, and both comparisons are scorable. Apply
   the reverse rule symmetrically. Otherwise report tie, tradeoff or
   inconclusive with reasons. Four outputs cannot establish a general winner,
   statistical significance, autonomous navigation or production readiness.
