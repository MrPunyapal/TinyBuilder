# Single local intent pilot preparation

One owner-authorized attempt on the held-out ChoreItem request. The
existing Qwen2.5-Coder-1.5B-Instruct Q4_K_M GGUF
`29d8c98fa6b098e200069bfb88b9508dc3e85586d20cba59f8dda9a808165104`
and already-reviewed static CPU-only b12658 executable
`3bfdc76d25ce2a4a26327a14879616a8b07355fb45fcb9a892303535550a0a10`
were copied and rehashed. The model is not downloaded and RPC and dynamic
backend discovery remain disabled in the pinned binary.

The reviewed static llama.cpp library was used with vocabulary-only mode
(no context or weight inference) to tokenize the exact new rendered chat.
It matched the complete prior anchored-proposal control vector first.
New prompt: 404 ordered tokens, rendered digest
`3ad411babf5568f8a328251e0e6ab78ffc05c5f69d3101b983e98578f9fef485`.
The ordered IDs are pinned at `rust/examples/intent_pilot/ids.json`.
Maximum generation 1024, fixed temperature zero and seed 1, context 4096.
The exact original request digest is
`007addbd353c696f9483184a8f4bd1ff7ac6c6f2c99e9d4d0b3118aaa38cc9ba`.

The lab executable reuses the earlier suspended-child assignment, Job Object
tree cleanup, resource monitoring, cancellation, authenticated owned-loopback
client and strict response decoder; the source of those helpers is unchanged.
Ordinary builds are unarmed. The live binary requires a fresh exact record,
source and driver hash, exclusive reservation, standard-user token, locked
single-link local copies, minimum 6 GiB available before spawn, and a
one-attempt marker consumed before startup. The preflight verifies template,
rendered prompt, all token IDs and token count before one completion.
The new completion adapter uses the same strict proposal validator as the
product's review-only command, then compares the inert canonical spec with
the frozen independent oracle only after successful process-tree cleanup.
The oracle is never part of the model request. No app or PHP is executed,
no retry, no model-generated source is applied or published.
The connected Windows session is not an OS sandbox.
