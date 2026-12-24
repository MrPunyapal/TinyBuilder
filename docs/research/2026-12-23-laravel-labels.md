# Laravel post creation with short labels · 2026-12-23

**Frozen for independent model-free review.** Implementation
`e192494d1166b2d7729103fbd8b2deebb64b5d02`. The [original attempt](2026-12-23-laravel-rejection.md)
remains consumed with an unknown choice mismatch. Its record, reservation,
marker, prompt and response predicate are unchanged. The frozen preview above predates the Windows admission code below.
No private label binding or inference result exists.

## Windows admission for source review

The ordinary example remains unarmed. The Windows label path requires
`--laravel-labels-v1`, both `TB_LARAVEL_LABEL_RECORD_SHA256` and
`TB_LARAVEL_LABEL_SOURCE` at compile time, and the distinct
`connected_laravel_labels_v1` attestation. Partial, mixed and historical
bindings fail closed. Numeric and label selection predicates remain separate.

After fixture and mapping checks, the authenticated transport requires the
frozen bodies below, with only the session alias varying. It checks the
template, rendered prompt, all 636 token IDs in order and the input count
before one nonstreaming completion. Only an exact stopped answer with
consistent usage (five tokens plus at most one terminator) and successful
cleanup permits excerpt display. Offline tests use synthetic responses.
Independent source review must precede any private construction.

## The comparison

> For POST /posts, which route registers it, which line passes validated data to the action, what is the title limit, where is the post inserted and which test asserts persistence?

| Dimension | Numeric case | Short-label case |
| --- | --- | --- |
| Task | Web route, validated handoff, title rule, insert, persistence assertion | Same five facts in the same order |
| Source | Five guided windows, 50 lines | Same paths, excerpts, decoys and blank lines |
| Rendered prompt | 2,453 bytes, 712 tokens | 2,377 bytes, 636 tokens |
| Apply template, input count and chat bodies | 2,515 bytes each | 2,439 bytes each |
| Tokenization body | 2,574 bytes | 2,498 bytes |
| Required content | `27,55,32,18,133` | `p H n F U` |
| Content tokens / remaining positions of 16 | 15 / 1 | 5 / 11 |
| Strict success | One stopped assistant choice, exact bytes and 15–16 generated tokens | Same envelope and checks, exact label bytes and 5–6 generated tokens |
| Rejection diagnostics | Consumed run recorded only unexpected choice. Later code classifies shape, finish and numeric syntax | Same bounded shape and finish categories plus exact, wrong, duplicate, unknown and malformed labels |

Only evidence prefixes and the final format instruction change in the user
message. Space-separated labels are case sensitive. The final instruction is

> Answer with five case-sensitive source labels in question order, separated by single spaces. Give only the labels and spaces.

The existing [source snapshot and oracle](2026-12-22-laravel-trace.md)
use basic-crud `a1ee55cfbcad94c2ac83071fdd5b9649e36aad4b`. Sort ASCII letters
A–Z and a–z excluding uppercase I and lowercase l by ascending SHA-256 of
each single byte. Assign sequentially in display order before consulting
the answer key. Each character below maps to the next inclusive line,
including blanks. The verified source text follows its prefix unchanged.

| File | Lines | Ordered labels |
| --- | --- | --- |
| `routes/web.php` | 24–27 | `sMup` |
| `app/Http/Requests/StorePostRequest.php` | 29–37 | `jdYnfxcGb` |
| `app/Http/Controllers/PostController.php` | 53–59 | `DeHrQXv` |
| `tests/Feature/Http/Controllers/PostControllerTest.php` | 117–142 | `wAzPmoCJLkKRNSqyUEhZOagViB` |
| `app/Actions/Posts/CreatePostAction.php` | 16–19 | `tTFW` |

The answer key stays outside the model input. The five labels resolve to
the route (27), validated action call (55), required title with max 100
(32), creation query (18) and database assertion (133). Only exact
selection and consistent telemetry allow the [label scorer](../../rust/examples/laravel/labels.rs)
to pass those positions to the original verified PHP display.

## Offline verification

Using the same private export and cached dependencies, run from repository root
with TB_TRACE_EXPORT pointing at the export. The second command previews
only. An ordinary build has no label inference option.

```powershell
cargo run --offline --locked --manifest-path rust/Cargo.toml --example laravel_trace -- $env:TB_TRACE_EXPORT
cargo run --offline --locked --manifest-path rust/Cargo.toml --example laravel_trace -- $env:TB_TRACE_EXPORT --preview-labels
cargo test --offline --locked --manifest-path rust/Cargo.toml --example laravel_trace -- --include-ignored
cargo test --offline --locked --manifest-path rust/Cargo.toml --all-targets
```

Local results were 28 focused passes including both private export tests,
and 227 full-suite passes with three ignored by default (the two exports
and manual timing). The synthetic answer displayed the identical PHP.
Wrong order, decoys, duplicates, unknowns, malformed and extra text,
length stop, tool fields, extra choices, inconsistent usage, redaction,
source drift and size limits were tested. Historical smoke retains 256 bytes.

The [reference table](../../rust/examples/laravel/label_tokens.rs) freezes
all 636 input IDs, five answer IDs and 50 rows of label, line, zero-based
prompt token offset, bare token ID and space-prefixed token ID. Static
metadata QA used the retained Qwen Q4_K_M (SHA-256
`cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046`).
Reconstruct the single-user no-tools template with no automatic BOS. Use
Qwen2 ASCII pretokenization, special im_start / im_end IDs and ordered
GGUF byte-pair merges, lowest rank first with leftmost ties. The previous
34-token control and the numeric prompt digest matched before relabeling.

Checked every label inside its prompt prefix and by substitution at each
of five output positions (250 checks). The first letter is bare. Each
subsequent space and letter form one token. Output IDs are
`[79,472,308,434,547]`. Appending im_end adds 151645 separately.
An independent reverse lookup of the committed IDs recovered the native
preview and all substitutions including the generation boundary. These
are offline references. Agreement with a running server remains untested.

| Bytes hashed with SHA-256 | Digest |
| --- | --- |
| Ordered rows with path inserted after label, compact JSON | `6e0d881b288b08e56de110c92bc18072a2a8506b52db80b90e7b6a4f5d2daef4` |
| Rendered prompt | `d8675c5748ac952b45364664aae70400e0affa234abf2703cdf0c4df1ef006ea` |
| Compact input ID array | `43cb04cb40a43b6be64426fbfa0005b09e7be07d3d92a78c6631fe7f0558eecc` |
| Expected output, no newline | `c417dc4515fd552756fe8ca72445bbd270bb0d07701840aafb9adca801f96f2d` |
| Compact output ID array | `63f842dec3b37c622bede7fd79c5b5ecbe2ffe6d6ee90e2bca675fd7b7f39866` |
| Template, count and chat body with test alias | `cc8376f3be86fa6280599f726b09cd79350d77680367889e13a581dfebf2701b` |
| Tokenize body | `2e56a308d19513a49030682a81d6d3fc47a95f7bc90f6871414411a65fa28523` |

The test alias is tinybuilder- followed by 24 uppercase A characters.
The native preview exercises the shared wire serializer. GETs have empty
bodies. Template, tokenization and count retain the 4,096-byte bound.
The label-specific check rejects 2,440 chat bytes. No numeric limit changes.

## Decision after review

Propose one read-only completion only after independent review, a fresh
label-specific binding, refreshed static and host preflight, and separate
explicit consent. Keep the same pinned static RPC-free CPU server, Qwen
model, authenticated loopback, template, 4,096 context, one slot, greedy
temperature zero, seed 1 and 16-token ceiling. Preserve the original
memory, deadline, cancellation, ownership and cleanup gates. Require fresh
alias normalization, exact rendered bytes, all ordered IDs and input count
before generation. No actions, retries, old approval or historic marker reuse.

- **Pass** would demonstrate correct five-fact selection under this protocol.
- **Failure** could distinguish selection, format, termination or response
  compatibility using bounded categories. Infrastructure failures remain separate.
- **Neither outcome** demonstrates autonomous navigation, general coding
  ability or production readiness. A shorter answer offers headroom without
  guaranteeing accuracy. The input representation also changed and the
  original response is unavailable, so success cannot explain the first rejection.

## Consumed result · 2026-12-23

The sections above describe the pre-run freeze. At reviewed source
`a6cf3056b7fb3365d1b8c7621fab736d790afb9b`, authorized attempt
`7b546960c2a0452280f267467bab0039` was consumed exactly once.
Authenticated template, rendered bytes, all 636 ordered IDs and input
count passed. The completion returned HTTP 200. One standard choice
finished with `stop`, but the bounded validator classified its content as
`malformed`. Result `response_rejected`, exit 1. No raw answer was retained.
Semantic correctness is unknown. This does not explain the numeric rejection
or show that changing model size would help.

Elapsed 4,803 ms, peak sampled tree working set 1,887,858,688 bytes
(1.76 GiB), minimum available 5,202,280,448 bytes. The supervisor forced
owned shutdown, joined, closed the empty Job and released the listener.
Independent observation confirmed no residual owned listener or process
and no external forced stop. Preserve both spent attempts and all original
records, reservations, markers and evidence. No retry.

| Private evidence | SHA-256 |
| --- | --- |
| stdout | `809834f3176350df5caf13c6d82425e06cae73e89c5fa58ac90a500897a72f0f` |
| observation | `dd851cf06931c4df19c40d65b8a645f04c77afc9a0433cc7600b7e4e1dc800aa` |
| stderr | `f1d7a97445b6ad3edaba0ae527e37768d1a3f2abe43ee76f930a11328afe0c4` |
