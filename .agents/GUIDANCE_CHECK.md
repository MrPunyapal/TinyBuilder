# Check repository guidance

Run from the TinyBuilder repository root. This model-free checker uses only the Rust standard library. It does not fetch URLs or change files.

On Linux and macOS:

```sh
rustc --edition=2021 .agents/check_guidance.rs -o /tmp/tinybuilder-check-guidance
/tmp/tinybuilder-check-guidance .
```

On Windows (PowerShell):

```powershell
$checker = Join-Path $env:TEMP 'tinybuilder-check-guidance.exe'
rustc --edition=2021 .agents/check_guidance.rs -o $checker
& $checker .
```

Use `rustc --edition=2021 --test .agents/check_guidance.rs` to build the synthetic test suite. The legacy Python checker remains temporarily for the historical qualification harness until that caller is migrated.
