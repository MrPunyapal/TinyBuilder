import json
from hashlib import sha256
from pathlib import Path
from statistics import median
import subprocess
import sys
from benchmarks.multi_region_measure import compare_payload, payload_sha256
from benchmarks.php_upstream_cases import tasks
from benchmarks.php_upstream_measure import ARMS, TREE_SHA256, inventory_digest
from benchmarks.excerpt_confirmation_measure import snapshot

scratch = Path(sys.argv[1])
source = Path(sys.argv[2])
binaries = {name: scratch / ("profiled_read.exe" if name == "profiled" else "frozen.exe") for name in ("frozen", "profiled")}
arms = {
    "original": (),
    "aligned": ("--align-excerpts",),
    "shared_windows": ("--region-limit", "3", "--declaration-pairs", "--reuse-source", "--share-line-masks"),
    "namespace": ARMS["namespace"],
    "byte_methods": (*ARMS["namespace"], "--byte-budget-php"),
}
root = source / "collections"
before = snapshot(root)
assert inventory_digest(before) == TREE_SHA256["collections"]
rows = []
for case, _ in tasks("collections"):
    series = {arm: {mode: [] for mode in binaries} for arm in arms}
    for repeat in range(5):
        order = [(arm, mode) for arm in arms for mode in binaries]
        offset = (repeat + len(rows)) % len(order)
        for arm, mode in order[offset:] + order[:offset]:
            result = subprocess.run(
                [binaries[mode], "--project", root, "--strategy", "normalized",
                 *arms[arm], "--include-evidence", "--", case.prompt],
                capture_output=True, check=True, encoding="utf-8", timeout=30,
            )
            states = json.loads(result.stdout)
            samples = [tuple(int(x) for x in line.split()[1:]) for line in result.stderr.splitlines()
                       if line.startswith("STAGES ")]
            assert len(states) == 3 and len(samples) == (3 if mode == "profiled" else 0)
            series[arm][mode].extend(
                {"payload": payload_sha256(compare_payload(state)), "elapsed_us": state["elapsed_us"],
                 **({"stage_ns": samples[i]} if samples else {})}
                for i, state in enumerate(states)
            )
    for arm, variants in series.items():
        assert len({row["payload"] for batch in variants.values() for row in batch}) == 1, (case.name, arm)
    rows.append({"case": case.name, "trials": series})
assert before == snapshot(root)
report = {
    "sha256": {name: sha256(path.read_bytes()).hexdigest() for name, path in binaries.items()},
    "stage_names": ["rank_enumerate_resolve_read_score", "excerpt_resolve_read_score", "observer", "excerpt_resolve_read_decode"],
    "cases": rows,
}
(scratch / "profile_read.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
for row in rows:
    print(row["case"])
    for arm, variants in row["trials"].items():
        ref = median(s["elapsed_us"] for s in variants["frozen"])
        stage = [round(median(c)/1000) for c in zip(*(s["stage_ns"] for s in variants["profiled"]))]
        print(f" {arm}: frozen {ref}us, stage us {stage}")
