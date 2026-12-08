"""Verify preserved mock-transport evidence and compare corrected output."""

from __future__ import annotations

import argparse
import hashlib
import io
import zipfile
from pathlib import Path
from typing import Any

from . import evidence_lanes, scripted_session_evidence


ANCHOR = "3970bd4a7241730b22fe4ae983b7c2a4028f73be"
PROVENANCE = "docs/research/evidence/matched-report-provenance.json"
ARCHIVE_SHA256 = "0324aeda9a2a940b63780eddf2045b5b3fff514704046bbe685b9fce50c45778"
SESSION_SHA256 = "35aad1ed775643a8505a223cbf712bf94fcb1c4299fa15e0e45287232ae23185"
ACCOUNTING_SHA256 = "c2e23c30b021a25cf426f0a73f83112f612a2a5d00258cd5ebbc93206d3bab4a"
MEMBERS = {
    "transport-baseline.json": (465389, SESSION_SHA256),
    "transport-candidate.json": (465389, SESSION_SHA256),
    "transport-accounting.json": (128563, ACCOUNTING_SHA256),
}
TRANSPORT_FIELDS = {
    "slots", "admitted_frames", "transport_submissions", "curated_slots",
    "request_bytes", "requested_output_units", "response_wire_bytes_read",
    "mock_prompt_units", "mock_output_units_observed", "faults", "failure_stage",
}


class TransportEvidenceError(ValueError):
    """Raised when frozen mock-transport evidence is inconsistent."""


def _sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _integer(value: Any, label: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        raise TransportEvidenceError(f"{label} must be a nonnegative integer")
    return value


def _validate_row(row: dict[str, Any], session: dict[str, Any]) -> dict[str, int]:
    ledger = row.get("transport")
    if not isinstance(ledger, dict) or set(ledger) != TRANSPORT_FIELDS:
        raise TransportEvidenceError("transport ledger fields changed")
    values = {
        name: _integer(ledger[name], name)
        for name in TRANSPORT_FIELDS - {"faults", "failure_stage"}
    }
    slots = session["budget_slots"]
    expected = {
        "slots": slots,
        "admitted_frames": slots,
        "transport_submissions": session["attempted_rounds"],
        "curated_slots": session["curated_slots"],
        "request_bytes": session["budgeted_request_bytes"],
        "requested_output_units": session["budgeted_output_tokens"],
        "response_wire_bytes_read": session["response_envelope_bytes_observed"] + 51 * slots,
        "mock_prompt_units": 512 * slots,
        "mock_output_units_observed": 32 * slots,
    }
    if values != expected or row.get("expected_wire_bytes") != expected["response_wire_bytes_read"]:
        raise TransportEvidenceError("transport/session accounting differs")
    if ledger["faults"] != [] or ledger["failure_stage"] is not None:
        raise TransportEvidenceError("unexpected transport fault or failure stage")
    return values


def validate_transport_accounting(session_report: Any, accounting: Any) -> dict[str, Any]:
    scripted_session_evidence.validate_session_report(session_report)
    if not isinstance(accounting, dict):
        raise TransportEvidenceError("transport accounting root must be an object")
    if (accounting.get("manifest_sha256") != session_report.get("manifest_sha256") or
            accounting.get("actual_tokens", "missing") is not None or
            accounting.get("semantic_observations") != 0 or
            accounting.get("unit_kind") != "fixed_mock_not_tokens"):
        raise TransportEvidenceError("mock-only accounting metadata changed")
    rows = accounting.get("trials")
    report_rows = session_report["trials"]
    if not isinstance(rows, list) or len(rows) != 330:
        raise TransportEvidenceError("transport accounting must contain all 330 rows")
    if any(not isinstance(row, dict) for row in rows):
        raise TransportEvidenceError("transport accounting rows must be objects")
    key = lambda row: (row.get("case"), row.get("arm"), row.get("control"))
    report_keys = [key(row) for row in report_rows]
    accounting_keys = [key(row) for row in rows]
    if accounting_keys != report_keys:
        raise TransportEvidenceError("transport row keys or ordering differ")
    totals: dict[str, dict[str, int]] = {}
    for row, accounting_row in zip(report_rows, rows):
        if (not isinstance(accounting_row, dict) or
                (accounting_row.get("case"), accounting_row.get("arm"),
                 accounting_row.get("control")) != key(row)):
            raise TransportEvidenceError("invalid transport accounting row")
        values = _validate_row(accounting_row, row["session_ledger"])
        total = totals.setdefault(row["arm"], {name: 0 for name in (
            "slots", "response_wire_bytes_read", "mock_prompt_units",
            "mock_output_units_observed",
        )})
        for name in total:
            total[name] += values[name]
    return {
        "transport_rows_verified": len(rows),
        "unit_kind": "fixed_mock_not_tokens",
        "actual_tokens": None,
        "semantic_observations": 0,
        "totals_by_arm": totals,
    }


def historical_artifacts() -> tuple[bytes, bytes]:
    evidence_lanes.verify_historical()
    provenance = evidence_lanes.load_json(
        evidence_lanes._git_bytes(evidence_lanes.ROOT, ANCHOR, PROVENANCE),
        "pinned evidence provenance",
    )
    sources = [source for source in provenance["artifact_sources"]
               if source.get("label") == "PR #32 corrected mock transport"]
    if len(sources) != 1:
        raise TransportEvidenceError("corrected PR #32 artifact source is missing")
    source = sources[0]
    path = evidence_lanes._safe_archive_path(source["archive_path"])
    archive_bytes = evidence_lanes._git_bytes(evidence_lanes.ROOT, ANCHOR, path)
    if (_sha(archive_bytes) != ARCHIVE_SHA256 or
            source.get("archive_sha256") != ARCHIVE_SHA256):
        raise TransportEvidenceError("corrected PR #32 archive digest differs")
    try:
        with zipfile.ZipFile(io.BytesIO(archive_bytes)) as archive:
            if len(archive.namelist()) != len(set(archive.namelist())):
                raise TransportEvidenceError("duplicate PR #32 artifact member")
            if set(archive.namelist()) != set(MEMBERS):
                raise TransportEvidenceError("corrected PR #32 artifact members changed")
            data = {name: archive.read(name) for name in MEMBERS}
    except (OSError, zipfile.BadZipFile, KeyError) as error:
        raise TransportEvidenceError(f"cannot read preserved PR #32 artifact: {error}") from error
    for name, (size, digest) in MEMBERS.items():
        if len(data[name]) != size or _sha(data[name]) != digest:
            raise TransportEvidenceError(f"preserved transport member changed: {name}")
    if data["transport-baseline.json"] != data["transport-candidate.json"]:
        raise TransportEvidenceError("original PR #32 baseline and candidate differ")
    session = evidence_lanes.load_json(data["transport-candidate.json"], "PR #32 session report")
    accounting = evidence_lanes.load_json(data["transport-accounting.json"], "PR #32 accounting")
    report_bytes = data["transport-candidate.json"]
    pinned_session = scripted_session_evidence.historical_candidate()
    if report_bytes != pinned_session:
        raise TransportEvidenceError("PR #32 report differs from preserved PR #31 session report")
    validate_transport_accounting(session, accounting)
    return report_bytes, data["transport-accounting.json"]


def compare_corrected(report_path: Path, accounting_path: Path) -> None:
    historical_report, historical_accounting = historical_artifacts()
    corrected_report = report_path.read_bytes()
    corrected_accounting = accounting_path.read_bytes()
    session = evidence_lanes.load_json(corrected_report, str(report_path))
    accounting = evidence_lanes.load_json(corrected_accounting, str(accounting_path))
    validate_transport_accounting(session, accounting)
    if corrected_report != historical_report:
        raise TransportEvidenceError("corrected session report differs from frozen PR #32 bytes")
    if corrected_accounting != historical_accounting:
        raise TransportEvidenceError("corrected transport accounting differs from frozen PR #32 bytes")
    print(
        "Corrected session report and independent mock accounting are byte-identical "
        f"to PR #32 evidence ({_sha(corrected_report)}, {_sha(corrected_accounting)})."
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)
    subparsers.add_parser("historical", help="verify archived identity and accounting only")
    compare = subparsers.add_parser("compare", help="compare corrected output with archived transport evidence")
    compare.add_argument("report", type=Path)
    compare.add_argument("accounting", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == "historical":
            report, accounting = historical_artifacts()
            print(f"Historical PR #32 transport identity and 330 rows verified: {_sha(report)} {_sha(accounting)}")
        else:
            compare_corrected(args.report, args.accounting)
    except (TransportEvidenceError, evidence_lanes.EvidenceError,
            scripted_session_evidence.SessionEvidenceError, OSError) as error:
        parser.exit(1, f"mock transport evidence verification failed: {error}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
