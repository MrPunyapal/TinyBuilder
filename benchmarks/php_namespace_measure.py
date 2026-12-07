"""Score exact PHP owner resolution and ambiguity in existing checked files."""

import argparse
from dataclasses import asdict
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from .excerpt_confirmation_measure import snapshot, summarise
from .identity import sha256_file
from .multi_region_measure import check, compare_payload, payload_sha256, probe
from .php_scope_measure import ARMS as SCOPED_ARMS
from . import php_namespace_cases, php_owner_rank_cases

ARMS = {"original": (), "scoped": SCOPED_ARMS["combined"],
        "namespace": (*SCOPED_ARMS["combined"], "--namespace-php")}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lab", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--order-offset", type=int, choices=(0, 1, 2), default=0)
    parser.add_argument("--rank-corpus", choices=("development", "confirmation"))
    args = parser.parse_args()
    arms_to_run = ARMS
    fixture_module = php_namespace_cases
    if args.rank_corpus:
        fixture_module = php_owner_rank_cases
        arms_to_run = {"original": ARMS["original"], "namespace": ARMS["namespace"],
                       "owner_rank": (*ARMS["namespace"], "--rank-php-owner")}
    candidate = "owner_rank" if args.rank_corpus else "namespace"
    lab = args.lab.resolve(strict=True)
    rows = []
    unchanged = True
    with TemporaryDirectory() as tmp:
        fixtures = fixture_module.fixtures(args.rank_corpus) if args.rank_corpus else fixture_module.fixtures()
        for repo, sources, cases in fixtures:
            root = Path(tmp) / repo
            for path, text in sources.items():
                dest = root / path
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(text.encode("utf-8"))
            before = snapshot(root)
            for case in cases:
                order = tuple(arms_to_run)
                series = {arm: [] for arm in order}
                for repeat in range(3):
                    shift = (args.order_offset + len(rows) + repeat) % len(order)
                    for arm in order[shift:] + order[:shift]:
                        series[arm] += probe(lab, root, case.prompt, arms_to_run[arm])
                arms = {}
                for arm, samples in series.items():
                    if len(samples) != 9:
                        raise ValueError(f"Incomplete sample set for {case.name}/{arm}")
                    observed = check(samples[0], case, sources)
                    payload = compare_payload(samples[0])
                    if any(compare_payload(s) != payload for s in samples[1:]):
                        observed["violations"].append("unstable")
                    observed["timings_us"] = [s["elapsed_us"] for s in samples]
                    observed["peak_rss_bytes"] = max((s["peak_rss_bytes"] for s in samples
                                                      if s["peak_rss_bytes"] is not None), default=None)
                    observed["sha256"] = payload_sha256(payload)
                    arms[arm] = observed
                resolution = series[candidate][0].get("php_resolution", {})
                candidates = tuple((x["path"], x["owner"]) for x in resolution.get("candidates", []))
                candidate_files = tuple(f["path"] for f in arms[candidate]["files"])
                if not args.rank_corpus:
                    scoped_files = {f["path"] for f in arms["scoped"]["files"]}
                    if not set(candidate_files) <= scoped_files:
                        arms[candidate]["violations"].append("new_path")
                comparator = "namespace" if args.rank_corpus else "scoped"
                if case.resolution is None:
                    passed = not resolution and arms[candidate]["sha256"] == arms[comparator]["sha256"]
                else:
                    passed = (resolution.get("status") == case.resolution and
                              resolution.get("scope") == "ranked_checked_files" and
                              sorted(candidates) == sorted(case.candidates) and
                              all(arms[candidate]["delivered"]))
                    if candidates:
                        passed &= candidate_files == tuple(path for path, _ in candidates)
                        passed &= all(x.get("evidence_included") is True for x in resolution["candidates"])
                        passed &= all(x["method"] == case.prompt.rstrip(".?").split("::")[-1]
                                      for x in resolution["candidates"])
                row = {"case": case.name, "family": case.family, "passed": passed,
                       "resolution": resolution, "required": [asdict(span) for span in case.required],
                       "expected_candidates": case.candidates, "arms": arms}
                if args.rank_corpus:
                    row["reference_resolution"] = series["namespace"][0].get("php_resolution", {})
                    if case.resolution in (None, "unresolved"):
                        row["control_unchanged"] = arms[candidate]["sha256"] == arms["namespace"]["sha256"]
                rows.append(row)
            unchanged &= before == snapshot(root)

    summary = {arm: summarise(rows, arm) for arm in arms_to_run}
    buckets = {family: [r for r in rows if r["family"] == family]
               for family in sorted({r["family"] for r in rows})}
    outcomes = {family: [sum(r["passed"] for r in group), len(group)] for family, group in buckets.items()}
    positive = buckets.get("single_in_context", []) + buckets.get("ambiguous", [])
    for arm, metrics in summary.items():
        metrics.pop("complete_tasks")
        metrics["positive_tasks_with_all_spans"] = sum(all(r["arms"][arm]["delivered"]) for r in positive)
        metrics["positive_tasks"] = len(positive)
    span_hit = sum(sum(r["arms"][candidate]["delivered"]) for r in positive)
    span_total = sum(len(r["arms"][candidate]["delivered"]) for r in positive)
    overhead = (summary[candidate]["median_us"] / summary["original"]["median_us"] - 1) * 100
    gates = {"latency": overhead <= 20,
             "task_recall": 10 * sum(r["passed"] for r in positive) >= 9 * len(positive),
             "span_recall": 10 * span_hit >= 9 * span_total,
             "exact_resolution": all(r["passed"] for r in rows),
             "scope_budgets_and_stability": unchanged and all(not arm["violations"] for arm in summary.values())}
    report = {"lab_sha256": sha256_file(lab), "fixture_sha256": sha256_file(Path(fixture_module.__file__)),
              "source_unchanged": unchanged, "order_offset": args.order_offset,
              "summary": summary, "outcomes": outcomes, "positive_spans": [span_hit, span_total],
              "median_overhead_pct": overhead, "gate": gates, "cases": rows}
    if args.rank_corpus:
        gates["control_unchanged"] = all(r.get("control_unchanged", True) for r in rows)
        gates["retained_reference_spans"] = all(
            not before or after for r in rows for before, after in
            zip(r["arms"]["namespace"]["delivered"], r["arms"][candidate]["delivered"]))
        report["rank_corpus"] = args.rank_corpus
    with args.output.open("x", encoding="utf-8") as output:
        header = json.dumps({k: v for k, v in report.items() if k != "cases"}, indent=2).removesuffix("\n}")
        output.write(header + ',\n  "cases": [\n')
        output.write(",\n".join("    " + json.dumps(row, ensure_ascii=False) for row in rows))
        output.write("\n  ]\n}\n")
    print(json.dumps({k: v for k, v in report.items() if k != "cases"}))
    return int(not gates["scope_budgets_and_stability"])


if __name__ == "__main__":
    raise SystemExit(main())
