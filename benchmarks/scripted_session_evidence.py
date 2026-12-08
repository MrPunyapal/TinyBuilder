"""Verify preserved scripted-session evidence without replaying old source."""

from __future__ import annotations

import argparse
import hashlib
import io
import re
import zipfile
from pathlib import Path
from typing import Any

from . import evidence_lanes


ANCHOR = "3970bd4a7241730b22fe4ae983b7c2a4028f73be"
PROVENANCE = "docs/research/evidence/matched-report-provenance.json"
ARCHIVE_SHA256 = "450edb7034899de60e30369f77a7d6af306c663d7f84fd71d58fd9f99be5e9cd"
BASELINE_SHA256 = "864d6bc638f3348aff3b682dece8ac6e720e39c9f09edaa3b98b8fc20481bf0c"
CANDIDATE_SHA256 = "35aad1ed775643a8505a223cbf712bf94fcb1c4299fa15e0e45287232ae23185"
MEMBER_DIGESTS = {
    "session-baseline.json": (245001, BASELINE_SHA256),
    "session-candidate.json": (465389, CANDIDATE_SHA256),
    "session-summary.json": (2713, "43d39c9fa980841ca2b7f1fe1dfc2fb5db54e0891d7956521da978789f4ffba7"),
}


class SessionEvidenceError(ValueError):
    """Raised when a frozen session artifact or ledger is inconsistent."""


def _sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _integer(value: Any, label: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or value < 0:
        raise SessionEvidenceError(f"{label} must be a nonnegative integer")
    return value


def validate_session_report(report: Any) -> None:
    evidence_lanes.validate_report(report)
    for row in report["trials"]:
        ledger = row.get("session_ledger")
        if not isinstance(ledger, dict):
            raise SessionEvidenceError("every frozen row must have a session ledger")
        required = {
            "attempted_rounds", "budget_slots", "budgeted_request_bytes",
            "budgeted_output_tokens", "curated_slots",
            "response_envelope_bytes_observed", "response_content_bytes_observed",
            "admitted_response_bytes", "attempted_edits", "attempted_edit_bytes",
            "staged_edits", "staged_edit_bytes", "unparseable_edit_responses",
            "malformed_responses", "abstentions", "unsupported_abstentions",
            "callback_failures", "stale_before", "stale_after",
            "budget_rejections", "denied_steps", "request_sha256",
        }
        if set(ledger) != required:
            raise SessionEvidenceError("session ledger fields changed")
        values = {name: _integer(ledger[name], name) for name in required - {"request_sha256"}}
        slots = values["budget_slots"]
        if not 1 <= slots <= 4 or values["attempted_rounds"] + values["curated_slots"] != slots:
            raise SessionEvidenceError("callback slots are not accounted for")
        if values["curated_slots"] > 1 or values["attempted_rounds"] > 4:
            raise SessionEvidenceError("callback or curated planning limit exceeded")
        if values["budgeted_request_bytes"] > 65536 * slots:
            raise SessionEvidenceError("cumulative request byte limit exceeded")
        if values["budgeted_output_tokens"] != 1024 * slots:
            raise SessionEvidenceError("cumulative output allowance differs from slot count")
        if not (values["response_content_bytes_observed"] <=
                values["response_envelope_bytes_observed"] <= 65536 * slots):
            raise SessionEvidenceError("observed response byte accounting is invalid")
        if values["admitted_response_bytes"] > values["response_envelope_bytes_observed"]:
            raise SessionEvidenceError("admitted responses exceed observed responses")
        if not (values["staged_edits"] == row.get("staged_edits") <=
                values["attempted_edits"] <= 16):
            raise SessionEvidenceError("staged and attempted edits are inconsistent")
        if not (values["staged_edit_bytes"] <= values["attempted_edit_bytes"] <= 65536):
            raise SessionEvidenceError("staged and attempted edit bytes are inconsistent")
        requests = ledger["request_sha256"]
        if (not isinstance(requests, list) or len(requests) != slots or
                any(not isinstance(digest, str) or
                    re.fullmatch(r"[0-9a-f]{64}", digest) is None for digest in requests) or
                requests != row.get("request_sha256")):
            raise SessionEvidenceError("request digest ledger differs from frozen row")
        if (values["attempted_edits"] != row.get("attempted_edits") or
                values["abstentions"] != row.get("abstention_responses")):
            raise SessionEvidenceError("session edit or abstention total differs from frozen row")
        expected_unparseable = int(
            row["control"] == "malformed" and
            row["arm"] not in ("plan_sequential", "curated_sequential"))
        if values["unparseable_edit_responses"] != expected_unparseable:
            raise SessionEvidenceError("malformed edit response ledger differs")
        for name in ("malformed_responses", "unparseable_edit_responses",
                     "abstentions", "unsupported_abstentions", "callback_failures",
                     "stale_before", "stale_after", "budget_rejections", "denied_steps"):
            if values[name] > slots:
                raise SessionEvidenceError(f"{name} exceeds allocated slots")
        if values["callback_failures"] or values["stale_before"] or values["denied_steps"]:
            raise SessionEvidenceError("unexpected callback, freshness, or denied-step event")
        if values["malformed_responses"] != int(row["control"] == "malformed"):
            raise SessionEvidenceError("malformed response control ledger differs")
        if values["stale_after"] != int(row["control"] == "stale"):
            raise SessionEvidenceError("post-callback freshness ledger differs")
        if values["budget_rejections"] != int(row["control"] == "budget_exhaustion"):
            raise SessionEvidenceError("budget rejection control ledger differs")
        if values["unsupported_abstentions"] != int(row["status"] == "abstention_unsupported"):
            raise SessionEvidenceError("unsupported abstention ledger differs")


def historical_candidate() -> bytes:
    evidence_lanes.verify_historical()
    provenance = evidence_lanes.load_json(
        evidence_lanes._git_bytes(evidence_lanes.ROOT, ANCHOR, PROVENANCE),
        "pinned evidence provenance",
    )
    sources = [source for source in provenance["artifact_sources"]
               if source.get("label") == "PR #31 scripted session"]
    if len(sources) != 1:
        raise SessionEvidenceError("original PR #31 source artifact is missing")
    source = sources[0]
    archive_path = evidence_lanes._safe_archive_path(source["archive_path"])
    archive_bytes = evidence_lanes._git_bytes(
        evidence_lanes.ROOT, ANCHOR, archive_path)
    if _sha(archive_bytes) != ARCHIVE_SHA256 or source.get("archive_sha256") != ARCHIVE_SHA256:
        raise SessionEvidenceError("original PR #31 archive digest differs")
    try:
        with zipfile.ZipFile(io.BytesIO(archive_bytes)) as archive:
            if set(archive.namelist()) != set(MEMBER_DIGESTS):
                raise SessionEvidenceError("original PR #31 artifact members changed")
            members = {name: archive.read(name) for name in MEMBER_DIGESTS}
    except (OSError, zipfile.BadZipFile, KeyError) as error:
        raise SessionEvidenceError(f"cannot read preserved PR #31 artifact: {error}") from error
    for name, (size, digest) in MEMBER_DIGESTS.items():
        if len(members[name]) != size or _sha(members[name]) != digest:
            raise SessionEvidenceError(f"preserved artifact member changed: {name}")
    baseline = members["session-baseline.json"]
    expected_baseline = evidence_lanes._git_bytes(
        evidence_lanes.ROOT, ANCHOR, evidence_lanes.REPORT_PATH)
    if baseline != expected_baseline or _sha(baseline) != BASELINE_SHA256:
        raise SessionEvidenceError("session baseline differs from pinned matched report")
    candidate = evidence_lanes.load_json(members["session-candidate.json"], "PR #31 session candidate")
    validate_session_report(candidate)
    return members["session-candidate.json"]


def compare_corrected(candidate_path: Path) -> None:
    historical = historical_candidate()
    candidate = candidate_path.read_bytes()
    parsed = evidence_lanes.load_json(candidate, str(candidate_path))
    validate_session_report(parsed)
    if candidate != historical:
        raise SessionEvidenceError(
            f"corrected session report differs from frozen PR #31 bytes "
            f"(expected SHA-256 {_sha(historical)}, got {_sha(candidate)})")
    print(f"Corrected session report is byte-identical to archived PR #31 evidence: {_sha(candidate)}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)
    subparsers.add_parser("historical", help="verify archived identity and ledgers only")
    compare = subparsers.add_parser("compare", help="compare corrected output with archived session evidence")
    compare.add_argument("candidate", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.command == "historical":
            candidate = historical_candidate()
            print(f"Historical session identity and 330 archived ledgers verified: {_sha(candidate)}")
        else:
            compare_corrected(args.candidate)
    except (SessionEvidenceError, evidence_lanes.EvidenceError, OSError) as error:
        parser.exit(1, f"scripted session evidence verification failed: {error}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
