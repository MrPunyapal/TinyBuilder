# Windows developer PC check, 2026-12-22

[Run 50660021623](https://github.com/MrPunyapal/TinyBuilder/actions/runs/50660021623)
at ef73d889312cde411028af8ced3fbc9fdf89445d, artifact 17379897690.
The Windows x64 inner ZIP matched the supplied SHA-256
`94dc744a0b8720e9e03da07a160fe54ca2d86a30ac92d3bc803b833e16d4e59f`.
Archive checks and extracted inventory matched. The build manifest came
from that ZIP, so this provides consistency evidence only.

On an existing Windows 11 x64 developer PC, version, isolated first launch,
explicit absolute runtime inventory, read, search, inspect and interactive
TUI /cat, /search and /quit worked without a model. Plain doctor skipped
runtime checks and CLI source display escaped the CR in CRLF. A separate
debug build bound to the same manifest found the adjacent b12359 runtime
from another working directory, passed the native smoke and rejected both
a missing directory and an altered manifest. The original ZIP is unchanged.

## Next experiment, pending approval

Keep the package model-free. The product inference gate admits b12359 only.
That code path is not qualification. The prior connected A.4 result covered
one fixed no-tools request and required forced job cleanup with zero
remaining processes and the listener released. It did not test repository
grounding. Preserve that attempt and all earlier failures.

Keep b12658 as a Windows CPU lab candidate only. Rechecked the existing
`llama-b12658-bin-win-cpu-x64.zip` SHA-256
`4d4d84a55dc6cf47ae22b3ff8b933b2f889e98452977924cf17dc409b620b6a8`,
manifest, 27 files and Qwen2.5-Coder 1.5B Q4_K_M against the
[prior review](2026-12-15-review-corrections.md) and
[lab pins](../../rust/examples/smoke/identity.rs). No runtime or model
was loaded. No claim of current advisory clearance.

Before requesting a fresh attempt, refresh the advisory and DLL loader
review for source 03813c56e47f6cd7a9b9bc2ad8edcebed88ce342 and the exact
archive, confirm publisher provenance and licenses, and review a separate
fixture and prompt identity. Do not reuse the consumed A.4 authorization.
Use native deterministic retrieval over a synthetic repository with a
distinctive constant and a decoy. Require the exact value and source path
in one bounded response. Keep the existing authenticated loopback,
ownership, deadline, output and cleanup controls. No tools, project writes
or retry. Record answer accuracy separately from shutdown and containment.
Even success would leave product integration and package review pending.
