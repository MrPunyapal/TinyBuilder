"""Check session ledgers against the unchanged frozen oracle."""
import argparse
import json
from pathlib import Path
from .matched_proposal_eval import check, require

def compare(baseline, candidate):
    require(check(baseline) == check(candidate), "Frozen summary differs")
    def key(r):
        return r["case"], r["arm"], r["control"]
    original = {key(r): r for r in baseline["trials"]}
    totals = {}
    for row in candidate["trials"]:
        ledger = row["session_ledger"]
        require({k: v for k, v in row.items() if k != "session_ledger"} == original[key(row)],
                f"Frozen row changed: {key(row)}")
        slots = ledger["budget_slots"]
        require(0 < slots <= 4 and ledger["attempted_rounds"] + ledger["curated_slots"] == slots,
                "Slot/callback accounting differs")
        require(ledger["budgeted_request_bytes"] <= 65536 * slots and
                ledger["budgeted_output_tokens"] == 1024 * slots,
                "Request/allowance budget violated")
        require(0 <= ledger["admitted_response_bytes"] <= ledger["response_envelope_bytes_observed"]
                <= 65536 * slots and ledger["response_content_bytes_observed"] <=
                ledger["response_envelope_bytes_observed"], "Response ledger invalid")
        require(ledger["staged_edits"] == row["staged_edits"] <= ledger["attempted_edits"] <= 16 and
                0 <= ledger["staged_edit_bytes"] <= ledger["attempted_edit_bytes"] <= 65536,
                "Edit ledger invalid")
        require(ledger["request_sha256"] == row["request_sha256"], "Request identity differs")
        require(ledger["malformed_responses"] == int(row["control"] == "malformed") and
                ledger["stale_after"] == int(row["control"] == "stale") and
                ledger["budget_rejections"] == int(row["control"] == "budget_exhaustion") and
                ledger["unsupported_abstentions"] == int(row["status"] == "abstention_unsupported") and
                ledger["callback_failures"] == ledger["stale_before"] == ledger["denied_steps"] == 0,
                f"Failure ledger differs: {key(row)}")
        if row["control"] == "reference":
            total = totals.setdefault(row["arm"], {})
            for field in ("budget_slots", "attempted_rounds", "curated_slots",
                          "budgeted_request_bytes", "budgeted_output_tokens",
                          "response_envelope_bytes_observed", "response_content_bytes_observed",
                          "admitted_response_bytes", "attempted_edits", "attempted_edit_bytes",
                          "staged_edits", "staged_edit_bytes", "abstentions", "unsupported_abstentions"):
                total[field] = total.get(field, 0) + ledger[field]
    require({k: v for k, v in candidate.items() if k != "trials"} ==
            {k: v for k, v in baseline.items() if k != "trials"}, "Frozen report metadata differs")
    return {"frozen_rows_equal": len(original), "semantic_observations": 0,
            "reference_ledger_totals": totals, "actual_tokens": None, "peak_ram": None, "latency": None}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    args = parser.parse_args()
    print(json.dumps(compare(json.loads(args.baseline.read_text(encoding="utf-8")),
                             json.loads(args.candidate.read_text(encoding="utf-8"))),
                     sort_keys=True, indent=2))

if __name__ == "__main__":
    main()
