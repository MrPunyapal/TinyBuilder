# Bounded local Laravel reliability gate

The single successful ChoreItem run is separate evidence. It was followed
by independent oracle-generated Laravel acceptance: 4 tests, 87 assertions,
all green on 8d7e9db (GitHub Actions run 51349718187, job 158641920275).
The complete plan and all five artifact byte strings matched the pre-run frozen
human oracle before the trusted PHP tests.

The next corpus is frozen in
`evidence/tool-first-laravel-intent/reliability-tasks.json`: six fresh
supported one-resource Laravel CRUD requests and two unsupported controls.
Select no tasks after observing output. Correctness is exact identity,
all field names, types, lengths, optionality and web UI intent; field order
is not semantic. An explicit unsupported refusal is required for the two
unrepresentable requests. Truncation, parse errors, wrong specs, incorrect
refusals or technical failures are not success. Record every attempted
case and never substitute, rerun or repair a response. No model-proposed PHP
is executed. A passing score qualifies this fixed corpus and existing CPU
profile, not arbitrary natural language, cross-platform runtime support,
or release readiness.

Run the real `laravel-build` product CLI with the pinned existing CPU
runtime and GGUF, one fresh supervised process per task. Record the exact
binary and case corpus hashes, available RAM, response status, cleanup,
time/tokens and the independent comparison. No additional model inference
without owner approval for these eight attempts.
