from pathlib import Path
from statistics import median
import json
import sys
from benchmarks import php_lexer_confirmation_cases, php_mask_confirmation_cases
from benchmarks.excerpt_confirmation_measure import snapshot
from benchmarks.identity import sha256_file
from benchmarks.multi_region_measure import check, compare_payload, payload_sha256, probe
from benchmarks.php_upstream_measure import ARMS, inventory_digest, owner_outcome, read_sources

arguments = sys.argv[1:]
fresh = "--fresh-mask" in arguments
compare_masks = fresh or "--compare-masks" in arguments
integrated = "--integrated" in arguments
if integrated and not compare_masks:
    raise SystemExit("--integrated requires --compare-masks or --fresh-mask")
corpus = php_mask_confirmation_cases if fresh else php_lexer_confirmation_cases
scratch, sources_root = map(Path, (arg for arg in arguments if arg not in {"--compare-masks", "--fresh-mask", "--integrated"}))
labs = {"original": scratch/"baseline.exe", "multiline": scratch/"multiline.exe",
        "filter": scratch/"brick-filter.exe"}
flags = (*ARMS["namespace"], "--byte-budget-php", "--lex-php")
if compare_masks:
    labs = {"original": labs["original"], "filter": labs["filter"], "masks": scratch/"brick-masks.exe"}
arm_flags = {arm: flags for arm in labs}
arm_flags["original"] = ()
if integrated:
    labs["masks"] = scratch / "integrated.exe"
    arm_flags["masks"] = (*flags[:-1], "--php-retrieval-v2")
names = tuple(labs)
reports = []
for sweep in range(3):
    rows = []
    for project in (tuple(corpus.PINS) if fresh or sweep==0 else ("math",)):
        root = sources_root/project
        before = snapshot(root)
        assert inventory_digest(before)==corpus.TREE_SHA256[project]
        sources = read_sources(root,before)
        for case, target in corpus.tasks(project):
            arms = {a:[] for a in names}
            for i in range(3):
                shift = (sweep+len(rows)+i)%len(names)
                for arm in names[shift:]+names[:shift]:
                    arms[arm].extend(probe(labs[arm],root,case.prompt,arm_flags[arm]))
            results = {}
            for arm, samples in arms.items():
                assert len(samples)==9
                scored = check(samples[0],case,sources)
                digest = payload_sha256(compare_payload(samples[0]))
                assert all(payload_sha256(compare_payload(s))==digest for s in samples)
                outcome, wrong = owner_outcome(case,target,samples[0].get("php_resolution",{}))
                results[arm] = dict(delivered=scored["delivered"], outcome=outcome,
                                    complete=all(scored["delivered"]) and (target is None or outcome=="exact_owner"),
                                    violations=scored["violations"], wrong=wrong, payload_sha256=digest,
                                    timings=[s["elapsed_us"] for s in samples])
            rows.append(dict(case=case.name, family=case.family, project=project, arms=results))
        assert before==snapshot(root)
    projects = dict.fromkeys(row["project"] for row in rows)
    medians = {}
    for project in projects:
        group = [row["arms"] for row in rows if row["project"] == project]
        medians[project] = {arm: median(median(row[arm]["timings"]) for row in group)
                            for arm in names}
    print("sweep", sweep, medians, flush=True)
    if sweep==0:
        for arm in names:
            a=[r["arms"][arm] for r in rows]
            print(arm,sum(row["complete"] for row in a),sum(all(row["delivered"]) for row in a),
                  sum(len(row["violations"])+row["wrong"] for row in a),flush=True)
    reports.append(dict(sweep=sweep,medians_us=medians,cases=rows))
(scratch / ("mask-fresh.json" if fresh else "brick-masks.json" if compare_masks else "brick-filter.json")).write_text(json.dumps(
    dict(sha256={a:sha256_file(x) for a,x in labs.items()}, sweeps=reports),
    separators=(",",":"))+"\n",encoding="utf-8")
