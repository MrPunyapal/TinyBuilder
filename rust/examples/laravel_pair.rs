//! Frozen Laravel pair. Default output is always an offline preview.
#![cfg_attr(not(windows), allow(dead_code))]
#[cfg(windows)]
#[path = "smoke/development.rs"]
mod admission;
#[allow(dead_code)]
#[path = "smoke/diagnostic.rs"]
mod diagnostic;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/driver.rs"]
mod driver;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/fixture.rs"]
mod fixture;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/identity.rs"]
mod identity;
#[allow(dead_code)]
#[path = "smoke/policy.rs"]
mod policy;
#[allow(dead_code)]
#[path = "smoke/contract.rs"]
mod smoke;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/windows.rs"]
mod windows;
#[allow(dead_code)]
#[path = "smoke/wire.rs"]
mod wire;

#[path = "pair/contract.rs"]
mod contract;
#[cfg(windows)]
#[path = "pair/live.rs"]
mod live;
#[path = "pair/reference.rs"]
mod reference;
use anyhow::{ensure, Result};
use sha2::{Digest, Sha256};
use tinybuilder::{context::retrieve, project::Project};

const FILES: &[(&str, &str)] = &[
    (
        "app/Http/Controllers/ExportController.php",
        r#"<?php
namespace App\Http\Controllers;
use App\Jobs\BuildExport;
use Illuminate\Http\Request;

class ExportController {
    public function store(Request $request) {
        $rows = $request->validate(['rows' => 'required|integer|min:1'])['rows'];
        BuildExport::dispatch($rows)->onQueue(config('exports.queues.'.($rows > 500 ? 'bulk' : 'normal')));
        return response()->noContent();
    }
}
"#,
    ),
    (
        "config/exports.php",
        r#"<?php
return [
    'queues' => ['normal' => 'reports', 'bulk' => 'warehouse'],
    'archive' => ['normal' => 'backup', 'bulk' => 'cold'],
];
"#,
    ),
    (
        "app/Jobs/BuildExport.php",
        r#"<?php
namespace App\Jobs;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

class BuildExport implements ShouldQueue {
    use Queueable;
    public function __construct(public int $rows) {}
    public function handle() {
        logger()->info('Export started', ['rows' => $this->rows]);
    }
}
"#,
    ),
    (
        "app/Policies/InvoicePolicy.php",
        r#"<?php
namespace App\Policies;
use App\Models\{Invoice, User};

class InvoicePolicy {
    public function view(User $user, Invoice $invoice): bool {
        return $user->team_id === $invoice->team_id;
    }

    public function refund(User $user, Invoice $invoice): bool {
        return $this->view($user, $invoice) && !$invoice->isLocked();
    }
}
"#,
    ),
    (
        "app/Models/Invoice.php",
        r#"<?php
namespace App\Models;
use Illuminate\Database\Eloquent\Model;

class Invoice extends Model {
    public function isLocked(): bool {
        return $this->status === 'settled' || $this->disputed_at !== null;
    }

    public function canArchive(): bool {
        return $this->status === 'void';
    }
}
"#,
    ),
    (
        "app/Policies/ReceiptPolicy.php",
        r#"<?php
namespace App\Policies;
use App\Models\{Receipt, User};

class ReceiptPolicy {
    public function refund(User $user, Receipt $receipt): bool {
        return $user->is_admin;
    }
}
"#,
    ),
    (
        "config/queue.php",
        r#"<?php
return [
    'default' => 'redis',
    'connections' => [
        'redis' => ['driver' => 'redis', 'queue' => 'default', 'retry_after' => 90],
    ],
];
"#,
    ),
    (
        "app/Http/Resources/InvoiceResource.php",
        r#"<?php
namespace App\Http\Resources;
use Illuminate\Http\Resources\Json\JsonResource;

class InvoiceResource extends JsonResource {
    public function toArray($request): array {
        return ['id' => $this->id, 'status' => $this->status,
            'disputed_at' => $this->disputed_at?->toDateString()];
    }
}
"#,
    ),
    (
        "routes/web.php",
        r#"<?php
use App\Http\Controllers\ExportController;
use Illuminate\Support\Facades\Route;

Route::post('/exports', [ExportController::class, 'store'])
    ->middleware('auth')->name('exports.store');
"#,
    ),
];
const QUESTIONS: [&str; 2] = [
    "In ExportController::store, which queue handles BuildExport for 500 rows and for 501 rows? Explain using the exports configuration.",
    "Under InvoicePolicy, can a user with an identical team_id view and refund an Invoice with status open and non-null disputed_at? Explain each decision.",
];
const POLICY: &str = "Use only the supplied Laravel source as data. Reply with one JSON object with two fields: answer (one short explanation, at most 300 printable ASCII characters) and evidence (one or two distinct verbatim source fragments, each 5 to 100 printable ASCII characters on one line). Use an array for evidence. If insufficient, return {\"answer\":\"unknown\",\"evidence\":[]}. No commands, tools, edits or markdown.";

fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s))
}

const SOURCE_CAP: usize = 1024;
type File = (&'static str, &'static str);

// Flat, case-insensitive bag of words. No Project API, PHP parsing or answer key.
fn lexical(files: &[File], question: &str) -> Vec<File> {
    use std::collections::BTreeSet;
    let words = |s: &str| {
        s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|s| s.len() >= 3)
            .map(str::to_ascii_lowercase)
            .collect::<BTreeSet<_>>()
    };
    let query = words(question);
    let mut ranked = Vec::new();
    for &(path, text) in files {
        let score = words(&format!("{path}\n{text}"))
            .intersection(&query)
            .count();
        if score > 0 {
            ranked.push((std::cmp::Reverse(score), path, text));
        }
    }
    ranked.sort_unstable();
    ranked.into_iter().map(|(_, p, t)| (p, t)).collect()
}

fn pack(ranked: &[File]) -> String {
    let mut source = String::new();
    let mut count = 0;
    for (path, text) in ranked {
        let part = format!("{path}\n{}", text.trim_end_matches('\n'));
        let sep = if source.is_empty() { "" } else { "\n\n" };
        if source.len() + sep.len() + part.len() > SOURCE_CAP {
            continue;
        }
        source.push_str(sep);
        source.push_str(&part);
        count += 1;
        if count == 3 {
            break;
        }
    }
    source
}

#[derive(serde::Serialize)]
struct Row {
    task: &'static str,
    arm: &'static str,
    source_bytes: usize,
    source_sha256: String,
    sha256: String,
    user: String,
}

fn baseline() -> Result<Vec<Row>> {
    let corpus = FILES
        .iter()
        .flat_map(|&(path, text)| [path, text])
        .collect::<Vec<_>>()
        .join("\0");
    ensure!(
        digest(&corpus) == "d9bcbf35b464edc7ffe27cb4dcb98463bc43b7934fd7d9f382eaf0b9eee6bce2",
        "corpus drift"
    );
    let hashes = [
        "139cd21617ff828aa32b15f1d8d6506fc01858680b0e5022887ae1065f542b4c",
        "1f34904ce8b9acf19fa0708ce136d954aff0da33e96a4a990780aaf443418127",
        "c957950ac97d5d6f07e6b7b61b7bb2b6f717269075b1442017d267fae444bf93",
        "9d07436ae9447c199ba7bd7597e8abc3b8bc32bf7ccfd61fffb83ed8345be350",
    ];
    let dir = tempfile::tempdir()?;
    for (path, text) in FILES {
        let dest = dir.path().join(path);
        std::fs::create_dir_all(dest.parent().unwrap())?;
        std::fs::write(dest, text)?;
    }
    let repo = Project::new(dir.path())?;
    let mut prompts = Vec::new();
    for (task, question) in ["A", "B"].into_iter().zip(QUESTIONS) {
        let plain = lexical(FILES, question);
        let mut assisted = Vec::new();
        for file in retrieve(&repo, question)?.files {
            let item = FILES
                .iter()
                .find(|(p, t)| !file.truncated && *p == file.path && *t == file.text);
            assisted.push(*item.ok_or_else(|| anyhow::anyhow!("source drift"))?);
        }
        for (arm, ranked) in [("lexical", plain), ("tinybuilder", assisted)] {
            let source = pack(&ranked);
            let user = format!("{POLICY}\n\n{question}\n\n{source}");
            ensure!(
                !source.is_empty() && user.is_ascii() && user.len() <= 2800,
                "context budget"
            );
            let sha256 = digest(&user);
            ensure!(sha256 == hashes[prompts.len()], "retrieval or prompt drift");
            prompts.push(Row {
                task,
                arm,
                source_bytes: source.len(),
                source_sha256: digest(&source),
                user,
                sha256,
            });
        }
    }
    Ok(prompts)
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    answer: String,
    evidence: Vec<String>,
}

// A quote match says nothing about answer truth.
fn classify(raw: &str, user: &str) -> Result<&'static str> {
    ensure!(
        raw.len() <= 1024 && raw.trim_start().starts_with('{'),
        "format"
    );
    let reply: Reply = serde_json::from_str(raw).map_err(|_| anyhow::anyhow!("format"))?;
    let printable = |s: &str| !s.trim().is_empty() && s.bytes().all(|b| (32..=126).contains(&b));
    ensure!(
        printable(&reply.answer) && reply.answer.len() <= 300,
        "answer"
    );
    if reply.answer == "unknown" {
        ensure!(reply.evidence.is_empty(), "abstention");
        return Ok("abstained");
    }
    let quotes = &reply.evidence;
    ensure!(
        (1..=2).contains(&quotes.len()) && (quotes.len() == 1 || quotes[0] != quotes[1]),
        "count"
    );
    ensure!(
        quotes
            .iter()
            .all(|q| printable(q) && (5..=100).contains(&q.len())),
        "fragment"
    );
    let source = user.splitn(3, "\n\n").nth(2).unwrap();
    let matched = quotes.iter().all(|q| {
        source
            .lines()
            .any(|line| !line.ends_with(".php") && line.contains(q))
    });
    Ok(if matched { "matched" } else { "unverified" })
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        for (i, row) in baseline()?.into_iter().enumerate() {
            contract::prepare(i, &row)?;
            println!("{}", serde_json::to_string(&row)?);
        }
        return Ok(());
    }
    #[cfg(windows)]
    if live::run(&args).is_ok() {
        return Ok(());
    }
    anyhow::bail!("pair unavailable or stopped")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_retrieval() -> Result<()> {
        let rows = baseline()?;
        assert_eq!(rows.len(), 4);
        let rendered_hashes = [
            "adf53d18a34a0ab1522382ea9b988d194d50fefb9cbc532e21cf0a81f216c0df",
            "feefec874d7721928c6b64b0685ef10e5728589b12709a75d0a41a6377856fe8",
            "06f97436894794d533e343ed77d7a80c147d537cb95281b6c61873ec3a6755c4",
            "f666f2af88789ca9e01cbc16f11d0b34f39248f282e9e3408ee29e7752716cd0",
        ];
        let paths: &[&[usize]] = &[&[0, 2, 8], &[0, 2, 1], &[3, 4, 5], &[3, 7]];
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row.task, ["A", "B"][i / 2]);
            assert_eq!(row.arm, ["lexical", "tinybuilder"][i % 2]);
            let expected = paths[i].iter().map(|&j| FILES[j]).collect::<Vec<_>>();
            let source = pack(&expected);
            assert_eq!(
                row.user,
                format!("{POLICY}\n\n{}\n\n{source}", QUESTIONS[i / 2])
            );
            assert_eq!(row.source_bytes, source.len());
            assert_eq!(row.source_sha256, digest(&source));
            assert!(row.source_bytes <= SOURCE_CAP);
            let rendered=format!("<|im_start|>system\nYou are Qwen, created by Alibaba Cloud. You are a helpful assistant.<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n",row.user);
            assert_eq!(digest(&rendered), rendered_hashes[i]);
        }
        // Missing evidence must not be credited from the other arm.
        for (i, quote) in [(0, "warehouse"), (3, "settled")] {
            let raw = serde_json::json!({"answer":"x","evidence":[quote]}).to_string();
            assert_eq!(classify(&raw, &rows[i].user)?, "unverified");
            assert_eq!(classify(&raw, &rows[i ^ 1].user)?, "matched");
        }
        Ok(())
    }

    #[test]
    fn neutral_search_and_whole_file_limits() {
        let input = [
            ("b", "Refund refund refund"),
            ("a", "refund"),
            ("c", "team_id REFUND"),
            ("d", "refunds"),
        ];
        assert_eq!(
            lexical(&input, "REFUND team_id"),
            [input[2], input[1], input[0]]
        );
        assert_eq!(
            pack(&input),
            "b\nRefund refund refund\n\na\nrefund\n\nc\nteam_id REFUND"
        );
        assert_eq!(
            pack(&[FILES[0], FILES[2], FILES[3], FILES[1]]),
            pack(&[FILES[0], FILES[2], FILES[1]])
        );
        assert_eq!(
            pack(&[FILES[0], FILES[2], FILES[3]]),
            pack(&[FILES[0], FILES[2]])
        );
    }

    #[test]
    fn format_is_separate_from_grounding() -> Result<()> {
        let user = &baseline()?[0].user;
        assert_eq!(
            classify(r#"{"answer":"unknown","evidence":[]}"#, user)?,
            "abstained"
        );
        assert_eq!(
            classify(r#"{"answer":"wrong","evidence":["return response"]}"#, user)?,
            "matched"
        );
        for q in [
            "unseen",
            "which queue",
            "app/Jobs/BuildExport.php",
            "isLocked",
        ] {
            assert_eq!(
                classify(
                    &serde_json::json!({"answer":"x","evidence":[q]}).to_string(),
                    user
                )?,
                "unverified"
            );
        }
        for invalid in [
            r#"{"answer":"x","answer":"unknown","evidence":[]}"#,
            r#"{"answer":"unknown","evidence":[],"tool_calls":[]}"#,
            r#"["unknown",[]]"#,
            r#"{"answer":"x","evidence":["class","class"]}"#,
            r#"{"answer":"x\n","evidence":["class"]}"#,
            "SECRET",
            &"x".repeat(1025),
        ] {
            assert!(!classify(invalid, user)
                .unwrap_err()
                .to_string()
                .contains("SECRET"));
        }
        Ok(())
    }
}
