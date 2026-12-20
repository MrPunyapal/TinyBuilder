from hashlib import sha256
import json
from pathlib import Path
from statistics import median
import sys

from benchmarks.excerpt_confirmation_measure import snapshot
from benchmarks.multi_region_measure import compare_payload, payload_sha256, probe
from benchmarks.php_upstream_cases import tasks
from benchmarks.php_upstream_corpus import TREE_SHA256
from benchmarks.php_upstream_measure import ARMS, inventory_digest

scratch = Path(sys.argv[1])
root = Path(sys.argv[2])
binaries = {n: scratch / f"{n}.exe" for n in ("frozen", "mask_candidate")}
archived = json.loads(Path("benchmarks/results/2026-11-30-php-method-bytes-upstream-1.json").read_text())
expected = {(r["repository"], r["case"], r["required"][0]["path"]): r["arms"]["byte_methods"]["payload_sha256"]
            for r in archived["cases"]}
assert len(expected) == len(archived["cases"])
arms = {
    "original": (binaries["frozen"], ()),
    "byte_methods": (binaries["frozen"], (*ARMS["namespace"], "--byte-budget-php")),
    "mask_candidate": (binaries["mask_candidate"], (*ARMS["namespace"], "--byte-budget-php")),
}
sweeps = []
for offset in range(3):
    rows = []
    for name, pin in TREE_SHA256.items():
        project = root / name
        before = snapshot(project)
        assert inventory_digest(before) == pin
        for case, _ in tasks(name):
            series = {arm: [] for arm in arms}
            for repeat in range(3):
                order = tuple(arms)
                shift = (offset + len(rows) + repeat) % len(order)
                for arm in order[shift:] + order[:shift]:
                    lab, flags = arms[arm]
                    series[arm].extend(probe(lab, project, case.prompt, flags))
            assert all(len(batch) == 9 for batch in series.values()), case.name
            digests = {arm: sorted({payload_sha256(compare_payload(s)) for s in batch}) for arm, batch in series.items()}
            peak_rss = {arm: max((s["peak_rss_bytes"] for s in batch if s["peak_rss_bytes"] is not None), default=None) for arm, batch in series.items()}
            rows.append({"case": case.name, "repository": name,
                         "required_path": case.required[0].path,
                         "parity": digests["mask_candidate"] == digests["byte_methods"] == [expected[name, case.name, case.required[0].path]],
                         "digests": digests, "peak_rss_bytes": peak_rss,
                         "timings_us": {a: [s["elapsed_us"] for s in batch] for a, batch in series.items()}})
        assert snapshot(project) == before
    medians = {}
    for name in ["overall", *TREE_SHA256]:
        subset = [r for r in rows if name == "overall" or r["repository"] == name]
        medians[name] = {arm: median(median(r["timings_us"][arm]) for r in subset) for arm in arms}
    sweeps.append({"order_offset": offset, "medians_us": medians, "cases": rows})
    print(offset, "parity", sum(r["parity"] for r in rows), "/", len(rows), medians, flush=True)
report = {"sha256": {n: sha256(p.read_bytes()).hexdigest() for n, p in binaries.items()}, "sweeps": sweeps}
(scratch / "mask_comparison.json").write_text(json.dumps(report, separators=(",", ":")) + "\n", encoding="utf-8")
