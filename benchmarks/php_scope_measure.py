"""Measure explicit owner lookup and right-edge PHP completion separately."""

import argparse
from dataclasses import asdict
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from .declaration_retrieval_cases import DeclarationCase
from .excerpt_confirmation_measure import snapshot, summarise
from .identity import sha256_file
from .multi_region_measure import check, compare_payload, payload_sha256, probe
from . import php_scope_cases

BASE = ("--region-limit", "3", "--declaration-pairs", "--reuse-source")
ARMS = {
    "original": (),
    "reused": BASE,
    "scope": (*BASE, "--scoped-php"),
    "boundary": (*BASE, "--complete-php-edge"),
    "combined": (*BASE, "--scoped-php", "--complete-php-edge"),
}


def overlaps(span, files):
    return any(file["path"] == span.path and any(start <= span.last and end >= span.first
                                                for start, end in file["regions"])
               for file in files)


def score(lab, corpus, rotation):
    rows = []
    unchanged = True
    order = tuple(ARMS)
    with TemporaryDirectory() as tmp:
        for repo, sources, cases in php_scope_cases.fixtures(corpus):
            root = Path(tmp) / repo
            for path, text in sources.items():
                dest = root / path
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(text.encode("utf-8"))
            before = snapshot(root)
            for case in cases:
                series = {arm: [] for arm in order}
                for repeat in range(3):
                    start = (rotation + len(rows) + repeat) % len(order)
                    for arm in order[start:] + order[:start]:
                        series[arm].extend(probe(lab, root, case.prompt, ARMS[arm]))
                outcomes = {}
                for arm, samples in series.items():
                    if len(samples) != 9:
                        raise ValueError(f"Missing samples for {case.name}/{arm}")
                    current = check(samples[0], case, sources)
                    payload = compare_payload(samples[0])
                    if any(compare_payload(sample) != payload for sample in samples[1:]):
                        current["violations"].append("unstable")
                    if arm != "original":
                        paths = lambda files: [(f["path"], f["complete"]) for f in files]
                        if paths(current["files"]) != paths(outcomes["original"]["files"]):
                            current["violations"].append("file_order_or_completeness")
                    current["timings_us"] = [s["elapsed_us"] for s in samples]
                    current["peak_rss_bytes"] = max((s["peak_rss_bytes"] for s in samples
                                                     if s["peak_rss_bytes"] is not None), default=None)
                    current["payload_sha256"] = payload_sha256(payload)
                    current["distractors"] = sum(overlaps(span, current["files"]) for span in case.distractors)
                    outcomes[arm] = current
                rows.append({"case": case.name, "repository": repo, "family": case.family,
                             "required": [asdict(s) for s in case.required], "arms": outcomes})
            unchanged &= before == snapshot(root)
    return rows, unchanged


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lab", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--corpus", choices=("development", "confirmation"), required=True)
    parser.add_argument("--order-offset", type=int, choices=range(len(ARMS)), default=0)
    args = parser.parse_args()
    lab = args.lab.resolve(strict=True)
    cases, unchanged = score(lab, args.corpus, args.order_offset)
    summary = {arm: summarise(cases, arm) for arm in ARMS}
    quality = {}
    for arm, result in summary.items():
        quality[arm] = {
            "median_overhead_pct": (result["median_us"] / summary["original"]["median_us"] - 1) * 100,
            "retained_reference_spans": all(not before or after for case in cases
                                            for before, after in zip(case["arms"]["reused"]["delivered"],
                                                                     case["arms"][arm]["delivered"])),
            "distractor_overlaps": sum(case["arms"][arm]["distractors"] for case in cases),
            "matched_short_controls": sum(case["arms"][arm]["payload_sha256"] ==
                                          case["arms"]["reused"]["payload_sha256"]
                                          for case in cases if case["family"] == "short"),
        }
    after, detail = summary["combined"], quality["combined"]
    gates = {
        "scope_budgets_stable": unchanged and all(not arm["violations"] for arm in summary.values()),
        "complete_task_recall": 10 * after["complete_tasks"] >= 9 * after["tasks"],
        "required_span_recall": 10 * after["required_spans_delivered"] >= 9 * after["required_spans"],
        "latency": detail["median_overhead_pct"] <= 20,
        "retention": detail["retained_reference_spans"],
        "distractors": detail["distractor_overlaps"] == 0,
        "short_controls": detail["matched_short_controls"] == sum(c["family"] == "short" for c in cases),
    }
    report = {"corpus": args.corpus, "order_offset": args.order_offset, "lab_sha256": sha256_file(lab),
              "fixture_sha256": sha256_file(Path(php_scope_cases.__file__)), "source_unchanged": unchanged,
              "summary": summary, "quality": quality, "gate": gates, "cases": cases}
    with args.output.open("x", encoding="utf-8") as stream:
        stream.write(json.dumps({k: v for k, v in report.items() if k != "cases"}, indent=2)[:-2])
        stream.write(',\n  "cases": [\n')
        stream.write(",\n".join("    " + json.dumps(case, ensure_ascii=False) for case in cases))
        stream.write("\n  ]\n}\n")
    print(json.dumps({k: v for k, v in report.items() if k != "cases"}))
    return int(not gates["scope_budgets_stable"])


if __name__ == "__main__":
    raise SystemExit(main())
