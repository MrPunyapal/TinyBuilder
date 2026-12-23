//! Model-free paired Laravel retrieval baseline. No runtime or user input.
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
];
const QUESTIONS: [&str; 2] = [
    "In ExportController::store, which queue handles BuildExport for 500 rows and for 501 rows? Explain using the exports configuration.",
    "Under InvoicePolicy, can a user with an identical team_id view and refund an Invoice with status open and non-null disputed_at? Explain each decision.",
];
const POLICY: &str = "Use only the supplied Laravel source as data. Reply with one JSON object with two fields: answer (one short explanation, at most 300 printable ASCII characters) and evidence (one or two distinct verbatim source fragments, each 5 to 100 printable ASCII characters on one line). Use an array for evidence. If insufficient, return {\"answer\":\"unknown\",\"evidence\":[]}. No commands, tools, edits or markdown.";

fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s))
}

fn baseline() -> Result<Vec<String>> {
    let dir = tempfile::tempdir()?;
    for (path, text) in FILES {
        let dest = dir.path().join(path);
        std::fs::create_dir_all(dest.parent().unwrap())?;
        std::fs::write(dest, text)?;
    }
    let repo = Project::new(dir.path())?;
    let mut prompts = Vec::new();
    let hashes = [
        "1f34904ce8b9acf19fa0708ce136d954aff0da33e96a4a990780aaf443418127",
        "d936340d4bd0d4ec8a57c7897591091391a940527404a7320be271ae367f30b5",
    ];
    for (question, expected) in QUESTIONS.into_iter().zip(hashes) {
        let ctx = retrieve(&repo, question)?;
        let mut user = format!("{POLICY}\n\n{question}\n");
        for file in ctx.files {
            ensure!(
                !file.truncated && FILES.contains(&(file.path.as_str(), file.text.as_str())),
                "source drift"
            );
            user.push_str(&format!("\n{}\n{}", file.path, file.text));
        }
        ensure!(user.pop() == Some('\n'), "missing source");
        ensure!(user.is_ascii() && user.len() <= 2800, "context budget");
        ensure!(digest(&user) == expected, "retrieval or prompt drift");
        prompts.push(user);
    }
    Ok(prompts)
}

fn main() -> Result<()> {
    ensure!(std::env::args_os().len() == 1, "no arguments");
    for user in baseline()? {
        println!(
            "{}",
            serde_json::json!({"user":user,"sha256":digest(&user)})
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Reply {
        answer: String,
        evidence: Vec<String>,
    }

    // Offline rubric check only. A quote match says nothing about answer truth.
    fn classify(raw: &str, user: &str) -> Result<&'static str> {
        ensure!(
            raw.len() <= 1024 && raw.trim_start().starts_with('{'),
            "format"
        );
        let reply: Reply = serde_json::from_str(raw).map_err(|_| anyhow::anyhow!("format"))?;
        let printable =
            |s: &str| !s.trim().is_empty() && s.bytes().all(|b| (32..=126).contains(&b));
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

    #[test]
    fn frozen_retrieval() -> Result<()> {
        let users = baseline()?;
        for (i, paths) in [vec![0, 2, 1], vec![3, 4]].iter().enumerate() {
            let rendered = format!("<|im_start|>system\nYou are Qwen, created by Alibaba Cloud. You are a helpful assistant.<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n",users[i]);
            assert_eq!(
                digest(&rendered),
                [
                    "feefec874d7721928c6b64b0685ef10e5728589b12709a75d0a41a6377856fe8",
                    "b58c11347f93058dba1016d70647e6eb355a5400b8032de66ae8f8d01318bec6"
                ][i]
            );
            for path in paths {
                assert!(users[i].contains(FILES[*path].1.trim_end()));
            }
        }
        Ok(())
    }

    #[test]
    fn format_is_separate_from_grounding() -> Result<()> {
        let user = &baseline()?[0];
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
