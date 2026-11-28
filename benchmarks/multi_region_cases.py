"""Frozen model-free cases for the bounded multi-region prototype."""

from .excerpt_confirmation_cases import Case, Span


# Each repository has one long source, one short source and three queries.
# The required intervals are grader data and are never written into the repo.
REPOSITORIES = (
    ("wind-tunnel", ".py",
     ("def calibrate_airfoil(chord): return chord * 2",
      "def record_vibration(sample): return sample.frequency",
      "def write_pressure_trace(pressure): return tuple(pressure)"),
     (False, False, False), "def tunnel_units(): return 'm/s'",
     ("Find airfoil calibration, vibration recording and pressure trace writing.",
      "Find the vibration recording function.", "Find tunnel units."), (0, 1, 2), 1),
    ("orchard-ledger", ".rb",
     ("# The irrigation ledger requires a reservoir reading before dispensing water.",
      "# Record orchard allotment transfers before closing the daily ledger.",
      "def orchard_label(id); id.to_s; end"),
     (True, True, False), "def orchard_timezone; 'UTC'; end",
     ("Find the irrigation reservoir rule and the allotment transfer rule.",
      "Find the reservoir rule before dispensing water.", "Find orchard timezone."),
     (0, 1), 0),
    ("signal-clock", ".rs",
     ("fn clock_holdover_after_dropout() -> u32 { 30 }",
      "// Clock recovery after relock requires an operator acknowledgement.",
      "fn clock_status() -> bool { true }"),
     (False, True, False), 'const CLOCK_VERSION: &str = "1";',
     ("Show the clock holdover after dropout and acknowledgement after relock.",
      "Show the clock recovery acknowledgement rule.", "Find clock version."),
     (0, 1), 1),
    ("warehouse-lift", ".ts",
     ("function lockGate() { return 'closed'; }",
      "function lockGate() { return 'latched'; }",
      "// Document the rack inspection record."),
     (False, False, True), "export const rackHumidityLimit = 70;",
     ("Show both uses of lockGate.", "Find the rack inspection record.", "Find rack humidity limit."),
     (0, 1), 2),
)


def fixtures():
    for repo, suffix, regions, docs, short, queries, distant, single in REPOSITORIES:
        long_name, short_name = f"src/operations{suffix}", f"src/settings{suffix}"
        comment = "#" if suffix in (".py", ".rb") else "//"
        entries = []
        spans = []
        for index, region in enumerate(regions):
            if index:
                entries += [f"{comment} Historical maintenance index {n:03d}: circuit inventory log and seasonal notes."
                            for n in range(200)]
            entries.append(region)
            spans.append(Span(long_name, len(entries), len(entries), docs[index]))
        sources = {long_name: "\n".join(entries) + "\n", short_name: short + "\n"}
        cases = [
            Case(repo, f"{repo}-distant", "distant", queries[0], tuple(spans[i] for i in distant)),
            Case(repo, f"{repo}-single", "single", queries[1], (spans[single],)),
            Case(repo, f"{repo}-short", "short", queries[2], (Span(short_name, 1, 1, False),)),
        ]
        yield repo, sources, cases
