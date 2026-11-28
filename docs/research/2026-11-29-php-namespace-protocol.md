# PHP namespace lookup protocol

Compare original normalized, frozen scoped PHP, and a namespace-aware
lab arm across five independently laid out authored source lineages.
Freeze fixtures and scorer before executing the probe. Score explicit
namespace and global lookups, same-name ambiguity, direct methods,
unsupported aliases and inherited methods, braced namespaces, and
ordinary short-file controls separately. Positive recall includes only
resolved and intentionally ambiguous requests. The other controls test
safe fallback. The comparison covers selected files and stops at the
existing file and source limits.

Run three rotated sweeps and retain all results. Require at least 90%
positive task and span recall, every expected resolution state and
candidate path, preserved controls, exact emitted bytes and scope checks,
and at most 20% median overhead versus original normalized in each sweep.
Keep earlier gates and evidence. These local source-only measurements
do not qualify general PHP semantics.

After the first sweeps, review added an explicit ranked-file scope marker
and separated verified candidate identity from excerpt delivery. The frozen
final scorer requires the marker and the evidence flag for positive fixture
cases. The overlong and outside-context controls run in Rust tests. Preserve
the initial sweeps and repeat the same corpus three times for the final arm.
