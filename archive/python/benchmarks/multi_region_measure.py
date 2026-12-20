"""Compare frozen single-region arms with one bounded split-region arm."""

import argparse
from dataclasses import asdict
from hashlib import sha256
import json
from pathlib import Path
from statistics import median
import subprocess
from tempfile import TemporaryDirectory

from .excerpt_confirmation_measure import FILE_BYTE_LIMIT, FILE_LIMIT, snapshot, summarise
from .identity import sha256_file
from . import declaration_retrieval_cases, multi_region_cases, multi_region_confirmation_cases, php_line_mask_cases


ARMS = {"original": (), "aligned": ("--align-excerpts",), "regions": ("--region-limit", "3")}


def check(first, case, sources):
    violations, evidence, files = [], {}, []
    if len(first["files"]) > FILE_LIMIT:
        violations.append("file_limit")
    for item in first["files"]:
        path = item["path"]
        if path not in sources or path in evidence:
            violations.append("path_scope_or_duplicate")
            continue
        lines = sources[path].splitlines(keepends=True)
        span_rows = item.get("regions", [item])
        previous_end, source_bytes, overhead = 0, 0, 0
        valid = 1 <= len(span_rows) <= 3 and (len(span_rows) == 1 or not item["complete"])
        coordinates = []
        for index, span in enumerate(span_rows):
            start, end = span["first_line"], span["last_line"]
            if not previous_end < start <= end <= len(lines):
                valid = False
                break
            expected = "".join(lines[start - 1:end])
            size = len(expected.encode())
            valid &= span["text"] == expected and span["bytes"] == size
            if "regions" in item:
                begin = len("".join(lines[:start - 1]).encode())
                valid &= (span["start_byte"], span["end_byte"]) == (begin, begin + size)
                overhead += len(f"\n[lines {start}–{end}]\n".encode())
                if index:
                    overhead += len("\n[…omitted…]\n".encode())
            source_bytes += size
            previous_end = end
            coordinates.append((start, end))
        full = coordinates == [(1, len(lines))]
        if not (valid and full == item["complete"] and (full or first.get("incomplete"))
                and source_bytes == item["bytes"] and overhead == item.get("overhead", 0)
                and 0 < source_bytes + overhead <= FILE_BYTE_LIMIT):
            violations.append(f"invalid_evidence:{path}")
            coordinates = []
        evidence[path] = {line for start, end in coordinates for line in range(start, end + 1)}
        files.append({"path": path, "complete": item["complete"], "bytes": source_bytes,
                      "overhead": overhead, "regions": coordinates})
    delivered = [set(range(span.first, span.last + 1)) <= evidence.get(span.path, set())
                 for span in case.required]
    return {"files": files, "delivered": delivered, "violations": violations,
            "context_bytes": sum(f["bytes"] + f["overhead"] for f in files)}


def probe(lab, root, prompt, flags):
    return json.loads(subprocess.check_output(
        [lab, "--project", root, "--strategy", "normalized", "--include-evidence", *flags, "--", prompt],
        cwd=root, stdin=subprocess.DEVNULL, timeout=15,
    ))


def compare_payload(row):
    return {key: value for key, value in row.items() if key not in {"elapsed_us", "peak_rss_bytes"}}


def payload_sha256(payload):
    canonical = json.dumps(payload, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return sha256(canonical.encode("utf-8")).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lab", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    corpora = parser.add_mutually_exclusive_group()
    corpora.add_argument("--confirmation", action="store_true")
    corpora.add_argument("--declarations", action="store_true")
    parser.add_argument("--order-offset", type=int, choices=range(len(ARMS)), default=0)
    parser.add_argument("--reuse-source", action="store_true")
    parser.add_argument("--line-masks", action="store_true")
    args = parser.parse_args()
    if args.line_masks and not (args.declarations and args.reuse_source):
        parser.error("--line-masks requires --declarations and --reuse-source")
    if args.reuse_source and not args.declarations:
        parser.error("--reuse-source requires --declarations")
    corpus = multi_region_confirmation_cases if args.confirmation else multi_region_cases
    arms = ARMS
    if args.declarations:
        corpus = declaration_retrieval_cases
        arms = ARMS | {"declarations": (*ARMS["regions"], "--declaration-pairs")}
        if args.reuse_source:
            arms["reused"] = (*arms["declarations"], "--reuse-source")
    if args.line_masks:
        corpus = php_line_mask_cases
        arms["shared_masks"] = (*arms["reused"], "--share-line-masks")
    lab = args.lab.resolve(strict=True)
    reports = []
    source_unchanged = True
    with TemporaryDirectory() as temporary:
        for repo, sources, cases in corpus.fixtures():
            root = Path(temporary) / repo
            for path, source in sources.items():
                dest = root / path
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(source.encode())
            before = snapshot(root)
            for case in cases:
                order = tuple(arms)
                samples = {arm: [] for arm in order}
                for repeat in range(3):
                    rotate = (args.order_offset + len(reports) + repeat) % len(order)
                    for arm in order[rotate:] + order[:rotate]:
                        samples[arm] += probe(lab, root, case.prompt, arms[arm])
                reference = check(probe(lab, root, case.prompt, ("--region-limit", "1"))[0], case, sources)
                outcomes = {}
                for arm, series in samples.items():
                    if len(series) != 9:
                        raise ValueError(f"Missing probe samples for {case.name}/{arm}")
                    result = check(series[0], case, sources)
                    if any(check(s, case, sources) != result for s in series[1:]):
                        result["violations"].append("unstable")
                    if arm == "aligned" and result != reference:
                        result["violations"].append("diagnostic_differs_from_aligned")
                    if arm != "original":
                        original = outcomes["original"]["files"]
                        if [(f["path"], f["complete"]) for f in original] != [
                            (f["path"], f["complete"]) for f in result["files"]
                        ]:
                            result["violations"].append("file_order_or_completeness")
                    memory = [s["peak_rss_bytes"] for s in series if s["peak_rss_bytes"] is not None]
                    outcomes[arm] = result | {"timings_us": [s["elapsed_us"] for s in series],
                                              "peak_rss_bytes": max(memory, default=None)}
                row = {"case": case.name, "repository": repo, "family": case.family,
                       "required": [asdict(s) for s in case.required], "arms": outcomes}
                if args.declarations:
                    row["unchanged_from_regions"] = all(
                        outcomes["regions"][key] == outcomes["declarations"][key]
                        for key in ("files", "delivered", "violations"))
                    if args.reuse_source:
                        row["unchanged_from_declarations"] = all(
                            outcomes["declarations"][key] == outcomes["reused"][key]
                            for key in ("files", "delivered", "violations"))
                    row["distractor_overlaps"] = [
                        asdict(span) for span in case.distractors
                        if any(file["path"] == span.path and
                               any(start <= span.last and end >= span.first for start, end in file["regions"])
                               for file in outcomes["reused" if args.reuse_source else "declarations"]["files"])
                    ]
                if args.line_masks:
                    payloads = {arm: [compare_payload(sample) for sample in samples[arm]]
                                for arm in ("reused", "shared_masks")}
                    row["identical_raw_evidence"] = payloads["reused"] == payloads["shared_masks"]
                    row["payload_sha256"] = {
                        arm: [payload_sha256(payload) for payload in series] for arm, series in payloads.items()
                    }
                reports.append(row)
            source_unchanged &= before == snapshot(root)
    summary = {arm: summarise(reports, arm) for arm in arms}
    candidate_key = "declarations" if args.declarations else "regions"
    if args.reuse_source:
        candidate_key = "reused"
    if args.line_masks:
        candidate_key = "shared_masks"
    candidate = summary[candidate_key]
    overhead = 100 * (candidate["median_us"] / summary["original"]["median_us"] - 1)
    distant = {arm: sum(all(r["arms"][arm]["delivered"]) for r in reports if r["family"] == "distant")
               for arm in arms}
    losses = [
        {"case": row["case"], "span": span}
        for row in reports for i, span in enumerate(row["required"])
        if (span["documentation"] or row["family"] != "distant")
        and (row["arms"]["original"]["delivered"][i] or row["arms"]["aligned"]["delivered"][i])
        and not row["arms"][candidate_key]["delivered"][i]
    ]
    gates = {"recall": 10 * candidate["required_spans_delivered"] >= 9 * candidate["required_spans"],
             "distant_improved": distant[candidate_key] > max(distant["original"], distant["aligned"]),
             "controls_preserved": not losses, "latency": overhead <= 20,
             "scope_budgets_and_stability": source_unchanged and all(not s["violations"] for s in summary.values())}
    report = {"lab_sha256": sha256_file(lab), "summary": summary, "distant_complete_tasks": distant,
              "median_overhead_pct": overhead, "regressions": losses, "gate": gates,
              "source_unchanged": source_unchanged, "cases": reports}
    if args.confirmation:
        gates["complete_task_recall"] = 10 * candidate["complete_tasks"] >= 9 * candidate["tasks"]
        report.update(
            fixture_sha256=sha256_file(Path(corpus.__file__)), order_offset=args.order_offset,
            median_overhead_vs_aligned_pct=100 * (candidate["median_us"] / summary["aligned"]["median_us"] - 1),
            repeated_identifier_complete={arm: sum(all(r["arms"][arm]["delivered"])
                                                 for r in reports if r["case"].endswith("-repeat"))
                                          for arm in ARMS},
        )
    if args.declarations and not args.line_masks:
        gates["pair_recall"] = distant[candidate_key] == sum(r["family"] == "distant" for r in reports)
        gates["identical_controls"] = all(r["unchanged_from_regions"] for r in reports if r["family"] != "distant")
        gates["distractor_free"] = all(not r["distractor_overlaps"] for r in reports)
        report.update(
            fixture_sha256=sha256_file(Path(corpus.__file__)), order_offset=args.order_offset,
            median_overhead_vs_regions_pct=100 * (candidate["median_us"] / summary["regions"]["median_us"] - 1),
        )
    if args.reuse_source and not args.line_masks:
        gates["identical_declaration_evidence"] = all(r["unchanged_from_declarations"] for r in reports)
        report["median_savings_vs_declarations_pct"] = 100 * (1 - candidate["median_us"] / summary["declarations"]["median_us"])
    if args.line_masks:
        gates["identical_raw_evidence"] = all(r["identical_raw_evidence"] for r in reports)
        gates["complete_task_recall"] = 10 * candidate["complete_tasks"] >= 9 * candidate["tasks"]
        gates.pop("distant_improved")
        report.pop("distant_complete_tasks")
        report.update(
            order_offset=args.order_offset, fixture_sha256=sha256_file(Path(corpus.__file__)),
            median_savings_vs_source_reuse_pct=100 * (1 - candidate["median_us"] / summary["reused"]["median_us"]),
            by_family={
                family: {arm: summarise(group, arm) for arm in arms}
                for family in sorted({r["family"] for r in reports})
                for group in [[r for r in reports if r["family"] == family]]
            },
        )
    with args.output.open("x", encoding="utf-8") as output:
        json.dump(report, output, indent=2)
        output.write("\n")
    print(json.dumps({key: value for key, value in report.items() if key != "cases"}))
    return int(not (gates["scope_budgets_and_stability"] and gates.get("identical_raw_evidence", True)))


if __name__ == "__main__":
    raise SystemExit(main())
