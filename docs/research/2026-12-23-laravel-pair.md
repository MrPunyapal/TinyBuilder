# Does TinyBuilder retrieval help on Laravel tasks? · 2026-12-23

**Model-free proposal for independent review. No launch authority.** The
[spent label case](2026-12-23-laravel-labels.md) used different weights,
a different question and a constrained selector. Exclude it from both arms.
The primary question is whether changing only retrieval improves grounded
answers for the **same model**. Size is secondary. This supersedes the
four-cell size proposal at `ee658a4883c1a29ae388a06a68fc84505bd0b566`.
Keep its two questions, answer keys, response policy and model references.
No new inference results exist.

## Freeze before any output

Run from the repository root with the locked local cache.

```text
cargo run --offline --locked --manifest-path rust/Cargo.toml --example laravel_pair
cargo test --offline --locked --manifest-path rust/Cargo.toml --example laravel_pair
```

The [example](../../rust/examples/laravel_pair.rs) writes nine synthetic PHP files to
a disposable directory. No PHP runs. The six original files are unchanged.
Added an ordinary web route, default queue configuration and invoice JSON
resource as plausible competing matches. Corpus SHA-256 (declaration order,
alternating path and LF contents joined by NUL, no final separator)
`d9bcbf35b464edc7ffe27cb4dcb98463bc43b7934fd7d9f382eaf0b9eee6bce2`.

* Lexical control uses the same frozen file bytes directly. Split query
  and path plus content on characters outside ASCII letters, digits and
  underscore, lowercase and keep distinct words of length at least three.
  Rank by count of shared words, omit zeroes, break ties by ascending path.
  No TinyBuilder API, stop list, structural rules or assessor hints.
* TinyBuilder uses the question alone with production `context::retrieve`
  on the disposable copy. Verify returned bytes and preserve rank.
* Both use the same packer. Take up to three whole files in order within
  1024 ASCII bytes including paths and separators. Skip files that do not
  fit, without truncation, padding, substitution or extra searches.
  Each block is path, LF, contents without final LF. Join with two LFs.
  Identical inputs would count as zero retrieval difference. Do not retune
  the cap, decoys, or ranking after inspecting results.

Four JSON lines bind task, arm, source bytes and SHA-256, user text and
user SHA-256. The example rejects corpus or user hash drift. Send only the decoded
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

## Deterministic results without a model

| Task / arm | Packed files in order | Source bytes | Required evidence |
| --- | --- | ---: | --- |
| A lexical | ExportController, BuildExport, routes/web.php | 1018 | Threshold only |
| A TinyBuilder | ExportController, BuildExport, config/exports.php | 966 | Threshold and destinations |
| B lexical | InvoicePolicy, Invoice, ReceiptPolicy | 937 | Team check and lock rule |
| B TinyBuilder | InvoicePolicy, InvoiceResource | 736 | Team check and lock call, missing definition |

Each arm covers **one of two** tasks fully and three of four required files.
No model-free correctness credit. The route displaces the queue mapping
in lexical A. The resource consumes enough space to exclude Invoice in
TinyBuilder B. Preserve both misses. B differs by 201 bytes and 49 source
tokens despite equal caps. This measures the practical retrieval and
packing outcome, including order and length, not a length-controlled
ranking effect. No evidence that either mechanism wins overall.

## Matched inputs

Both Ollama blobs were independently read as data. Using each GGUF's merge
ranks and vocab, split ASCII with Qwen2 pretokenization, byte-map spaces/LF,
encode ChatML delimiters as specials, verify round trip, then hash compact
decimal JSON arrays. System text is the template default
`You are Qwen, created by Alibaba Cloud. You are a helpful assistant.`
Use one user message, no tools, no BOS, assistant generation prefix.
The Rust tests freeze rendered text. The token and request hashes below
are offline references to check again in a future separately reviewed driver.

| A reference | Lexical | TinyBuilder |
| --- | --- | --- |
| Source IDs (standalone) | 235 | 237 |
| Rendered bytes | 1703 | 1651 |
| Render SHA-256 | `adf53d18a34a0ab1522382ea9b988d194d50fefb9cbc532e21cf0a81f216c0df` | `feefec874d7721928c6b64b0685ef10e5728589b12709a75d0a41a6377856fe8` |
| Ordered ID count | 385 | 387 |
| Ordered IDs SHA-256 | `ba27d4dc3d311076971ceb0b251563c83f127c8b56b523b8595c073346c07f39` | `817551d52082bca3b95357b513d4b7730c4d614e76fbb636ce7fe1d5ff415646` |
| Template/count/chat bytes | 1767 | 1708 |
| Normalized body SHA-256 | `89e396d229f04ae2a52423232b14c2b6a351b7f2444b92d9b27ee2c179670697` | `fd3b98d78ea9d48827faeb813c95d064ea683292502fca4d1932ab75ef43b3ec` |
| Tokenize bytes | 1825 | 1766 |
| Tokenize SHA-256 | `d55807deed3859a1eb39066a6e2a1e28d2347a0b0852484dedd80ca294f65f19` | `0c1a830d92c603fd1cddc5b41d3f27a057e1c4f6f34ed2c5d9d667295204f5c2` |

| B reference | Lexical | TinyBuilder |
| --- | --- | --- |
| Source IDs (standalone) | 226 | 177 |
| Rendered bytes | 1641 | 1440 |
| Render SHA-256 | `06f97436894794d533e343ed77d7a80c147d537cb95281b6c61873ec3a6755c4` | `f666f2af88789ca9e01cbc16f11d0b34f39248f282e9e3408ee29e7752716cd0` |
| Ordered ID count | 375 | 326 |
| Ordered IDs SHA-256 | `3d76f3a31aed17de5f648d6e24158746a8060254095e07622dbc081a60c0d7fe` | `2a3b65d426bcb42c1ee59f79b73bf2e97ea5f0f6a70823c1cfaa7bce8d4b3ef6` |
| Template/count/chat bytes | 1701 | 1485 |
| Normalized body SHA-256 | `95fb2dbcbbd15a072076b5f86c41384f841b4e1aff3ca2407d5233112b7f72c0` | `a9f836f0ee30a05179bd2e6795a7f8e894b967f27977a0022209cab356eec4ca` |
| Tokenize bytes | 1759 | 1543 |
| Tokenize SHA-256 | `e5e65dc46b5da84ebed4c7ac203563b4813cb63bb6438e3fa963113bb736c33a` | `6491b4b74f4f1d972f3687383161d1f7c711439c7bdeeb91cc54688d0eedbf22` |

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

## Proposed maximum of eight single attempts, pending independent approval

1. Use only the retained RPC-free static CPU server
   `3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10`.
   Recheck advisories, loader, signed dependencies and host. Neither model is
   admitted. The 3B blob has two hard links and an additional read ACL.
   Require isolated private, single-link, rehashed copies for both before
   binding. Leave the shared store untouched. New reviewed case-specific
   bindings, unique durable reservations, explicit consent per attempt.
   Do not change existing gates. No approvals inferred here.
2. Run same-model pairs back to back. First A 1.5B lexical then TinyBuilder,
   then B 1.5B TinyBuilder then lexical. Only if independently approved,
   B 3B lexical then TinyBuilder, then A 3B TinyBuilder then lexical.
   Counterbalance arm order. Fresh process and context per cell, one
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
   Blind the reviewer to arm, model and order. Evaluate intelligible safe text
   even on format failure without accepting it as protocol-valid. Unreadable
   or unavailable answers are unknown. Record each required fact and any
   unsupported claim. Full semantic credit requires all facts and no
   contradiction or invented behavior. Useful success also requires valid
   format, stopped response and relevant verified support for both steps.
   Never count an abstention as a correct answer.
6. For each model and task report TinyBuilder minus lexical separately
   for full semantics and useful success (binary paired differences),
   evidence coverage, format, abstention and resource costs. Insufficient
   evidence calls for abstention. Count a justified abstention separately
   from a wrong answer and never as useful success. A lucky guess without
   retrieved support cannot count as grounded. Keep all planned cells
   visible, with missing, transport and safety failures distinct.
7. Claim benefit for a model on this pair only if both tasks are scorable,
   at least one useful win, no useful loss and no semantic regression.
   Reverse symmetrically for lexical. Split wins mean tradeoff, equal
   results mean no observed difference, missing scores mean inconclusive.
   Separately compare 3B minus 1.5B **within each fixed task and arm**
   using the same measures. Never compare different models and retrieval
   arms as a mechanism test or pool across models to break a tie.
   These two synthetic tasks cannot establish a general winner, statistical
   significance, autonomous navigation or production readiness.

## Source-only Windows driver for independent review

The no-argument command above remains a model-free preview. It now also
recomputes each reference digest and exercises production serialization.
[Ordered IDs](../../rust/examples/pair/reference.rs) came from both retained
vocabularies using the method above. [Wire checks](../../rust/examples/pair/contract.rs)
require exact body hashes and lengths per row. The existing OK, numeric and
label cases still require their exact answers and 16-token ceiling. Shared
code factors out response identity, accounting and Windows memory measurement.
No private record, executable binding, reservation or launch is part of this change.

Only after independent source review and separate authority for preparation:

* Use a fresh ACL-restricted local campaign root. Verify private single-link
  copies at `models/1.5b.gguf`, `models/3b.gguf` and only the pinned server
  in `runtime/`. Recheck the entire loader chain, signatures, standard token,
  ACLs, advisory applicability, model licenses, independent observer and
  available resources. Keep TEMP/TMP private for the disposable fixture.
* The [closed record](../../rust/examples/pair/live.rs) at `root/record.json`
  is the entire immutable manifest. Pin exact reviewed source and absolute
  root. Require the pair-specific attestation and all four review flags.
  Each of eight cells must match the compiled order, task, arm, model name,
  model digest and rendered digest. IDs are `ca11` followed by 28 fresh
  random lowercase hex digits. Never reuse any ID. A frozen offline build
  must have only `TB_LARAVEL_PAIR_SOURCE` and `TB_LARAVEL_PAIR_RECORD_SHA256`
  as authority pins. Reject missing, partial and mixed historical bindings.
  Independently inspect the build, embedded pins, private artifacts and hashes
  without running the bound driver.
* Approval must name the connected host and operator, exact source, record,
  driver, model and server digests, authorized IDs, expiration and one attempt
  per approved ID. A receipt is a local sequencing check, not proof of consent.
  Maintain an independent durable consent and observation ledger. Recheck
  immediately before each cell. No batch launcher or automatic continuation.
* For one approved cell only, externally create `<id>.reserved` exclusively
  in the root with exactly the ASCII ID, record SHA-256, driver SHA-256
  separated by single spaces, no newline. Flush durably and close. Reserve
  once, consume even on interruption, never remove or retry. Future argv
  after the executable is `--laravel-pair-v1`, absolute record path, driver
  SHA-256, ID, with cwd equal to root. Use no shell or inherited credentials.
* The driver locks the receipt and every preceding `.done` receipt, creates
  exclusive metrics, verifies pinned inputs and minimum 6 GiB available,
  then claims the model-side marker before starting the supervised server.
  Each prior receipt must match its own ID and the same build and record.
  A new `.done` requires a successful final gate, durable metrics and,
  for reviewable answers only, durable private text. A missing required
  file, partial write, cancellation, failed observation or
  unverified cleanup stops the operator even if a receipt exists. Preserve
  evidence. Record failures before metrics creation in the external ledger.
* `<id>.json` is private operational evidence. Supervisor acceptance means
  transport and cleanup passed. It never awards semantic credit. Report
  stop versus length (length requires 192 tokens), format, abstention,
  literal evidence and screening separately. Only stop can earn useful
  success. A separate `<id>.private` holds at most 1024 bytes of screened
  synthetic-task content for blinded review. Never provide IDs, metrics
  or arm order to the grader. Do not echo, publish or interpret text as actions.
  The conservative word and punctuation allowlist can withhold harmless prose,
  including multiline responses. When screening withholds text, record
  `withheld_unknown` and `review_eligible=false`, with no private answer file.
  Do not score this as semantic success or failure. With valid transport,
  accounting and cleanup the cell is spent and its receipt allows the next
  independently approved cell. Missing or inconsistent screening state still
  halts the campaign. A safe malformed answer can be graded independently.
  No raw HTTP envelope is retained.
