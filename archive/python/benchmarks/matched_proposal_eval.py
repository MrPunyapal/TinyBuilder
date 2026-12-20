"""Frozen public corpus input and deterministic report checks; no PHP/model execution."""
import argparse
import hashlib
import json
from pathlib import Path
import sys

from .coding_v1_corpus import REPOSITORIES, WRONG_REPLACEMENTS

ARMS = ("single", "batch", "sequential", "plan_sequential", "curated_sequential")
FAULTS = ("abstention", "malformed", "stale", "ambiguous_overlap", "budget_exhaustion", "wrong")
VERSION = 1


def manifest():
    cases = []
    for repo, (_, classes, tasks) in sorted(REPOSITORIES.items()):
        sources = {f"app/CodingV1/{cls}.php": text for cls, text in classes.items()}
        if len(sources) != 5:
            raise ValueError("Frozen five-source inventory changed")
        for task in tasks:
            reference = [
                {"path": f"app/CodingV1/{cls}.php", "old": old, "new": new}
                for cls, old, new in task.changes
            ]
            wrong = [
                {**edit, "new": replacement}
                for edit, replacement in zip(reference, WRONG_REPLACEMENTS[task.name], strict=True)
            ]
            for omitted in sorted(sources):
                panel = {path: text for path, text in sorted(sources.items()) if path != omitted}
                # Panel and edit scope depend only on source inventory, never gold.
                # Reference data is evaluator-owned, not part of a candidate request.
                cases.append({
                    "id": f"{repo}/{task.name}/{omitted}", "task": task.prompt,
                    "sources": panel, "reference": [e for e in reference if e["path"] in panel],
                    "wrong": [e for e in wrong if e["path"] in panel],
                    "required_edits": len(reference),
                })
    if len(cases) != 60 or len({c["id"] for c in cases}) != 60:
        raise ValueError("Frozen task/panel denominator changed")
    if sum(len(c["reference"]) == c["required_edits"] for c in cases) != 46:
        raise ValueError("Frozen complete evidence denominator changed")
    if sum(bool(c["reference"]) for c in cases) != 50:
        raise ValueError("Frozen nonempty reference denominator changed")
    return {"version": VERSION, "cases": cases}


def manifest_bytes():
    return (json.dumps(manifest(), sort_keys=True, ensure_ascii=False, separators=(",", ":")) + "\n").encode("utf-8")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def check(report):
    require(report["manifest_sha256"] == hashlib.sha256(manifest_bytes()).hexdigest(),
            "Manifest identity differs")
    require(report["semantic_observations"] == 0 and report["semantic_correctness"] is None,
            "Mock trials are not semantic observations")
    cases = {c["id"]: c for c in manifest()["cases"]}
    rows = report["trials"]
    indexed = {(r["case"], r["arm"], r["control"]): r for r in rows}
    require(len(rows) == len(indexed) == 330, "Unexpected trial denominator or duplicate keys")
    summaries = {}
    for arm in ARMS:
        valid = [indexed[(key, arm, "reference")] for key in cases]
        for key, case in cases.items():
            row = indexed[(key, arm, "reference")]
            visible = len(case["reference"])
            edits = min(visible, 1) if arm == "single" else visible
            require(row["visible_reference_edits"] == visible and
                    row["required_reference_edits"] == case["required_edits"],
                    "Reference accounting differs")
            require(row["staged_edits"] == edits and row["attempted_edits"] == edits,
                    "Scripted reference edit accounting differs")
            require(row["proposal_ready"] == bool(edits), "Readiness differs")
            require(row["full_reference_match"] == (edits == case["required_edits"]),
                    "Reference completion differs")
            require(row["visible_reference_match"] == (edits == visible),
                    "Visible reference completion differs")
            want = "ready" if edits else ("abstention_unsupported" if arm == "single" else "abstained")
            require(row["status"] == want, "Unexpected reference disposition")
            require(row["valid_response"] == (want != "abstention_unsupported"),
                    "Response validity differs")
            # Sequential arms stop on a scripted abstention, never on hidden target count.
            edit_calls = 1 if arm in ("single", "batch") else visible + 1
            plan_slots = int(arm in ("plan_sequential", "curated_sequential"))
            require(row["budget_slots"] == edit_calls + plan_slots and
                    row["attempted_rounds"] == edit_calls + int(arm == "plan_sequential"),
                    "Callback accounting differs")
        summaries[arm] = {
            "panels": len(valid),
            "ready": sum(r["proposal_ready"] for r in valid),
            "full_reference_match": sum(r["full_reference_match"] for r in valid),
            "attempted_rounds": sum(r["attempted_rounds"] for r in valid),
            "attempted_edits": sum(r["attempted_edits"] for r in valid),
            "staged_edits": sum(r["staged_edits"] for r in valid),
        }
        # One fixed panel with a visible repair is used for fault injection.
        key = next(key for key, case in cases.items() if case["reference"])
        for fault in FAULTS:
            row = indexed[(key, arm, fault)]
            if fault == "wrong":
                require(row["status"] == "ready" and row["proposal_ready"] and row["valid_response"] and
                        not row["full_reference_match"], "Wrong but valid proposal control failed")
            elif fault == "abstention":
                want = "abstention_unsupported" if arm == "single" else "abstained"
                require(row["status"] == want and not row["proposal_ready"] and row["staged_edits"] == 0,
                        "Abstention control failed")
            else:
                require(row["status"] == "rejected" and not row["proposal_ready"] and
                        not row["valid_response"] and row["staged_edits"] == 0 and row["reason"] == fault,
                        f"Fault not rejected as expected: {arm}/{fault}")
                require(row["unparseable_edit_responses"] == int(fault == "malformed"),
                        "Malformed attempt accounting differs")
    for row in rows:
        require(row["arm"] in ARMS and row["case"] in cases, "Unexpected trial")
        require(row["disk_unchanged"] and row["semantic_correctness"] is None,
                "Disk or semantic boundary violated")
        require(0 < row["budget_slots"] <= 4 and
                row["budgeted_output_tokens"] == 1024 * row["budget_slots"] and
                row["budgeted_request_bytes"] <= 64 * 1024 * row["budget_slots"] and
                row["actual_output_tokens"] is None, "Budget or token accounting differs")
        require(len(row["request_sha256"]) == row["budget_slots"], "Missing request identity")
    require(report["round_limit_control"] == {"callbacks": 4, "fifth_denied": True},
            "Round ceiling did not fail closed")
    return summaries


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("manifest")
    verify = sub.add_parser("check")
    verify.add_argument("report", type=Path)
    args = parser.parse_args()
    if args.command == "manifest":
        sys.stdout.buffer.write(manifest_bytes())
    else:
        print(json.dumps(check(json.loads(args.report.read_text(encoding="utf-8"))), sort_keys=True))


if __name__ == "__main__":
    main()
