# Existing normalized retrieval: post-hoc diagnostic, 2026-12-23

After the pre-frozen C/D comparison closed with both pairs identical, we ran
the **already-existing, unchanged** opt-in `retrieve_lab(..., Normalized)`
on the same two observed development tasks. This is post-hoc and does not
replace either frozen arm or change its result.

The prior independently frozen [retrieval confirmation](2026-11-28-retrieval-confirmation.md)
reported normalized retrieval complete for 20/25 positive Laravel tasks,
versus 9/25 for its selective baseline. That evidence had different budgets
and is not a measure of this pilot or current production behavior; it also
missed its 90% gate and showed worse negative-query abstention.

Three repeated retrievals per task gave the same chosen source under the
unchanged 3-file/1024-byte whole-file packer. Exact returned payloads matched
the frozen corpus.

| Task | Existing production | Normalized lab packed files | Source bytes | Complete required evidence |
|---|---|---|---:|---|
| C | Missing Booking model helper | app/Policies/BookingPolicy.php; app/Models/Booking.php; app/Http/Resources/BookingResource.php | 1023 | yes |
| D | Missing Parcel model helper | app/Policies/ParcelPolicy.php; app/Http/Controllers/ParcelController.php | 806 | no |

For D, normalized found the model at rank three, but the first two files
consumed 806 bytes and the whole model with path and separator would not
fit the remaining 218 bytes. We did not change the budget or reorder
files to make it pass.

This is a promising diagnostic direction: normalize identifiers (including
camel case) and improve source-context packing separately. It is not a
new held-out test or a basis to enable an experimental default. The next
fixed real-repository diagnostic uses the unchanged public basic-crud
snapshot, the current production retrieval and the existing normalized
lab under a common realistic byte/file cap. Freeze the developer questions
and external oracle before observing any retrieval output. No PHP, candidate
code, models, or Codex turns were run.
