"""Offline model-free controls. Never launch a model server or open a GGUF."""
from __future__ import annotations

import argparse
import json
import platform
import re
import subprocess
import sys
from pathlib import Path

from benchmarks.evidence_lanes import ROOT, load_json, sha256, verify_historical

BASE = "d509cc202b163d0cee3ded35c600c08865c65733"
REVIEW = "87701b1004f2b4e7cd0300352120683dbb8b303b"
# The merge tree is the independently compared union, including all modes and
# blobs. Only regular-file edits to these five paths need new external review.
RUNTIME = "cc0493af8d9899eaf9585473423197adfc9f62ca"
MAIN = "59a9cd9623fdea507769987ac5a656dc7c39b816"
TUI = "1be3d217454f68dd8ee063a8faa5fcbeac50bdba"
UNION = "c8b4ebe15aadeb02c206cd3347db6900e5ae70c0"
RECONCILE = ("benchmarks/runtime_contract.py", "tests/test_runtime_contract.py",
             "docs/NATIVE_TUI.md", "docs/PYTHON_ROADMAP.md", "docs/PROJECT_STATUS.md")
LOCK = "3bb801a87d591d02a3583e90ad7ae670272160c0fea7e2e7ed1f1dd128fee1c4"
VENDOR = "17204b56127021b7a0e3becff1eace257fa6ac7f"
MAX_REQUEST = 256 * 1024
MAX_REPORT = 64 * 1024
MAX_LOG = 16 * 1024 * 1024
PROMPT = "Reply with exactly OK."
# Synthetic fingerprints only. No approval for any real executable or model.
FIXTURE = {
    "scope": "synthetic-v1", "source": BASE, "platform": "windows-x64",
    "tinybuilder": sha256(b"test app"), "runtime": "b12359",
    "runtime_source": "b1b770d90d94cad9e9ea5b993bdbc383a522fb28",
    "server": sha256(b"test server"), "manifest": sha256(b"test manifest"),
    "libraries": {"fixture.lib": sha256(b"fixture.lib")},
    "publisher": "fixture", "revision": "1" * 40, "quantization": "Q4_K_M",
    "license": "Apache-2.0", "license_reviewed": True,
    "model": sha256(b"mock"), "bytes": 4, "tokenizer": sha256(b"mock tokenizer"),
    "template": sha256(b"mock template"),
}


def encode(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"),
                      allow_nan=False).encode()


def check_fixture(raw: bytes):
    """Compare the entire typed record to an independent fixed expectation."""
    expected = "0fa765bf3452603250e13e59cfe6d64b473e6e42efaca2009f471bf33134690f"
    if len(raw) > 8192 or sha256(encode(load_json(raw, "fixture"))) != expected:
        raise ValueError("fixture identity mismatch")


def account(source="", observations=(), *, prompt=PROMPT, units=10, overhead=2,
            reserve=16, context=4096, truncated=False):
    """Units are supplied by a mock, never derived from text length."""
    if not prompt.strip() or truncated or len(observations) > 4:
        raise ValueError("incomplete prompt")
    if any(type(n) is not int or n < 0 for n in (units, overhead, reserve, context)):
        raise ValueError("bad mock units")
    if not units or not reserve or units + overhead + reserve > context or context > 8192:
        raise ValueError("context overflow")
    parts = (prompt, source, *observations)
    if sum(map(len, parts)) > MAX_REQUEST:
        raise ValueError("request too large")
    messages = [{"role": "user", "content": prompt}]
    if source:
        messages.append({"role": "user", "content": source})
    messages.extend({"role": "tool", "content": item} for item in observations)
    request = encode({"messages": messages, "model": "fixture-alias", "stream": False,
                      "max_tokens": reserve, "temperature": 0.0, "seed": 1})
    if len(request) > MAX_REQUEST:
        raise ValueError("request too large")
    return {
        "prompt_bytes": len(prompt.encode()), "source_bytes": len(source.encode()),
        "observation_bytes": [len(s.encode()) for s in observations],
        "request_bytes": len(request), "request_sha256": sha256(request),
        "mock_content_tokens": units, "mock_template_tokens": overhead,
        "completion_reserved": reserve, "context": context,
        "server_usage": None, "tokenizer_tokens": None, "reasoning_tokens": None,
    }


def mock_outcome(budget, usage, finish="stop"):
    if finish != "stop":
        return "incomplete"
    if not isinstance(usage, dict) or not usage:
        return "missing"
    keys = ("prompt_tokens", "completion_tokens", "total_tokens")
    p, c, total = (usage.get(k) for k in keys)
    if any(type(n) is not int or n <= 0 for n in (p, c, total)):
        return "malformed"
    if p != budget["mock_content_tokens"] + budget["mock_template_tokens"] or p + c != total:
        return "contradictory"
    if c > budget["completion_reserved"] or total > budget["context"]:
        return "overflow"
    return "complete"


def check_mock_completion(raw, budget):
    """Strict subset for a single synthetic reply, not a general OpenAI decoder."""
    if len(raw) > 2 * 1024 * 1024:
        raise ValueError("oversized")
    value = load_json(raw, "mock completion")
    if not isinstance(value, dict) or set(value) != {"model", "choices", "usage"}:
        raise ValueError("shape")
    if value["model"] != "fixture-alias":
        raise ValueError("alias")
    choices = value["choices"]
    if not isinstance(choices, list) or len(choices) != 1:
        raise ValueError("cardinality")
    expected = {"index": 0, "finish_reason": "stop",
                "message": {"role": "assistant", "content": "OK"}}
    if encode(choices[0]) != encode(expected):
        raise ValueError("unexpected choice")
    usage = value["usage"]
    status = mock_outcome(budget, usage)
    if status != "complete":
        raise ValueError(status)
    if set(usage) != {"prompt_tokens", "completion_tokens", "total_tokens"}:
        raise ValueError("unexpected mock usage")


def terminal(events, deadline):
    """Policy simulation in logical ticks. Invalidate late or abandoned work."""
    outcome = "incomplete"
    requested = closed = False
    previous = -1
    for tick, event in events:
        if type(tick) is not int or tick < previous or closed:
            raise ValueError("invalid trace")
        previous = tick
        if event not in {"startup", "ready", "request", "partial", "complete",
                         "shutdown", "cancel", "cleanup"}:
            raise ValueError("unknown event")
        if event == "cleanup":
            closed = True
        elif outcome in ("cancelled", "timeout"):
            continue
        elif tick >= deadline:
            outcome = "timeout"
        elif event == "cancel":
            outcome = "cancelled"
        elif event == "request" and not requested:
            requested = True
        elif event == "complete" and requested and outcome == "incomplete":
            outcome = "complete"
        elif event == "shutdown" and outcome == "complete":
            continue
        elif event == "partial" and requested and outcome == "incomplete":
            continue
        elif event not in ("startup", "ready") or requested:
            raise ValueError("invalid request sequence")
    return outcome if closed else "cleanup_unverified"


NATIVE = {
    "mock_protocol": (
        "loopback::contract::negative_wire_cases",
        "loopback::contract::expired_and_stalled_reads",
        "loopback::contract::two_sided_close_interrupts_incomplete_reader",
        "loopback::contract::characterize_duplicate_json",
        "runtime::contract::characterize_completion_gaps",
        "runtime::contract::synthetic_inventory_substitutions",
        "runtime::tests::known_affected_runtime_cannot_start_inference",
        "runtime::tests::approved_pin_and_inventory_only",
        "runtime::tests::incomplete_responses_keep_only_sanitized_finish_reason_and_usage",
        "runtime::tests::model_runtime_explicitly_disables_network_and_agent_surfaces",
    ),
    "trusted_process": (
        "runtime::contract::authenticated_round_trip_twice",
        "runtime::contract::refuses_bad_identity_and_permissive_auth",
        "runtime::contract::readiness_deadline_releases_listener",
        "runtime::contract::startup_failure_and_normal_exit",
        "runtime::contract::cancel_by_dropping_owner",
        "runtime::contract::credential_and_request_bounds",
        "process::tests::listener_identity_accepts_owned_and_rejects_foreign",
        "process::tests::abrupt_parent_exit_stops_heartbeat",
    ),
}
NATIVE["mock_protocol"] += (
    "contract::tests::reject_ambiguous_json", "contract::tests::pinned_choice_and_usage",
    "policy::tests::measurement_stops", "policy::tests::deadline_and_cancel_fences",
    "wire::tests::framing",
)
if sys.platform == "win32":
    NATIVE["mock_protocol"] += ("identity::tests::static_identity",
                                 "identity::tests::locked_fixture_inventory",
                                 "process::windows::ownership_fences", "windows::ownership_fences")
    NATIVE["trusted_process"] += (
        "windows::tests::ordinary_exit_and_foreign_listener", "tests::supervised_matrix",
    )
TESTS = sum(NATIVE.values(), ())
PYTHON = ("test_identity", "test_accounting", "test_usage", "test_deadlines", "test_report")


COMBINED_PYTHON = ("test_combined_ancestry", "test_combined_delta",
                   "test_combined_inventory", "test_combined_report")
TUI_TESTS = (
    "tui::screen::tests::allocation_limits_cover_both_buffers",
    "tui::screen::tests::failed_initial_size_or_resize_restores_once_without_rendering",
    "tui::screen::tests::cleanup_is_attempted_once_even_on_unwind_or_restore_failure",
    "tui::screen::tests::simulated_resize_never_uses_unchecked_backend_dimensions",
    "tui::tests::edit_clusters_paste_and_multiline_without_auto_submit",
    "tui::tests::only_control_shortcuts_ignore_ascii_case",
    "tui::tests::semantic_frames_resize_scroll_and_clear",
    "tui::tests::rendering_cannot_inject_terminal_commands",
    "explicit_capabilities_only", "native_reads_escape_controls_and_recover",
    "cancellation_and_foreign_or_late_results_never_succeed",
    "history_limits_cover_small_and_large_multibyte_events",
    "redirects_are_rejected_before_touching_terminal_or_project",
    "malformed_arguments_cannot_control_the_terminal",
    "ordinary_errors_keep_clap_guidance_and_exit_codes",
    "normal_cli_does_not_expose_mutation_or_exec", "release_version_matches_canonical_source",
    "inspect_deep_source_without_writes_or_model",
    "interactive_first_launch_works_without_runtime_or_model",
)
NOTICE_TESTS = {"test_patched_crate_is_pinned_and_in_osv_inventory": "test_audit_cargo.AuditTests",
                "test_vendor_notice": "test_package_native.NativePackageTests"}


def required(full, combined):
    controls = {"rust": TESTS, "python": PYTHON}
    if combined:
        controls["python"] += COMBINED_PYTHON
        if full:
            controls["rust"] += TUI_TESTS
            controls["acceptance"] = tuple(NOTICE_TESTS)
    return controls


def inspect_job(path, status, *, full=False, combined=False):
    """Reconstruct a passing job from the retained bytes. Local evidence is editable."""
    name = path.stem
    controls = required(full, combined)
    with path.open("rb") as stream:
        raw = stream.read(MAX_LOG + 1)
    if type(status) is not int or status != 0 or len(raw) > MAX_LOG or (not raw and name != "compile"):
        raise ValueError("failed runner or invalid log")
    text = raw.decode("utf-8", errors="replace").replace("\r\n", "\n")
    if combined:
        if (name == "compile" and raw
                or name == "doctor" and not text.startswith("Project root: ")
                or name == "guidance" and text.strip() != "Agent guidance metadata, index and relative links: pass"
                or re.search(r"^.* \.\.\. (?:FAILED|FAIL|ERROR)$", text, re.M)):
            raise ValueError("unexpected or failed job output")
    passed = skipped = None
    if name == "rust":
        rows = re.findall(r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; "
                          r"0 measured; (\d+) filtered out; finished in .+$", text, re.M)
        counts = [int(n) for n in re.findall(r"^running (\d+) tests?$", text, re.M)]
        passed = sum(int(p) for p, _, _ in rows)
        skipped = sum(int(s) for _, s, _ in rows)
        if (not passed or counts != [int(p) + int(s) for p, s, _ in rows]
                or len(rows) != len(re.findall("^test result:", text, re.M))
                or passed != len(re.findall(r"^test .+ \.\.\. ok$", text, re.M))
                or (combined and skipped != len(re.findall(r"^test .+ \.\.\. ignored(?:, .*)?$", text, re.M)))
                or (full and (any(int(f) for _, _, f in rows)
                              or "test normal_cli_does_not_expose_mutation_or_exec ... ok" not in text))
                or (not full and passed != len(TESTS))):
            raise ValueError("incomplete Rust discovery")
    elif name in ("python", "acceptance", "guidance_tests"):
        matches = re.findall(r"^Ran (\d+) tests? in [\d.]+s\n\nOK(?: \(skipped=(\d+)\))?$", text, re.M)
        if len(matches) != 1 or len(re.findall(r"^Ran \d+ tests? in ", text, re.M)) != 1:
            raise ValueError("missing or ambiguous unittest summary")
        total, skip = matches[0]
        skipped = int(skip or 0)
        passed = int(total) - skipped
        if (passed <= 0 or passed != len(re.findall(r" \.\.\. ok$", text, re.M))
                or skipped != len(re.findall(r" \.\.\. skipped .+$", text, re.M))
                or (name == "python" and (int(total) > len(controls["python"])) != full)):
            raise ValueError("incomplete unittest discovery")
    # Conservative discovery floors below the preserved full-suite totals.
    # Leave room for platform-specific controls and explicit skips.
    floors = {"rust": 100, "python": 300, "acceptance": 30, "guidance_tests": 6}
    if full and name in floors and passed < floors[name]:
        raise ValueError("insufficient full-suite coverage")
    for test in controls.get(name, ()):
        suite = NOTICE_TESTS.get(test, "test_runtime_contract.Controls")
        prefix = ("test " + re.escape(test) if name == "rust" else
                  re.escape(test) + r" \(" + re.escape(suite) + r"(?:\." + re.escape(test) + r")?\)")
        if re.findall("^" + prefix + r" \.\.\. (.*)$", text, re.M) != ["ok"]:
            raise ValueError("missing, duplicate or failed control " + test)
    return {"sha256": sha256(raw), "exit": status, "outcome": "pass",
            "passed": passed, "skipped": skipped}


def evidence(head, results, logs, *, full=False, identity=None):
    groups = [*NATIVE.items(), ("mock_protocol", PYTHON)]
    if identity is not None:
        groups.append(("scope", COMBINED_PYTHON))
        if full:
            groups.extend([("native_tui", TUI_TESTS), ("dependency", NOTICE_TESTS)])
    return {
        **({"combined": identity} if identity is not None else {}),
        "schema": 6 if identity is not None else 5, "jobs": logs, "review": REVIEW,
        "suite": "full" if full else "focused", "source": head, "base": BASE, "platform": platform.system(),
        "arch": platform.machine(), "fixture_sha256": sha256(encode(FIXTURE)),
        "examples": [account(), account("π", ("one", "two"), units=24, overhead=6)],
        "cases": [{"id": name, "kind": kind, "expected": "pass", "observed": results.get(name, "missing")}
                  for kind, names in groups for name in names],
        "runtime_evidence": None, "model_evidence": None, "semantic_correctness": None,
        "launch_authorized": False,
    }


def validate(raw, head, directory, *, full=False, identity=None):
    """Validate a successful report. Structural checks cannot authenticate a run."""
    jobs = ["rust", "python"]
    if full:
        jobs.extend(["acceptance", "compile", "doctor", "guidance", "guidance_tests"])
    combined = identity is not None
    logs = {name: inspect_job(directory / (name + ".log"), 0, full=full, combined=combined)
            for name in jobs}
    tests = sum(required(full, combined).values(), ())
    expected = evidence(head, dict.fromkeys(tests, "pass"), logs, full=full, identity=identity)
    if len(raw) > MAX_REPORT or encode(load_json(raw, "report")) != encode(expected):
        raise ValueError("incomplete, failed or stale controls")


def git_bytes(*args):
    return subprocess.check_output(["git", "--no-replace-objects", *args], cwd=ROOT, timeout=30)


def git(*args):
    return git_bytes(*args).decode().strip()


def entries(tree):
    # NUL delimiters preserve unusual names. Keep mode, object type and blob ID.
    return {path: meta for meta, path in
            (row.split("\t", 1) for row in git("ls-tree", "-rz", tree).rstrip("\0").split("\0"))}


def check_delta(expected, actual):
    if expected.keys() != actual.keys():
        raise ValueError("added or removed path")
    for path, original in expected.items():
        candidate = actual[path]
        if candidate != original and not (
                path in RECONCILE and original.startswith("100644 blob ")
                and candidate.startswith("100644 blob ")):
            raise ValueError("unreviewed blob or mode: " + path)


def combined_identity(head):
    # No caller-supplied review pins. The dependency verifier is itself pinned
    # by the tree comparison before it is imported (requires Python 3.11+).
    for commit in (MAIN, RUNTIME, TUI):
        git("merge-base", "--is-ancestor", commit, head)
    tree = git("rev-parse", head + "^{tree}")
    check_delta(entries(UNION), entries(tree))
    if git("rev-parse", head + ":rust/vendor/crossterm") != VENDOR:
        raise ValueError("unexpected vendor tree")
    from acceptance.audit_cargo import VENDOR_SHA256, verify_vendor
    verify_vendor(ROOT / "rust")
    canonical = git_bytes("show", head + ":rust/Cargo.lock")
    checkout = (ROOT / "rust/Cargo.lock").read_bytes()
    if sha256(canonical) != LOCK or checkout not in (canonical, canonical.replace(b"\n", b"\r\n")):
        raise ValueError("unexpected Cargo.lock")
    scope = {"integrated_base": MAIN, "runtime_candidate": RUNTIME, "tui_candidate": TUI,
             "union_tree": UNION, "reconciliation": RECONCILE, "lock_git_sha256": LOCK,
             "vendor_tree": VENDOR, "vendor_sha256": VENDOR_SHA256}
    return {"tree": tree, "scope": scope, "scope_sha256": sha256(encode(scope)),
            "lock_checkout_sha256": sha256(checkout)}


def preflight():
    if git("status", "--porcelain", "--untracked-files=all"):
        raise ValueError("clean committed checkout required")
    head = git("rev-parse", "HEAD")
    git("merge-base", "--is-ancestor", REVIEW, head)
    # Schema 5 is confined to the original stack and its exact main integration.
    standalone = head == MAIN or git("merge-base", RUNTIME, head) == head
    identity = None if standalone else combined_identity(head)
    allowed = {".agents/skills/tinybuilder-release/SKILL.md", "docs/PROJECT_STATUS.md",
               "docs/research/2026-12-15-review-corrections.md", "tests/test_runtime_contract.py", "docs/research/2026-12-14-runtime-eligibility.md",
               "benchmarks/runtime_contract.py", "docs/research/2026-12-14-runtime-phase2.md",
               "rust/src/process.rs", "rust/src/process_windows.rs", "rust/examples/runtime_smoke.rs"}
    allowed.update(f"rust/examples/smoke/{name}.rs" for name in
                   ("contract", "fixture", "identity", "policy", "windows", "wire"))
    if set(git("diff", "--no-renames", "--name-only", REVIEW, head if standalone else RUNTIME).splitlines()) - allowed:
        raise ValueError("changes outside stacked review")
    # Prove the original extraction separately from the narrow F2 correction.
    reviewed = "d5acd6a3c5788a99aa4f44d40141dea1c9026266"
    git("merge-base", "--is-ancestor", reviewed, "HEAD")
    if git("rev-parse", "HEAD:rust/src/process_windows.rs") != "7ea863b8a64d2b1f17c7805f60c40b84979de989":
        raise ValueError("unexpected Windows ownership revision")
    outer = git("show", "HEAD:rust/src/process.rs")
    shared = git("show", f"{reviewed}:rust/src/process_windows.rs")
    original = "mod windows {\n" + "\n".join("    " + line if line else ""
                                             for line in shared.splitlines()) + "\n}"
    if outer.replace('#[path = "process_windows.rs"]\nmod windows;', original) != git(
            "show", f"{REVIEW}:rust/src/process.rs"):
        raise ValueError("product ownership implementation changed")
    historical = verify_historical()
    if (ROOT / "docs/research/evidence/matched-report.json").read_bytes() != historical:
        raise ValueError("historical report changed")
    return head, identity


def run(directory, full):
    head, identity = preflight()
    controls = required(full, identity is not None)
    directory.mkdir(parents=True, exist_ok=False)
    cargo = ["cargo", "test", "--manifest-path", "rust/Cargo.toml", "--offline", "--locked"]
    python = [sys.executable, "-m"]
    jobs = {
        "rust": cargo + (["--all-targets"] if full else ["--lib", "--example", "runtime_smoke", "--", "--exact", *TESTS]),
        "python": python + ["unittest", "discover", "-s", "tests", "-v", "-b"] +
                  ([] if full else ["-p", "test_runtime_contract.py"]),
    }
    if full:
        jobs.update(acceptance=python + ["unittest", "discover", "-s", "acceptance", "-v", "-b"],
                    compile=python + ["compileall", "-q", "tinybuilder", "benchmarks", "acceptance"],
                    doctor=python + ["tinybuilder", "doctor", "--project", "."],
                    guidance=[sys.executable, ".agents/check_guidance.py"],
                    guidance_tests=[sys.executable, ".agents/test_check_guidance.py", "-v"])
    results, failures, logs = {}, {}, {}
    for name, cmd in jobs.items():
        path = directory / (name + ".log")
        try:
            with path.open("xb") as log:
                result = subprocess.run(cmd, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT,
                                        timeout=600 if full else 240)
        except (OSError, subprocess.TimeoutExpired) as error:
            failures[name] = type(error).__name__
            continue
        try:
            logs[name] = inspect_job(path, result.returncode, full=full, combined=identity is not None)
        except (OSError, ValueError) as error:
            failures[name] = str(error)
            logs[name] = {"exit": result.returncode, "outcome": "failed"}
            continue
        results.update(dict.fromkeys(controls.get(name, ()), "pass"))
        print(name, result.returncode, path.name, flush=True)
    report = evidence(head, results, logs, full=full, identity=identity)
    try:
        if preflight() != (head, identity):
            failures["checkout"] = "changed"
    except (OSError, ValueError, subprocess.SubprocessError):
        failures["checkout"] = "preflight failed"
    if failures:
        report["failures"] = failures
    raw = json.dumps(report, indent=2).encode() + b"\n"
    (directory / "report.json").write_bytes(raw)
    if failures:
        print("Failed checks:", failures, file=sys.stderr)
    validate(raw, head, directory, full=full, identity=identity)
    print(f"{len(results)} controls passed on {head}. Actual runtime and model remain unqualified.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="new ignored directory, e.g. build/controls-1")
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--validate", action="store_true")
    args = parser.parse_args()
    if args.validate:
        head, identity = preflight()
        with (args.directory / "report.json").open("rb") as stream:
            validate(stream.read(MAX_REPORT + 1), head, args.directory, full=args.full, identity=identity)
        print("Model-free report matches this checkout and host.")
    else:
        run(args.directory, args.full)


if __name__ == "__main__":
    main()
