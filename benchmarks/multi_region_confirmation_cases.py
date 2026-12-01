"""Held-out, authored retrieval fixtures. Only source text enters the probe roots."""

from .excerpt_confirmation_cases import Case, Span


# Language, path, repeated identifier, two scopes, an independent rule,
# and short-file evidence. The text is inspected as inert source.
LINEAGES = (
    ("clinic", "//", "app/Services/IntakeWorkflow.php", "checkCoverage",
     ("public function checkCoverage($visit) {", "    return $visit->payer->isActive();", "}"),
     ("private function checkCoverage($transfer) {", "    return $transfer->expires_at > now();", "}"),
     ("// Intake queue escalation requires supervisor acknowledgment.",),
     "src/clinic_config.php", "const INTAKE_TIME_ZONE = 'UTC';",
     "Where is payer eligibility checked, where does the transfer expiry check live, and who acknowledges queue escalation?"),
    ("tide", "//", "internal/stream/filter.go", "filterReading",
     ("func filterReading(sample Reading) bool {", "    return sample.Salinity > 2", "}"),
     ("func filterReading(replay Reading) bool {", "    return replay.ChecksumOK", "}"),
     ("// Turbidity alarms use the previous accepted reading as their reference.",),
     "internal/config.go", "const TidePacketLimit = 1024",
     "Find the salinity filter, replay checksum check, and turbidity alarm reference."),
    ("parcel", "//", "app/Domain/Parcel/Manifest.php", "queueManifest",
     ("public function queueManifest($export) {", "    return $this->signDispatch($export);", "}"),
     ("protected function queueManifest($return) {", "    return $this->registerRefund($return);", "}"),
     ("// Manifest batching groups labels by depot before sorting by weight.",),
     "config/parcel.php", "const PARCEL_RETRY_LIMIT = 5;",
     "Find dispatch signing, the refund registration path, and the depot batching rule."),
    ("observatory", "#", "observatory/array/receiver.py", "pulseWindow",
     ("def pulseWindow(calibration):", "    return calibration.dark_frame.mean()"),
     ("def pulseWindow(science):", "    return science.exposure_seconds"),
     ("# Antenna alignment is repeated after a thermal reset.",),
     "observatory/options.py", "ANTENNA_SAMPLE_COUNT = 32",
     "Locate both the dark frame average and exposure duration, plus the antenna alignment rule."),
    ("invoice", "//", "app/Billing/Adjustment.ts", "roundCharge",
     ("function roundCharge(estimate) {", "    return Math.floor(estimate.subtotal);", "}"),
     ("function roundCharge(payment) {", "    return Math.round(payment.settlement);", "}"),
     ("// Credits apply to the next settlement before a reminder is issued.",),
     "app/Billing/config.ts", "export const INVOICE_BATCH_SIZE = 64;",
     "Locate rounding for the subtotal and the settlement amount, and the credits rule for reminders."),
    ("forest", "//", "crates/survey/src/plots.rs", "publish_plot",
     ("fn publish_plot(seedling: Plot) -> bool {", "    seedling.canopy_height > 10", "}"),
     ("fn publish_plot(registry: Plot) -> bool {", "    registry.signature.is_some()", "}"),
     ("// An erosion survey requires a second observer after a wildfire.",),
     "crates/survey/src/options.rs", "const SURVEY_GRID_WIDTH: usize = 24;",
     "Find the canopy height criterion, registry signature check, and wildfire survey observer rule."),
)


def fixtures():
    for i, (name, comment, path, identifier, early, late, rule, short_path, setting, query) in enumerate(LINEAGES):
        # Deliberately vary position and order across lineages.
        blocks = (early, rule, late) if i % 2 == 0 else (rule, late, early)
        source = []
        spans = {}
        for j, block in enumerate(blocks):
            source.extend(f"{comment} Historical sector index {n:03d} and archived maintenance notes for the facilities."
                          for n in range(32 + i * 7 if j == 0 else 180 + j * 27 + i * 4))
            first = len(source) + 1
            source.extend(block)
            spans[block] = Span(path, first, len(source), block == rule)
        # Distinct path and source content provide a same-repository lexical distractor.
        distractor_path = f"archive/{name}_index{path[path.rindex('.'):]}"
        sources = {
            path: "\n".join(source) + "\n",
            short_path: setting + "\n",
            distractor_path: f"{comment} Index of retired {name} maintenance records.\n",
        }
        short = Span(short_path, 1, 1, False)
        setting_words = setting.split("=")[0].split(":")[0].split()[-1]
        setting_query = setting_words.replace("_", " ").lower()
        cross_file = i % 2 == 0
        cases = (
            Case(name, f"{name}-distinct", "distant",
                 query + (f" Also find the {setting_query}." if cross_file else ""),
                 (spans[early], spans[late], spans[rule]) + ((short,) if cross_file else ())),
            Case(name, f"{name}-repeat", "distant",
                 f"Find both definitions of {identifier}.", (spans[early], spans[late])),
            Case(name, f"{name}-rule", "single", f"Find this rule. {rule[0].removeprefix(comment).strip()}", (spans[rule],)),
            Case(name, f"{name}-short", "short", f"Find the {setting_query}.", (short,)),
        )
        yield name, sources, cases
