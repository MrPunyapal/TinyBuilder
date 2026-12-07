from pathlib import Path
from statistics import median
import json
import sys
from benchmarks.php_lexer_confirmation_cases import tasks, TREE_SHA256
from benchmarks.excerpt_confirmation_measure import snapshot
from benchmarks.identity import sha256_file
from benchmarks.multi_region_measure import probe, compare_payload, payload_sha256
from benchmarks.php_upstream_measure import ARMS, inventory_digest

b, source_root = map(Path, sys.argv[1:])
root = source_root / "math"
inventory=snapshot(root)
assert inventory_digest(inventory)==TREE_SHA256["math"]
common=(*ARMS["namespace"],"--byte-budget-php")
a={"original":("baseline.exe",()),"prototype":("brick-masks.exe",(*common,"--lex-php")),
   "integrated":("integrated.exe",(*common,"--php-retrieval-v2"))}
report={"sha256":{k:sha256_file(b/p) for k,(p,_) in a.items()},"sweeps":[]}
for offset in range(3):
    rows=[]
    for case,_ in tasks("math"):
        groups={k:[] for k in a}
        for repeat in range(3):
            order=list(a)
            shift=(offset+len(rows)+repeat)%len(order)
            for k in order[shift:]+order[:shift]:
                path,flags=a[k]
                groups[k].extend(probe(b/path,root,case.prompt,flags))
        fp={k:{payload_sha256(compare_payload(x)) for x in samples} for k,samples in groups.items()}
        assert all(len(x)==1 for x in fp.values()) and fp["prototype"]==fp["integrated"]
        rows.append({"case":case.name,"timings_us":{k:[x["elapsed_us"] for x in v] for k,v in groups.items()},
                     "payload_sha256":{k:next(iter(v)) for k,v in fp.items()}})
    medians={k:median(median(row["timings_us"][k]) for row in rows) for k in a}
    report["sweeps"].append(dict(offset=offset,medians_us=medians,cases=rows))
    print(offset,medians,flush=True)
assert snapshot(root)==inventory
(b/"brick-paired.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
