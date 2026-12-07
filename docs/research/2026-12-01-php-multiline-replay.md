# Bounded multiline PHP signature replay

Hold integration. The prototype recovered Ramsey UUID's
`DceSecurityGenerator::generate` and reached **18/20 complete tasks
and 18/20 spans** on the known cohort. Brick Math exceeded 20% in
all six repeated comparisons when ranking was enabled and in all
three comparisons with ranking disabled. The prototype stays in the
disposable worktree.

The experiment extends the [three syntax ablations](2026-12-01-php-syntax-ablation.md)
from base `902f35701eeaf52d584a375912f9bb1b7b372e8b`. The
Windows candidate SHA-256 was
`c005b30fa5917712d6ff5d82d49b0f12aa806c783ad1d3301118d016c057f63d`.
It recognizes a matched declaration ending with an opening
parenthesis, up to 12 continuation lines, simple typed parameters
with optional `null` defaults and trailing commas, and a closing
line with an optional simple return type and an opening brace.
The header is capped at 256 bytes and each continuation at 128.
More complex signatures fall back.

All nine disposable controls passed, including exact method bytes,
unfinished and overlong headers, duplicate declarations, a real PHP
exit, unsupported defaults, abstract signatures, and fake
declarations in comments and strings. The paired 20-task runs both
preserved all prior ordinary outputs and reported zero wrong owners
or evidence violations. Ramsey's result was the only payload change
against the combined syntax prototype. Ranking changed none of the
20 candidate payloads. Source inventories matched the frozen digests
and stayed unchanged.

| Series | Brick original median | Brick candidate median | Overhead |
| --- | ---: | ---: | ---: |
| Paired 1 | 3.469 ms | 4.432 ms | 27.76% |
| Paired 2 | 3.227 ms | 4.237 ms | 31.30% |
| Paired 3 | 3.391 ms | 4.281 ms | 26.25% |
| Rank ablation 1 | 3.581 ms | 4.526 ms | 26.39% |
| Rank ablation 2 | 3.520 ms | 4.404 ms | 25.11% |
| Rank ablation 3 | 3.467 ms | 4.415 ms | 27.34% |

The rank-ablation table rows use the unranked candidate. The ranked
candidate in those same sweeps ran 22.20%, 29.23% and 28.18%
above the original. Each series begins with the 20-task run. The
second and third sweeps repeat Brick Math only, with rotated
launch order and nine samples per task and arm. The remaining
latency should be measured in the shared alignment and selected-file
observation path. The known cohort is development data.
[Raw measurements and binary hashes](../../benchmarks/results/2026-12-01-php-multiline-replay.json)

## Reproduce

Prepare the baseline and combined syntax binaries as in the
[syntax report](2026-12-01-php-syntax-ablation.md). Leave the combined
syntax variant applied in that same disposable checkout. Use the
additional scripts from this report's diagnostics directory.

```powershell
$diag = 'E:/path/to/PR-26/benchmarks/diagnostics/php-syntax-20261201'
$scratch = (Get-Location).Path
python "$diag/multiline.py"
cargo build --manifest-path rust/Cargo.toml --release --locked --offline --example retrieval_lab
Copy-Item rust/target/release/examples/retrieval_lab.exe multiline.exe
$env:PYTHONPATH = $scratch
python "$diag/multiline_controls.py" $scratch
python "$diag/multiline_replay.py" $scratch E:/php-lexer-trees
python "$diag/multiline_replay.py" $scratch E:/php-lexer-trees --rank-ablation
```

The existing benchmark guidance covers the controls and replay method.
Fresh qualification remains pending the latency result.
