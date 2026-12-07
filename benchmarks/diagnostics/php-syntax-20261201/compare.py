import json
from pathlib import Path
from statistics import median
import sys

from benchmarks import php_independent_cases, php_lexer_confirmation_cases
from benchmarks.excerpt_confirmation_measure import snapshot
from benchmarks.identity import sha256_file
from benchmarks.multi_region_measure import check, compare_payload, payload_sha256, probe
from benchmarks.php_upstream_measure import ARMS, inventory_digest, owner_outcome, read_sources

scratch, old_source, new_source = map(Path, sys.argv[1:])
names = ["original", "baseline", "header", "attribute", "interpolation", "header-attribute-interpolation"]
labs = {name: scratch / (("baseline" if name == "original" else name) + ".exe") for name in names}
flags = {name: (() if name == "original" else
                 (*ARMS["namespace"], "--byte-budget-php", "--lex-php", "--rank-byte-php-owner"))
         for name in names}
assert all(file.is_file() for file in labs.values())
report = {"sha256": {name: sha256_file(lab) for name,lab in labs.items()}, "cohorts": {}}
for module, root in [(php_independent_cases, old_source), (php_lexer_confirmation_cases, new_source)]:
    rows = []
    for name in module.PINS:
        repository = root / name
        before = snapshot(repository)
        assert inventory_digest(before) == module.TREE_SHA256[name]
        sources = read_sources(repository, before)
        for case, target in module.tasks(name):
            arms = {}
            for i in range(3):
                shift = (len(rows) + i) % len(names)
                for arm in names[shift:] + names[:shift]:
                    arms.setdefault(arm, []).extend(probe(labs[arm], repository, case.prompt, flags[arm]))
            results = {}
            for arm,samples in arms.items():
                scored = check(samples[0], case, sources)
                fp = payload_sha256(compare_payload(samples[0]))
                assert all(payload_sha256(compare_payload(sample)) == fp for sample in samples)
                resolution = samples[0].get("php_resolution", {})
                outcome, wrong = owner_outcome(case, target, resolution)
                complete = all(scored["delivered"]) and (target is None or outcome == "exact_owner")
                results[arm] = {"delivered": scored["delivered"], "outcome": outcome,
                                "complete": complete, "wrong": wrong, "violations": scored["violations"],
                                "payload_sha256": fp, "elapsed_us": [s["elapsed_us"] for s in samples]}
            rows.append({"case": case.name, "repository": name, "family": case.family, "arms": results})
        assert snapshot(repository) == before
    for arm in names:
        group = [r["arms"][arm] for r in rows]
        print(module.__name__, arm, sum(x["complete"] for x in group),
              sum(all(x["delivered"]) for x in group),
              round(median(median(x["elapsed_us"]) for x in group), 1),
              sum(len(x["violations"]) + x["wrong"] for x in group), flush=True)
    report["cohorts"][module.__name__] = rows
(scratch / "syntax-ablation.json").write_text(json.dumps(report, separators=(",", ":"))+"\n",encoding="utf-8")
