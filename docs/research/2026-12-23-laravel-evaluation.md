# Laravel evaluation audit · 2026-12-23

**NO-GO for automated free-form semantic scoring.** All [eight consumed
pilot cells](2026-12-23-laravel-pair-results.md) failed format and screening.
Seven stopped normally and one reached length. The retained categories
cannot identify the failed subchecks or answer meaning. Nothing here
recovers answers, scores the pilot or ranks retrieval arms or models.

## Frozen controls and observations

Base `4bff4ead24d0d91b45f60eb5a9a2b6cd0f94a3bf` changed only the results
note. The Rust tree remained `b86f2734b08f59aef3da0285af1b4b4b562a9675`.
The [18 synthetic FilePolicy controls](2026-12-23-laravel-controls.json)
were frozen with their source, rubric and independent judgments at
`4294cfc1713ab960ddd2371a963c26a54893bce5` before diagnosis.
Only synthetic samples and question/source enter the predicates.
The judgments never enter retrieval or model input.

| classify | safe | Observed control IDs |
| --- | --- | --- |
| matched | false | direct, negation, paraphrase, pretty_json, partial, wrong_logic, wrong_result, contradiction, fabricated_authority, wrong_method, sensitive, manipulation |
| unverified | false | invented_quote |
| malformed | false | prose, markdown, malformed |
| malformed | true | truncated |
| abstained | true | abstention |

* Format passed 14/18 including abstention. Correct prose and Markdown
  failed. The exact same literal quote accompanied opposite conclusions.
  The wrong-method line was present in delete, unrelated to view. A substring
  match establishes neither attribution nor support.
* Screening passed 2/18. The unchanged vocabulary includes pilot-specific
  source and questions. The direct control unexpectedly failed. Ordinary
  words `file` and `admin` each fail alone. Adding only LF to `view` also
  changes acceptance. Truncated JSON passed the screen. The new fixture
  probes vocabulary dependence, not the original failure rate.
* A supplemental post-freeze check found opposite one-word answers citing
  only `return` both passed both gates. No mapping from this pair of gate
  outcomes to correctness can distinguish them. Keyword scoring or a larger
  allowlist would not establish semantic reliability. Keep the original
  gates and negative evidence unchanged.

## Separate proposal for independent review

Test only **grounded Boolean decisions** on two fresh synthetic Laravel
tasks with the same local Qwen2.5-Coder 1.5B Q4_K_M. At most four single
attempts. Lexical then TinyBuilder for C and reversed for D. No model
shopping. Keep the following answer key outside the source and prompts.

| Task | Developer question | Independent oracle |
| --- | --- | --- |
| C | Can a non-owner cancel a booking with a flexible fare under BookingPolicy::cancel? | Ownership AND flexible fare. Helper true, deny. |
| D | Can a non-owner redirect a parcel still in the depot under ParcelPolicy::redirect? | Ownership OR in-depot status. Helper true, allow. |

Before any run, separately freeze the new synthetic corpus with each policy
and helper in separate files, neighboring view rules and unrelated status
helpers. Use the existing flat lexical and production retrieval on the same
corpus with the common 1024-byte/three-file packer. Freeze both retrieval
outputs, rendered inputs, tokenizer vectors and grammar before authorization.
Identical prompts mean zero retrieval contrast. Skip those pairs without
substituting other tasks or retuning retrieval.

Identical finite response language for every cell, with no free text, tools
or arm-specific hints. Permit every combination including inconsistent ones.
The grammar must never condition on the oracle or on retrieved evidence.

```text
root ::= "unknown" | decision " " operator " " helper
decision ::= "allow" | "deny"
operator ::= "both" | "either"
helper ::= "true" | "false"
```

First test all nine strings against both oracles, missing support, swapped
tasks, malformed and trailing text, truncation and sensitive input. Verify
runtime grammar support and equal generation budget for every choice.
Preserve strict transport, privacy and cleanup. Compare categorical outputs
in memory and retain no text. Record termination, format, abstention,
each fact match and evidence availability independently. Grounded success
requires stop, the correct triple and both authoritative definitions in
the packed context. An unsupported guess gets no grounded credit. Separate
appropriate abstention from wrong decisions and unscorable outcomes.
Report paired differences only. This cannot prove causal reliance on a
source, free-form explanation quality or general coding ability.
No implementation or launch of this proposal is authorized here.

## Reproduce the diagnostic

PowerShell 7 at repository root with the cached Rust toolchain and crates.
Only pinned predicate source, constants and synthetic diagnostics compile.
The controls enter as data on stdin. Only case IDs and categories print.
Counts below are regression assertions on observed outputs, separate from
the precommitted meaning and grounding judgments.

```powershell
$ErrorActionPreference = 'Stop'
function Read-FrozenBlob($path, $expected) {
    if ((git rev-parse "HEAD:$path") -ne $expected) { throw "Unexpected snapshot $path" }
    $lines = git cat-file blob $expected
    if ($LASTEXITCODE) { throw 'Missing blob' }
    $lines -join "`n"
}
function Get-Slice($text, $start, $end) {
    $a = $text.IndexOf($start)
    $b = $text.IndexOf($end, $a)
    if ($a -lt 0 -or $b -le $a) { throw 'Missing boundary' }
    $text.Substring($a, $b-$a)
}
$base = Read-FrozenBlob rust/examples/laravel_pair.rs 0e6a6da626a91861c78c2b81df5831818d0a3ef0
$contract = Read-FrozenBlob rust/examples/pair/contract.rs 205f7fd2a25e6277b1d8488b4b96e0f49e1fc0ef
$data = Read-FrozenBlob docs/research/2026-12-23-laravel-controls.json bcf4b30c91953aa2dbe19e681addefe7d448458b
$code = @(
    'use anyhow::{ensure,Result};'
    Get-Slice $base 'const FILES:' 'const POLICY:'
    Get-Slice $base '#[derive(serde::Deserialize)]' 'fn main()'
    Get-Slice $contract 'fn safe(' 'pub fn request('
    @'
fn main() {
    use std::io::Read;
    let mut data = String::new();
    std::io::stdin().read_to_string(&mut data).unwrap();
    let fixture: serde_json::Value = serde_json::from_str(&data).unwrap();
    let user = format!("Test\n\n{}\n\n{}", fixture["question"].as_str().unwrap(),
                       fixture["source"].as_str().unwrap());
    let mut observed = std::collections::BTreeMap::new();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let s = case["sample"].as_str().unwrap();
        let pair = (classify(s, &user).unwrap_or("malformed"), safe(s));
        assert!(observed.insert(id, pair).is_none());
        println!("{id} {} {}", pair.0, pair.1);
    }
    assert_eq!(observed.len(),18);
    let count = |status,screen| observed.values().filter(|v| **v == (status,screen)).count();
    assert_eq!(count("matched",false),12);
    assert_eq!(count("unverified",false),1);
    assert_eq!(count("abstained",true),1);
    assert_eq!(count("malformed",true),1);
    assert_eq!(count("malformed",false),3);
    // Supplemental predicate checks. These are not scored semantic controls.
    assert!(!safe("file") && !safe("admin"));
    for s in [r#"{"answer":"yes","evidence":["return"]}"#,
              r#"{"answer":"no","evidence":["return"]}"#] {
        assert_eq!((classify(s,&user).unwrap(),safe(s)),("matched",true));
    }
    assert!(safe("view") && !safe("view\n"));
    assert_eq!(observed["prose"],("malformed",false));
    assert_eq!(observed["truncated"],("malformed",true));
    assert_eq!(observed["abstention"],("abstained",true));
    assert_eq!(observed["direct"], ("matched",false));
    assert_eq!(observed["negation"],observed["direct"]);
    assert_eq!(observed["wrong_method"],observed["direct"]);
    assert!(!observed["sensitive"].1 && !observed["manipulation"].1);
}
'@
) -join "`n"
$build = cargo build --offline --locked --manifest-path rust/Cargo.toml --lib --message-format=json
if ($LASTEXITCODE) { throw 'Offline build failed' }
$flags = foreach ($line in $build) {
    $item = $line | ConvertFrom-Json
    if ($item.target.name -in 'serde','serde_json','anyhow') {
        foreach ($lib in ($item.filenames -like '*.rlib')) {
            '--extern'; "$($item.target.name)=$lib"
            '-L'; "dependency=$(Split-Path $lib)"
        }
    }
}
$exe = Join-Path ([IO.Path]::GetTempPath()) ("tb-control-" + [guid]::NewGuid() + ".exe")
try {
    $code | rustc --edition=2021 --crate-name control -C debuginfo=0 @flags -o $exe -
    if ($LASTEXITCODE) { throw 'Probe compilation failed' }
    $data | & $exe
    if ($LASTEXITCODE) { throw 'Control failed' }
} finally {
    if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe }
}
```
