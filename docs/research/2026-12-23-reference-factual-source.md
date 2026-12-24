# Fresh constrained reference-aware factual pilot — source readiness

Four fresh synthetic policy tasks E/F/G/H and the independent-in-time
oracle were frozen at `67d376ccd0e0c4de98e54d91cc7a3ffc04c80d3e` before
retrieval. They use the new reference-aware Laravel candidate frozen at
`c7328fb6b8f579f70d576eed2efcd96a4fdc4bc9`, not the production default.
The neutral flat lexical arm and new candidate share the exact task,
source corpus, three-file/1024-byte cap, response instructions, grammar,
same fixed 1.5B model, seed 1, temperature 0 and 16-token output cap.
No task was changed or excluded after retrieval measurement.

| Task | Arm | Packed source bytes | Input tokens (offline) | Both authoritative definitions | Rendered prompt SHA-256 |
|---|---|---:|---:|---|---|
| E | lexical | 808 | 309 | no | `abc542fe06853a5f97e890bd7d4b532d62c12562d6db3a555c81c716b436b068` |
| E | laravel-references | 727 | 295 | yes | `63d6540c58ce91430426f43e88df9261c95c4d18fdab2ebac729d128b4098a4a` |
| F | lexical | 816 | 294 | no | `8096ca8b9c4b6a43fcb1ab181f1c2cdb8ce95a91296e9615b49e399ade80e734` |
| F | laravel-references | 727 | 281 | yes | `58eabbda498f8b5cc504258dab43d007d6d04aadd7f054c7a7ab956a74888ba1` |
| G | lexical | 970 | 330 | no | `7545c60563db02ed9e6e616b2c27a6ed256aff77f30dd2906a38dc119d153c8f` |
| G | laravel-references | 982 | 347 | yes | `8b600fbe4c5f8304d897a0b56679ee667f34357a54bffe20d595393b143bf45b` |
| H | lexical | 983 | 330 | no | `2de979282acbc14adbaa832ec11b4224649c10bac7d27e1d432b8ef9131eee4e` |
| H | laravel-references | 998 | 347 | yes | `8cb4dcde32f0623f08208f67b8ac9ff88c4255f7a106e35608e3e123de34683d` |

All four pairs have a real retrieval contrast. The lexical arm has 0/4
complete source evidence and the reference-aware arm has 4/4. This is a fresh
synthetic source-coverage result, not a meaningful-answer result. Realized
context sizes differ despite the common cap; no claim of exactly matched
tokens. No inference or runtime launch occurred during construction.

The GBNF grammar permits all eight substantive combinations of allow/deny,
both/either and true/false, plus unknown. It does not depend on the oracle.
The verified local b12658 source's server-common.cpp reads the grammar field,
assigns it to chat-template inputs (line 1590), rejects simultaneously supplied
JSON schema and grammar and custom grammar plus tool calls. Its server-schema.cpp
uses it as user grammar (around lines 276–304). This establishes static API
support, not live compatibility; the actual new pilot remains unlaunched.

The complete [ordered tokenizer and request pins](../../rust/examples/reference_factual/pins.json)
were independently re-encoded directly from local 1.5B GGUF tokenizer metadata
(151,936 tokens, 151,387 merges, 5,931,783 metadata bytes; artifact SHA-256
`29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104`).
The offline ASCII Qwen2 pretokenization/BPE implementation exactly reproduced
all four previously runtime-verified ordered prompt vectors before constructing
the new eight vectors. Each chat body and tokenize payload is hash-pinned;
model aliases are normalized only for comparing the random owned alias.
The unarmed Rust preview revalidates each row and exact request serialization
against these pins without running a server.

A separate executable uses the existing CPU-only authenticated owned-process
lifecycle with mutually exclusive compile-time record/source binding, eight
fresh ca12 single-use IDs and exact order (E lexical/references; F reversed;
G lexical/references; H reversed). The existing model, runtime and exact
host safety/ownership/resource gates remain unchanged. This source milestone
contains no record, reserved ID, launch authority or consumed attempt.

Semantic scoring is finite and in memory: three component booleans with
correct/incorrect status, appropriate/missed abstention, or unassessable.
Grounded success additionally requires both exact authoritative whole files
in the packed source. A clean malformed or truncated output is unassessable,
not guessed; technical, identity, accounting or cleanup failure halts the
campaign. The driver retains categorical safe metrics only; the raw generated
text, even valid labels, is not written, printed, published, or sent to a grader.
The receipt gate rejects inconsistent categories and discards completion
fields on failure. No previous experiment or consumed marker was changed.

**23 focused unarmed model-free driver tests and two standalone preview tests
passed on Windows.** No model launch, binding, downloads, code execution or
Codex turns. Exact private binding and separate informed owner consent remain
required before up to eight sequential completions. This pilot cannot establish
general Laravel coding intelligence or a usable application-building workflow
by itself, and does not justify changing the shipped default or selecting 3B.
