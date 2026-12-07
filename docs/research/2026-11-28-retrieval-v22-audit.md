# Retrieval v2.2 methodology audit

This is a Markdown synthesis of the
[independent audit](https://chatgpt.com/g/g-p-6b06ecc405488191ba47407bedcce945-tinybuilder/c/6b0a8d6a-0f30-83ec-880e-bd75e28822fb).
The audit reviewed the published confirmation and multi-edit design. It
did not run the experiment or verify the pinned Rust implementation.

Use 12 fresh tasks across at least four lineages. Include distant
same-file code, documentation, mixed evidence, and single-region and
short-file controls. Freeze cases and expected spans before comparing
arms. HQ retained original normalized, identifier alignment and one
bounded split candidate for the published comparison. A separate
one-region diagnostic can check the candidate's fallback against
identifier alignment.

Require the delivered bytes to match the original source coordinates.
Count a required span only if the union of verified intervals covers it.
An omitted gap, repeated duplicate, wrong-file match or partial line
cannot add credit. Check ordered paths, file scope, unchanged source,
UTF-8 and CRLF handling, explicit truncation, region counts, and actual
serialized metadata and separator costs. Returned paths alone do not
prove an absence of unauthorized internal reads.

Rotate arm order and use three process starts with three timed calls
apiece. Report case medians, p95 and memory. The proposed development
gate is at least 90% span recall, improved distant complete tasks, no
documentation or control regression, zero observed scope or budget
violations, and at most 20% median latency overhead. Keep failed trials
in the denominator. A positive development run can justify independent
confirmation. A missed gate keeps the prototype optional and leaves
the baseline in place.
