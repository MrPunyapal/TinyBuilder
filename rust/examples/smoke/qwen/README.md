# Qwen chat template fixture and A.3 review notes

The test-only [fixture](chat_template.jinja) is the unmodified UTF-8 value
of GGUF metadata key `tokenizer.chat_template` in
[Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF, revision f86cb2c](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF/blob/f86cb2c1fa58255f8052cc32aeede1b7482d4361/qwen2.5-coder-1.5b-instruct-q4_k_m.gguf).
The Qwen team's template is covered by [Apache-2.0](LICENSE-APACHE).
The model SHA-256 is `cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046`.
Preserve LF line endings. Tests treat these bytes as data and never run Jinja.

## Windows development evidence

A.2 on `eff6bd8da4b594c941941635b9bede1eff8a5964` recorded HTTP 200 and
`properties / validate / chat template`. That report had no value, type,
byte count or digest for the field. The first attempt retained even less
information. Neither experiment established a successful completion.

| Boundary | Bytes | SHA-256 |
| --- | ---: | --- |
| Embedded GGUF and development record | 2509 | `d5495a1e5db0611132a97e46a65dbb64a642a499421228b9c8b93229097fa9a4` |
| Expected decoded b12658 properties string | 2508 | `4e9918361c284a93880606d182d64da6a9fe97cdc1f5c5a78c1c8840444246fc` |

The second identity comes from [pinned llama.cpp b12658](https://github.com/ggml-org/llama.cpp/tree/03813c56e47f6cd7a9b9bc2ad8edcebed88ce342)
Jinja handling of the one terminal LF. Only the test derives it from the
fixture. Development verifies the embedded pin and full identity before
supplying the effective pin to the supervisor. The wire check hashes the
decoded string unchanged. Strict and synthetic callers retain their own
pins. Runtime confirmation remains open.

## Linux cloud feasibility

This driver requires Windows x64, a Windows CPU archive and manifest,
Windows token and System32 checks, Job supervision and Windows TCP ownership
and resource telemetry. The private Windows artifacts and launch approval
cannot establish cloud custody or Linux equivalents. No Linux runtime
identity or equivalent supervisor was qualified. No Linux execution or
parity claim is part of this change.
