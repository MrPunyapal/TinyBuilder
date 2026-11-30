import json
from pathlib import Path
from statistics import median
import subprocess
import sys

from benchmarks.excerpt_confirmation_measure import snapshot
from benchmarks.multi_region_measure import probe
from benchmarks.php_upstream_cases import tasks
from benchmarks.php_upstream_measure import TREE_SHA256, inventory_digest

scratch, root = map(Path, sys.argv[1:])
before = snapshot(root)
assert inventory_digest(before) == TREE_SHA256["collections"]
reports = []
for case, _ in tasks("collections"):
    outputs = probe(scratch / "frozen.exe", root, case.prompt, ("--align-excerpts",))
    resolved = [(root / row["path"]).resolve(strict=True) for row in outputs[0]["files"] if not row["complete"]]
    assert resolved and all(path.is_relative_to(root) for path in resolved)
    result = subprocess.check_output([scratch / "line_score_profile.exe", case.prompt, *resolved], encoding="ascii")
    first, *lines = result.splitlines()
    count, size = map(int, first.split())
    series = [list(map(int, line.split())) for line in lines]
    assert len(series) == 17
    print(case.name, size, count, [round(median(samples)/1000, 1) for samples in zip(*series)], flush=True)
    reports.append({"case": case.name, "paths": [path.relative_to(root).as_posix() for path in resolved],
                    "lines": count, "bytes": size, "samples_ns": series})
assert snapshot(root) == before
(scratch / "line_score_profile.json").write_text(json.dumps(
    {"order": ["line_loop", "normalize_and_emit", "complete_mask", "initial_filter_mask"], "cases": reports}, indent=2
) + "\n", encoding="utf-8")
