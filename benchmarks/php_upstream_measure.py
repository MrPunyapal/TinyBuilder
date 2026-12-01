"""Compare the frozen PHP rankers using already-pinned upstream files."""

import argparse
from dataclasses import asdict
from hashlib import sha256
import json
from pathlib import Path
from statistics import median

from .excerpt_confirmation_measure import snapshot, summarise
from .identity import sha256_file
from .multi_region_measure import check, compare_payload, payload_sha256, probe
from .php_namespace_measure import ARMS as NAMESPACE_ARMS
from .php_upstream_cases import tasks
from .php_upstream_corpus import PINS, TREE_SHA256, acquire_all

ARMS = {"original": (), "namespace": NAMESPACE_ARMS["namespace"],
        "owner_rank": (*NAMESPACE_ARMS["namespace"], "--rank-php-owner")}


def inventory_digest(inventory):
    return sha256(json.dumps(inventory, sort_keys=True, separators=(",", ":")).encode("utf-8")).hexdigest()


def read_sources(root, inventory):
    sources = {}
    for path in inventory:
        try:
            sources[path] = (root / path).read_bytes().decode("utf-8")
        except UnicodeDecodeError:
            continue
    return sources


def owner_outcome(case, target, resolution):
    candidates = resolution.get("candidates", [])
    if target is None:
        return "ordinary", False
    owner, method = target
    wrong = any((c["owner"], c["method"], c["path"]) != (owner, method, case.required[0].path)
                for c in candidates)
    if wrong:
        return "wrong_owner", True
    if resolution.get("status") != "single_in_context" or len(candidates) != 1:
        return "unresolved", False
    if not candidates[0].get("evidence_included"):
        return "evidence_omitted", False
    return "exact_owner", False


def measure(args, *, pins=PINS, tree_sha256=TREE_SHA256, task_cases=tasks, lexer_candidate=False):
    lab = args.lab.resolve(strict=True)
    rows, identities = [], {}
    immutable = True
    arms_to_run = ARMS | ({"byte_methods": (*ARMS["namespace"], "--byte-budget-php")}
                          if args.byte_methods else {})
    candidate_name = "byte_methods" if args.byte_methods else "owner_rank"
    reference_name = "namespace"
    if lexer_candidate:
        byte_flags = arms_to_run["byte_methods"]
        arms_to_run = {
            "original": (),
            "byte_methods": byte_flags,
            "lexical_php": (*byte_flags, "--lex-php"),
            "ranked_byte_methods": (*byte_flags, "--rank-byte-php-owner"),
            "lexical_ranked": (*byte_flags, "--lex-php", "--rank-byte-php-owner"),
        }
        candidate_name = "lexical_ranked"
        reference_name = "byte_methods"
    order = tuple(arms_to_run)
    for name, (repo, commit, license_id) in pins.items():
        root = (args.source_root / name).resolve(strict=True)
        before = snapshot(root)
        digest = inventory_digest(before)
        if digest != tree_sha256[name]:
            raise ValueError(f"Pinned source tree differs for {repo}")
        sources = read_sources(root, before)
        identities[name] = {"repository": repo, "commit": commit, "license": license_id,
                            "files": len(before), "tree_sha256": digest}
        for case, target in task_cases(name):
            if any(s.path not in sources or len(sources[s.path].splitlines()) < s.last for s in case.required):
                raise ValueError(f"Missing source span for {case.name}")
            series = {arm: [] for arm in order}
            for repeat in range(3):
                shift = (args.order_offset + len(rows) + repeat) % len(order)
                for arm in order[shift:] + order[:shift]:
                    series[arm].extend(probe(lab, root, case.prompt, arms_to_run[arm]))
            arms = {}
            for arm, samples in series.items():
                if len(samples) != 9:
                    raise ValueError(f"Missing probe samples for {case.name}/{arm}")
                measured = check(samples[0], case, sources)
                payload = compare_payload(samples[0])
                if any(compare_payload(sample) != payload for sample in samples[1:]):
                    measured["violations"].append("unstable")
                resolution = samples[0].get("php_resolution", {})
                outcome, wrong = owner_outcome(case, target, resolution)
                measured.update(
                    resolution=resolution, outcome=outcome, wrong_owner=wrong,
                    timings_us=[s["elapsed_us"] for s in samples],
                    peak_rss_bytes=max((s["peak_rss_bytes"] for s in samples
                                        if s["peak_rss_bytes"] is not None), default=None),
                    payload_sha256=payload_sha256(payload),
                )
                arms[arm] = measured
            rows.append({"case": case.name, "repository": name, "family": case.family,
                         "required": [asdict(span) for span in case.required], "arms": arms})
        immutable &= before == snapshot(root)
    summary = {arm: summarise(rows, arm) for arm in order}
    owners = [row for row in rows if row["family"] == "owner"]
    ordinary = [row for row in rows if row["family"] == "ordinary"]
    quality = {}
    for arm in order:
        hits = summary[arm]
        qualified = [r["arms"][arm] for r in owners]
        quality[arm] = {
            "owner_tasks_complete": sum(q["outcome"] == "exact_owner" and all(q["delivered"]) for q in qualified),
            "owner_tasks": len(qualified),
            "ordinary_tasks_complete": sum(all(r["arms"][arm]["delivered"]) for r in ordinary),
            "ordinary_tasks": len(ordinary),
            "owner_outcomes": {name: sum(q["outcome"] == name for q in qualified)
                               for name in ("exact_owner", "evidence_omitted", "unresolved", "wrong_owner")},
            "median_overhead_pct": 100 * (hits["median_us"] / summary["original"]["median_us"] - 1),
        }
    candidate = summary[candidate_name]
    details = quality[candidate_name]
    complete = details["owner_tasks_complete"] + details["ordinary_tasks_complete"]
    gates = {
        "task_recall": 10 * complete >= 9 * len(rows),
        "required_span_recall": 10 * candidate["required_spans_delivered"] >= 9 * candidate["required_spans"],
        "wrong_owner": details["owner_outcomes"]["wrong_owner"] == 0,
        "latency": details["median_overhead_pct"] <= 20,
        "controls_preserved": all(r["arms"][candidate_name]["payload_sha256"] == r["arms"][reference_name]["payload_sha256"]
                                  for r in ordinary),
        "retained_reference_spans": all(not before or after for r in rows
                                        for before, after in zip(r["arms"][reference_name]["delivered"],
                                                                 r["arms"][candidate_name]["delivered"])),
        "scope_budgets_and_stability": immutable and all(not arm["violations"] for arm in summary.values()),
    }
    report = {"lab_sha256": sha256_file(lab), "order_offset": args.order_offset, "sources": identities,
              "source_unchanged": immutable, "summary": summary, "quality": quality, "gate": gates, "cases": rows}
    if args.byte_methods:
        per_project = {}
        for name in pins:
            cases = [r for r in rows if r["repository"] == name]
            timings = {arm: median(median(r["arms"][arm]["timings_us"]) for r in cases) for arm in order}
            per_project[name] = {"median_us": timings, "overhead_pct": 100 * (timings[candidate_name] / timings["original"] - 1)}
        report.update(candidate=candidate_name, per_project=per_project)
        gates["per_project_latency"] = all(p["overhead_pct"] <= 20 for p in per_project.values())
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", type=Path, required=True)
    parser.add_argument("--prepare-only", action="store_true")
    corpus = parser.add_mutually_exclusive_group()
    corpus.add_argument("--fresh-confirmation", action="store_true",
                        help="Use the first separately pinned PHP confirmation corpus")
    corpus.add_argument("--lexer-confirmation", action="store_true",
                        help="Use the pinned lexer confirmation corpus and ablations")
    parser.add_argument("--lexer-candidate", action="store_true",
                        help="Measure lexer and ranking changes separately and together")
    parser.add_argument("--byte-methods", action="store_true")
    parser.add_argument("--lab", type=Path)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--order-offset", type=int, choices=(0, 1, 2), default=0)
    args = parser.parse_args()
    if args.fresh_confirmation or args.lexer_confirmation:
        if args.fresh_confirmation:
            from . import php_independent_cases as fresh
        else:
            from . import php_lexer_confirmation_cases as fresh
        pins, tree_sha256, task_cases = fresh.PINS, fresh.TREE_SHA256, fresh.tasks
    else:
        pins, tree_sha256, task_cases = PINS, TREE_SHA256, tasks
    if args.prepare_only:
        acquire_all(args.source_root, pins)
        return 0
    if not (args.lab and args.output):
        parser.error("measurement requires --lab and --output")
    lexer_candidate = args.lexer_candidate or args.lexer_confirmation
    if (args.fresh_confirmation or lexer_candidate) and not args.byte_methods:
        parser.error("fresh confirmation and lexer evaluation require --byte-methods")
    report = measure(args, pins=pins, tree_sha256=tree_sha256, task_cases=task_cases,
                     lexer_candidate=lexer_candidate)
    if args.fresh_confirmation or args.lexer_confirmation:
        candidate = report["candidate"]
        report["gate"]["ordinary_original_spans_retained"] = all(
            not original or observed for row in report["cases"] if row["family"] == "ordinary"
            for original, observed in zip(row["arms"]["original"]["delivered"],
                                          row["arms"][candidate]["delivered"])
        )
    with args.output.open("x", encoding="utf-8") as output:
        header = json.dumps({k: v for k, v in report.items() if k != "cases"}, indent=2).removesuffix("\n}")
        output.write(header + ',\n  "cases": [\n')
        output.write(",\n".join("    " + json.dumps(row, ensure_ascii=False) for row in report["cases"]))
        output.write("\n  ]\n}\n")
    print(json.dumps({"summary": report["summary"], "quality": report["quality"], "gate": report["gate"]}))
    return int(not report["gate"]["scope_budgets_and_stability"])


if __name__ == "__main__":
    raise SystemExit(main())
