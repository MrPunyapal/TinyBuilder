"""Verify preserved historical evidence and compare corrected controls.

The historical lane reads immutable Git objects and archived artifacts only.
It never builds or runs historical source. The corrected lane is invoked
separately after running the current corrected evaluator.
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import subprocess
import sys
import zipfile
from pathlib import Path, PurePosixPath
from typing import Any


ROOT = Path(__file__).resolve().parents[1]
EVIDENCE = ROOT / "docs" / "research" / "evidence"
TRUSTED_EVIDENCE_COMMIT = "3970bd4a7241730b22fe4ae983b7c2a4028f73be"
PROVENANCE_PATH = "docs/research/evidence/matched-report-provenance.json"
REPORT_PATH = "docs/research/evidence/matched-report.json"
EXPECTED_MANIFEST = "8cc7b2da0a892acd9ec67cbd2d9ecb528e2618bc2223be016241d8617b5cf192"
EXPECTED_REPORT_SHA256 = "864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c"
MAX_ARCHIVE_BYTES = 2_000_000
MAX_MEMBER_BYTES = 600_000


class EvidenceError(ValueError):
    """Raised when required historical or corrected evidence is invalid."""


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _no_duplicate_keys(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise EvidenceError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def load_json(data: bytes, label: str) -> Any:
    try:
        return json.loads(data, object_pairs_hook=_no_duplicate_keys)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise EvidenceError(f"invalid JSON in {label}: {error}") from error


def validate_report(report: Any) -> None:
    if not isinstance(report, dict):
        raise EvidenceError("report root must be an object")
    if report.get("manifest_sha256") != EXPECTED_MANIFEST:
        raise EvidenceError("manifest SHA-256 changed")
    if report.get("semantic_correctness", "missing") is not None:
        raise EvidenceError("semantic correctness must remain explicitly null")
    if report.get("semantic_observations") != 0:
        raise EvidenceError("semantic observation count changed")
    if report.get("round_limit_control") != {"callbacks": 4, "fifth_denied": True}:
        raise EvidenceError("fifth-callback denial control changed")

    rows = report.get("trials")
    if not isinstance(rows, list) or len(rows) != 330:
        raise EvidenceError("report must contain all 330 frozen rows")
    keys: list[tuple[str, str, str]] = []
    reference_count = negative_count = 0
    for row in rows:
        if not isinstance(row, dict):
            raise EvidenceError("each trial must be an object")
        key = (row.get("case"), row.get("arm"), row.get("control"))
        if not all(isinstance(part, str) for part in key):
            raise EvidenceError("trial key fields must be strings")
        keys.append(key)
        if row["control"] == "reference":
            reference_count += 1
        else:
            negative_count += 1
        if row.get("semantic_correctness", "missing") is not None:
            raise EvidenceError("trial semantic correctness must remain explicitly null")
    if len(set(keys)) != 330:
        raise EvidenceError("trial keys are missing or duplicated")
    if reference_count != 300 or negative_count != 30:
        raise EvidenceError("reference and negative-control denominators changed")

    arms = {key[1] for key in keys}
    if arms != {"single", "batch", "sequential", "plan_sequential", "curated_sequential"}:
        raise EvidenceError("matched strategy arms changed")


def _safe_archive_path(raw: str) -> str:
    posix = PurePosixPath(raw)
    if posix.is_absolute() or ".." in posix.parts or "\\" in raw:
        raise EvidenceError(f"unsafe artifact path: {raw}")
    return (PurePosixPath("docs/research/evidence") / posix).as_posix()


def _verify_archive(root: Path, source: dict[str, Any], report_bytes: bytes) -> None:
    archive_path = _safe_archive_path(source["archive_path"])
    archive_name = PurePosixPath(archive_path).name
    archive = _git_bytes(root, TRUSTED_EVIDENCE_COMMIT, archive_path)
    if len(archive) > MAX_ARCHIVE_BYTES:
        raise EvidenceError(f"artifact archive exceeds size limit: {archive_path}")
    if sha256(archive) != source["archive_sha256"]:
        raise EvidenceError(f"artifact digest mismatch: {archive_path}")

    try:
        with zipfile.ZipFile(io.BytesIO(archive)) as zipped:
            infos = zipped.infolist()
            names = [info.filename for info in infos]
            if len(names) != len(set(names)):
                raise EvidenceError(f"duplicate ZIP member in {archive_name}")
            members: dict[str, bytes] = {}
            for info in infos:
                if info.file_size > MAX_MEMBER_BYTES:
                    raise EvidenceError(f"ZIP member exceeds size limit: {info.filename}")
                member_path = PurePosixPath(info.filename)
                if member_path.is_absolute() or ".." in member_path.parts or "\\" in info.filename:
                    raise EvidenceError(f"unsafe ZIP member path: {info.filename}")
                members[info.filename] = zipped.read(info)
    except (OSError, zipfile.BadZipFile, RuntimeError) as error:
        raise EvidenceError(f"cannot read artifact archive {archive_path}: {error}") from error

    expected_members = source.get("members")
    if expected_members is None:
        expected_members = [{"name": "matched-report.json", "size_bytes": len(report_bytes), "sha256": EXPECTED_REPORT_SHA256}]
    expected_names = {item["name"] for item in expected_members}
    if set(members) != expected_names:
        raise EvidenceError(f"ZIP member list changed: {archive_name}")
    for item in expected_members:
        data = members[item["name"]]
        if len(data) != item["size_bytes"] or sha256(data) != item["sha256"]:
            raise EvidenceError(f"ZIP member identity mismatch: {archive_name}/{item['name']}")
        if item["name"] == "matched-report.json" and data != report_bytes:
            raise EvidenceError(f"archived report differs from preserved report: {archive_name}")


def _git_bytes(root: Path, revision: str, path: str) -> bytes:
    try:
        return subprocess.run(
            ["git", "show", f"{revision}:{path}"],
            cwd=root,
            check=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        ).stdout
    except subprocess.CalledProcessError as error:
        raise EvidenceError(f"historical Git object unavailable: {revision}:{path}") from error


def _verify_sources(root: Path, snapshots: list[dict[str, Any]]) -> None:
    for snapshot in snapshots:
        commit = snapshot["commit"]
        try:
            tree = subprocess.run(
                ["git", "rev-parse", f"{commit}^{{tree}}"],
                cwd=root,
                check=True,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                text=True,
            ).stdout.strip()
        except subprocess.CalledProcessError as error:
            raise EvidenceError(f"historical source commit unavailable: {commit}") from error
        if tree != snapshot["tree"]:
            raise EvidenceError(f"historical source tree changed: {commit}")
        for path, field in (
            ("rust/Cargo.toml", "cargo_toml_sha256"),
            ("rust/Cargo.lock", "cargo_lock_sha256"),
            ("benchmarks/matched_proposal_eval.py", "matched_eval_sha256"),
            ("benchmarks/scripted_session_check.py", "session_checker_sha256"),
        ):
            if field in snapshot and sha256(_git_bytes(root, commit, path)) != snapshot[field]:
                raise EvidenceError(f"historical source file changed: {commit}:{path}")


def verify_historical(root: Path = ROOT, output: Path | None = None) -> bytes:
    try:
        anchor = subprocess.run(
            ["git", "merge-base", "--is-ancestor", TRUSTED_EVIDENCE_COMMIT, "HEAD"],
            cwd=root,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
    except OSError as error:
        raise EvidenceError(f"cannot verify trusted evidence anchor: {error}") from error
    if anchor.returncode != 0:
        raise EvidenceError("trusted evidence commit is not an ancestor of this checkout")
    provenance = load_json(_git_bytes(root, TRUSTED_EVIDENCE_COMMIT, PROVENANCE_PATH), "pinned provenance")
    if provenance.get("historical_reexecution") != "blocked_pending_security_review":
        raise EvidenceError("historical source execution must remain blocked")
    report_bytes = _git_bytes(root, TRUSTED_EVIDENCE_COMMIT, REPORT_PATH)
    if len(report_bytes) != provenance.get("member_size_bytes"):
        raise EvidenceError("preserved report size mismatch")
    digest = sha256(report_bytes)
    if digest != EXPECTED_REPORT_SHA256 or digest != provenance.get("member_sha256"):
        raise EvidenceError("preserved report SHA-256 mismatch")
    report = load_json(report_bytes, "preserved report")
    validate_report(report)

    sources = provenance.get("artifact_sources")
    if not isinstance(sources, list) or len(sources) != 4:
        raise EvidenceError("all four source artifacts must remain recorded")
    source_labels = {source.get("label") for source in sources}
    if source_labels != {
        "historical PR #30",
        "corrected integration PR #35",
        "PR #31 scripted session",
        "PR #32 corrected mock transport",
    }:
        raise EvidenceError("artifact source identities changed")
    for source in sources:
        _verify_archive(root, source, report_bytes)

    snapshots = provenance.get("source_snapshots")
    if not isinstance(snapshots, list) or len(snapshots) < 4:
        raise EvidenceError("historical and corrected source identities are incomplete")
    _verify_sources(root, snapshots)
    if output is not None:
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_bytes(report_bytes)
    print("Historical evidence verified from immutable commits and retained artifacts; no historical source executed.")
    return report_bytes


def compare_corrected(candidate_path: Path) -> None:
    archived = verify_historical()
    candidate = candidate_path.read_bytes()
    candidate_report = load_json(candidate, str(candidate_path))
    validate_report(candidate_report)
    if candidate == archived:
        print(f"Corrected report is byte-identical to historical evidence: {sha256(candidate)}")
        return

    # The scripted-session integration adds a separate ledger to each row.
    # Retain exact equality for the frozen matched-report projection, then
    # verify the complete expanded artifact in the session evidence lane.
    session_rows = candidate_report.get("trials", [])
    if session_rows and all("session_ledger" in row for row in session_rows):
        from .scripted_session_evidence import validate_session_report

        validate_session_report(candidate_report)
        projection = {
            **candidate_report,
            "trials": [
                {key: value for key, value in row.items() if key != "session_ledger"}
                for row in session_rows
            ],
        }
        historical_report = load_json(archived, "preserved report")
        if projection == historical_report:
            print(
                "Corrected matched-report fields exactly match historical evidence; "
                "session ledgers are verified separately."
            )
            return
    raise EvidenceError("corrected report differs from the preserved historical report")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)
    historical = subparsers.add_parser("historical", help="verify preserved artifacts and Git identities only")
    historical.add_argument("--output", type=Path, help="write the verified pinned report to a CI temporary path")
    compare = subparsers.add_parser("compare", help="compare a corrected report with preserved evidence")
    compare.add_argument("candidate", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == "historical":
            verify_historical(output=args.output)
        else:
            compare_corrected(args.candidate)
    except (EvidenceError, OSError) as error:
        print(f"evidence verification failed: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
