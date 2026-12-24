# Tool-first Laravel intent adapter: model-free milestone

Status: **implemented, model-free only**. This experiment is a bridge from a
plain-English user request to the already verified deterministic CRUD builder.
It is not a general coding model or an automatically applied edit.

## Boundary

- `laravel-intent --prompt TEXT --migration TIMESTAMP` prepares a bounded,
  local llama.cpp-style request (temperature zero, non-streaming, max 1024
  completion tokens, fixed grammar, no tools or app context). It does not
  start a runtime. The caller supplies the migration timestamp.
- `--response FILE` imports a raw chat-completion envelope. The strict Rust
  decoder requires a single assistant text choice that stopped normally.
  Malformed, refused, unsupported, truncated, non-text and unsafe proposals
  do not yield a spec. No raw failed proposal is printed.
- A canonical spec is emitted to stdout only; human review is required.
  `laravel-plan` remains a separate preview/export operation. It can only
  export a new directory. The adapter cannot apply files, run PHP, read a
  project's contents, or execute code.
- Syntax and resource safety validation cannot establish semantic faithfulness
  to the user's task. Imported response origin, prompt correspondence and
  provider-reported finish metadata are not authenticated.

## Observations

The full Rust all-target suite on existing Windows passed 349 tests, with
three intentionally ignored; the native package smoke passed. The
scripted-response tests use human-authored fixture responses, not model
outputs. Three scripted responses reproduced the complete, previously
independently tested Laravel resource bundles byte for byte (13 PHP/Blade
files plus plans). Negative tests cover duplicate keys, unknown fields,
wrong types, password fields, path traversal, reserved tables, unsupported
field kinds, excessive lengths, injected migration identity, oversized
input, missing/invalid finish reason, multiple choices and tool calls.

The exact GBNF grammar (SHA-256
`884f481cc7f53b93f9d4506f151dd51c7c1d8a7fc8041480473b6a9a4643de49`)
was accepted by the native llama.cpp b12658 parser with the previously
reviewed RPC-disabled static build (source commit
`03813c56e47f6cd7a9b9bc2ad8edcebed88ce342`). The harness
`tool-first-intent-grammar-check.cpp` exercised three positive and seven
negative syntax controls against the native grammar state machine, using
no vocab, model, server, prompt tokenization or inference. This qualifies
syntax parsing only, not the server's chat API or local model accuracy.
No model run, downloads, paid service, candidate PHP execution or release
occurred.

## Predeclared next experiment

One fresh held-out prompt in `evidence/tool-first-laravel-intent/pilot.json`
defines a bounded owner-scoped chore tracker. The prepared request is frozen in the sibling request.json, SHA-256 007addbd353c696f9483184a8f4bd1ff7ac6c6f2c99e9d4d0b3118aaa38cc9ba. Before any inference, bind the model and runtime identities, rendered chat template,
input token IDs, token budget, process checks and one-attempt policy. Do
not run a model merely because this document is present.

Score the exact response once: transport and complete stop; strict acceptance
or explicit unsupported; independently check every required field and
nullable/length constraint, identity and UI flag. Record each independently,
not just JSON parse. A valid but wrong intent is a semantic failure. An
unsupported answer on this representable task is a failure to solve it.
Only an exactly correct canonical spec can proceed to deterministic output
comparison; independently compare its generated plan against an oracle
authored separately from the model response. Existing Laravel tests qualify
previous fixed templates, not the novel model result. Do not apply or execute
model-derived files automatically. Any live attempt requires distinct owner
authorization and approved runtime containment.
