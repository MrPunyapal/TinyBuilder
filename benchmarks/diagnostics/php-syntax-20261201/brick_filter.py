from pathlib import Path
from statistics import median
import json
import sys
from benchmarks import php_lexer_confirmation_cases as corpus
from benchmarks.excerpt_confirmation_measure import snapshot
from benchmarks.identity import sha256_file
from benchmarks.multi_region_measure import check, compare_payload, payload_sha256, probe
from benchmarks.php_upstream_measure import ARMS, inventory_digest, owner_outcome, read_sources

scratch, sources_root = map(Path, sys.argv[1:])
labs = {"original": scratch/"baseline.exe", "multiline": scratch/"multiline.exe",
        "filter": scratch/"brick-filter.exe"}
flags = (*ARMS["namespace"], "--byte-budget-php", "--lex-php")
arm_flags = {"original": (), "multiline": flags, "filter": flags}
names = tuple(labs)
reports = []
for sweep in range(3):
    rows = []
    for project in (tuple(corpus.PINS) if sweep==0 else ("math",)):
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
    math = [r["arms"] for r in rows if r["project"]=="math"]
    mt = {a:median(median(r[a]["timings"]) for r in math) for a in names}
    print("sweep",sweep,"brick",mt,flush=True)
    if sweep==0:
        for arm in names:
            a=[r["arms"][arm] for r in rows]
            print(arm,sum(row["complete"] for row in a),sum(all(row["delivered"]) for row in a),
                  sum(len(row["violations"])+row["wrong"] for row in a),flush=True)
    reports.append(dict(sweep=sweep,brick_medians_us=mt,cases=rows))
(scratch / "brick-filter.json").write_text(json.dumps(
    dict(sha256={a:sha256_file(x) for a,x in labs.items()}, sweeps=reports),
    separators=(",",":"))+"\n",encoding="utf-8")
