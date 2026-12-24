//! Lab-only normalized ranking with explicit whole-source budget admission.
use super::{hits, identifier_terms, normalized_words, ranked_paths, Context, FILE_LIMIT};
use crate::project::Project;
use anyhow::{ensure, Result};

const CANDIDATE_CAP: usize = 32;
const MAX_SOURCE_BYTES: usize = 12 * 1024;

/// Source-pack bytes are charged for paths, separators, and the complete
/// untruncated file bodies (with trailing LF trimmed). This is not a token cap.
pub struct BudgetedNormalized {
    pub context: Context,
    pub charged_source_bytes: usize,
    pub considered: usize,
    pub skipped: usize,
}

/// Deliberately separate from production retrieval and the frozen lab arms.
pub fn retrieve_lab_budgeted_normalized(
    project: &Project,
    task: &str,
    max_files: usize,
    source_budget: usize,
) -> Result<BudgetedNormalized> {
    ensure!(
        !task.trim().is_empty() && task.len() <= 8192,
        "Invalid task"
    );
    ensure!((1..=FILE_LIMIT).contains(&max_files), "Invalid file budget");
    ensure!(
        (1..=MAX_SOURCE_BYTES).contains(&source_budget),
        "Invalid source budget"
    );

    let words = normalized_words(task);
    let (ranked, incomplete) = project.rank_with(
        &words,
        task,
        32,
        |path, words| {
            hits(
                &identifier_terms(path.rsplit('/').next().unwrap_or(path)),
                words,
            )
        },
        |text, words| hits(&identifier_terms(text), words),
        None,
    )?;
    let ranked = ranked_paths(project, task, ranked, 5);
    admit(project, ranked, incomplete, max_files, source_budget)
}

pub(super) fn admit(
    project: &Project,
    ranked: Vec<String>,
    mut incomplete: bool,
    max_files: usize,
    source_budget: usize,
) -> Result<BudgetedNormalized> {
    let mut files = Vec::new();
    let mut ranges = Vec::new();
    let mut charged = 0usize;
    let mut considered = 0usize;
    let mut skipped = 0usize;
    let candidates = ranked.len();
    for path in ranked.into_iter().take(CANDIDATE_CAP) {
        if files.len() == max_files {
            break;
        }
        considered += 1;
        let read = match project.read(&path) {
            Ok(read) if !read.truncated && !read.text.is_empty() => read,
            _ => {
                skipped += 1;
                incomplete = true;
                continue;
            }
        };
        // Never drop or truncate a complete body to manufacture a fit.
        let separator = if files.is_empty() { 0 } else { 2 };
        let charge = separator + read.path.len() + 1 + read.text.trim_end_matches('\n').len();
        if charge > source_budget.saturating_sub(charged) {
            skipped += 1;
            incomplete = true;
            continue;
        }
        charged += charge;
        ranges.push((1, read.text.lines().count().max(1)));
        files.push(read);
    }
    incomplete |= considered < candidates;
    ensure!(
        !files.is_empty(),
        "No complete checked source fits the lab budget"
    );
    Ok(BudgetedNormalized {
        context: Context {
            files,
            incomplete,
            ranges,
        },
        charged_source_bytes: charged,
        considered,
        skipped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{retrieve_lab, LabRetrieval};
    use std::fs;

    #[test]
    fn ranked_oversized_anchor_does_not_block_smaller_sources() -> Result<()> {
        let dir = tempfile::tempdir()?;
        fs::write(
            dir.path().join("HugeInvoice.php"),
            format!("<?php\n// invoice {}\n", "x".repeat(14000)),
        )?;
        for file in [
            "InvoiceAction.php",
            "InvoiceModel.php",
            "InvoicePolicy.php",
            "InvoiceService.php",
        ] {
            fs::write(dir.path().join(file), "<?php\n// invoice\n")?;
        }
        let project = Project::new(dir.path())?;
        let q = "Find invoice HugeInvoice.php";
        let original = retrieve_lab(&project, q, LabRetrieval::Normalized)?;
        assert_eq!(original.files[0].path, "HugeInvoice.php");
        let out = retrieve_lab_budgeted_normalized(&project, q, 4, 1024)?;
        assert_eq!(out.context.files.len(), 4);
        assert!(!out
            .context
            .files
            .iter()
            .any(|x| x.path == "HugeInvoice.php"));
        assert!(out.skipped >= 1 && out.considered <= 32 && out.context.incomplete);
        assert!(out.charged_source_bytes <= 1024);
        Ok(())
    }

    #[test]
    fn charges_utf8_and_exact_separators_and_retains_order() -> Result<()> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("a.php"), "é\n")?;
        fs::write(dir.path().join("b.php"), "abc\n\n")?;
        let p = Project::new(dir.path())?;
        let paths = vec!["a.php".into(), "b.php".into()];
        let cap = "a.php\né\n\nb.php\nabc".len();
        let first = admit(&p, paths.clone(), false, 4, cap)?;
        let again = admit(&p, paths.clone(), false, 4, cap)?;
        assert_eq!(first.charged_source_bytes, cap);
        assert_eq!(again.charged_source_bytes, cap);
        assert_eq!(
            first
                .context
                .files
                .iter()
                .map(|f| f.path.as_str())
                .collect::<Vec<_>>(),
            ["a.php", "b.php"]
        );
        assert!(!first.context.incomplete);
        let smaller = admit(&p, paths, false, 4, cap - 1)?;
        assert_eq!(smaller.context.files.len(), 1);
        assert!(smaller.context.incomplete);
        Ok(())
    }

    #[test]
    fn all_fitting_candidates_retain_normalized_order() -> Result<()> {
        let dir = tempfile::tempdir()?;
        for f in ["OrderAction.php", "OrderModel.php", "OrderPolicy.php"] {
            fs::write(dir.path().join(f), "<?php\n// order\n")?;
        }
        let project = Project::new(dir.path())?;
        let original = retrieve_lab(&project, "Find order", LabRetrieval::Normalized)?;
        let out = retrieve_lab_budgeted_normalized(&project, "Find order", 4, 1024)?;
        assert_eq!(
            original.files.iter().map(|f| &f.path).collect::<Vec<_>>(),
            out.context
                .files
                .iter()
                .map(|f| &f.path)
                .collect::<Vec<_>>()
        );
        assert_eq!(out.skipped, 0);
        Ok(())
    }

    #[test]
    fn all_oversized_and_invalid_limits_fail_closed() -> Result<()> {
        let dir = tempfile::tempdir()?;
        fs::write(dir.path().join("HugeInvoice.php"), "invoice ".repeat(2048))?;
        let p = Project::new(dir.path())?;
        assert!(retrieve_lab_budgeted_normalized(&p, "HugeInvoice.php", 4, 1024).is_err());
        for (files, bytes) in [(0, 1024), (5, 1024), (4, 0), (4, 12289)] {
            assert!(retrieve_lab_budgeted_normalized(&p, "invoice", files, bytes).is_err());
        }
        Ok(())
    }

    #[test]
    fn restricted_and_linked_paths_do_not_enter_evidence() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("source");
        fs::create_dir(&root)?;
        fs::write(root.join(".env"), "magic")?;
        fs::write(dir.path().join("outside.php"), "magic")?;
        fs::hard_link(dir.path().join("outside.php"), root.join("linked.php"))?;
        let p = Project::new(&root)?;
        assert!(retrieve_lab_budgeted_normalized(
            &p,
            "Find magic linked.php .env ../outside.php",
            4,
            1024
        )
        .is_err());
        Ok(())
    }

    #[test]
    fn candidate_scan_cap_and_file_cap_are_enforced() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut paths = Vec::new();
        for n in 0..33 {
            let name = format!("item{n}.php");
            fs::write(
                dir.path().join(&name),
                if n == 32 {
                    "fit".to_owned()
                } else {
                    "x".repeat(200)
                },
            )?;
            paths.push(name);
        }
        let p = Project::new(dir.path())?;
        assert!(admit(&p, paths.clone(), false, 4, 100).is_err());
        let out = admit(&p, paths, false, 1, 1024)?;
        assert_eq!(out.considered, 1);
        assert!(out.context.incomplete);
        assert_eq!(out.context.files.len(), 1);
        Ok(())
    }
}
