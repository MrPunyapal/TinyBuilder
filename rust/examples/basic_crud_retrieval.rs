//! Read-only model-free retrieval diagnostic on a separately verified public source snapshot.
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path, time::Instant};
use tinybuilder::{
    context::{retrieve, retrieve_lab, LabRetrieval},
    project::{Project, ReadResult},
};
const QUESTIONS: &str = include_str!("real_crud/questions.json");
const CAP: usize = 8192;
const FILES: usize = 4;
const ARMS: [&str; 3] = ["flat-lexical", "production", "normalized-lab"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Budget {
    max_files: usize,
    max_source_bytes: usize,
    whole_files_only: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Task {
    id: String,
    question: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Experiment {
    schema: u8,
    repository: String,
    commit: String,
    tree: String,
    source_archive_sha256: String,
    budget: Budget,
    arms: Vec<String>,
    tasks: Vec<Task>,
}

fn experiment() -> Result<Experiment> {
    let e: Experiment = serde_json::from_str(QUESTIONS)?;
    ensure!(
        e.schema == 1
            && e.repository == "MrPunyapal/basic-crud"
            && e.commit == "a1ee55cfbcad94c2ac83071fdd5b9649e36aad4b"
            && e.tree == "aeba1fe01610e7ea158e9a6edd9b39342ed4a5dd"
            && e.source_archive_sha256
                == "49f90d9707dbdc7cad4bde1257be285a61707a108d6748de2a88d9cf3d3a7720"
    );
    ensure!(
        e.budget.max_files == FILES
            && e.budget.max_source_bytes == CAP
            && e.budget.whole_files_only
            && e.tasks.len() == 12
            && e.arms == ARMS.map(str::to_owned)
    );
    let mut seen = BTreeSet::new();
    ensure!(e
        .tasks
        .iter()
        .all(|t| seen.insert(&t.id) && !t.question.trim().is_empty()));
    Ok(e)
}

fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn words(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|s| s.len() >= 3)
        .map(str::to_ascii_lowercase)
        .collect()
}

// Use the same ignore configuration and denied names as the repository's checked
// walker; all file content still goes through Project::read. No symlink traversal.
pub(crate) fn neutral_inventory(project: &Project) -> Result<Vec<String>> {
    let root = project.root();
    let filter_root = root.to_owned();
    let mut walk = ignore::WalkBuilder::new(root);
    walk.hidden(true)
        .follow_links(false)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(true)
        .require_git(false)
        .parents(false)
        .sort_by_file_path(|a, b| a.cmp(b))
        .filter_entry(move |entry| {
            if entry.path() == filter_root {
                return true;
            }
            let name = entry.file_name().to_str().unwrap_or("");
            let lower = name.to_ascii_lowercase();
            let stem = lower.split('.').next().unwrap_or("");
            let forbidden = lower == ".git"
                || lower == ".env"
                || lower.starts_with(".env.")
                || [".gguf", ".safetensors", ".pem", ".key", ".pfx", ".p12"]
                    .iter()
                    .any(|x| lower.ends_with(x))
                || name.contains(':')
                || name.contains('\\')
                || name.ends_with('.')
                || name.ends_with(' ')
                || name.chars().any(char::is_control)
                || matches!(stem, "con" | "prn" | "aux" | "nul")
                || (stem.len() == 4
                    && (stem.starts_with("com") || stem.starts_with("lpt"))
                    && matches!(stem.as_bytes()[3], b'1'..=b'9'));
            let safe = entry
                .path()
                .symlink_metadata()
                .map(|m| {
                    #[cfg(windows)]
                    {
                        use std::os::windows::fs::MetadataExt;
                        !m.file_type().is_symlink() && m.file_attributes() & 0x400 == 0
                    }
                    #[cfg(not(windows))]
                    {
                        !m.file_type().is_symlink()
                    }
                })
                .unwrap_or(false);
            !name.is_empty()
                && !forbidden
                && safe
                && !matches!(
                    name,
                    "node_modules" | "vendor" | "target" | "__pycache__" | "dist" | "build"
                )
        });
    let mut paths = Vec::new();
    for (i, entry) in walk.build().enumerate() {
        ensure!(i < 4096, "inventory limit");
        let entry = entry?;
        if entry.file_type().is_some_and(|t| t.is_file()) {
            paths.push(
                entry
                    .path()
                    .strip_prefix(root)?
                    .to_str()
                    .ok_or_else(|| anyhow::anyhow!("path"))?
                    .replace('\\', "/"),
            );
        }
    }
    Ok(paths)
}

fn lexical(project: &Project, inventory: &[String], q: &str) -> (Vec<ReadResult>, bool) {
    let query = words(q);
    let mut candidates = Vec::new();
    let mut incomplete = false;
    for p in inventory {
        match project.read(p) {
            Ok(r) if !r.truncated => {
                let score = words(&format!("{}\n{}", r.path, r.text))
                    .intersection(&query)
                    .count();
                if score > 0 {
                    candidates.push((std::cmp::Reverse(score), r));
                }
            }
            _ => incomplete = true,
        }
    }
    // Flat lexical control ranks whole readable text (read bound 32 KiB).
    // Production lab ranking can scan bounded prefixes of larger files;
    // all three arms still pack only complete files.
    candidates.sort_unstable_by(|a, b| (&a.0, &a.1.path).cmp(&(&b.0, &b.1.path)));
    incomplete |= candidates.len() > FILES;
    (
        candidates.into_iter().take(FILES).map(|(_, r)| r).collect(),
        incomplete,
    )
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct PackedFile {
    path: String,
    bytes: usize,
    sha256: String,
}
#[derive(Debug, Serialize, PartialEq, Eq)]
pub(crate) struct Packed {
    ranked: Vec<String>,
    files: Vec<PackedFile>,
    pub(crate) source_bytes: usize,
    source_sha256: String,
    incomplete: bool,
    error: bool,
}
pub(crate) fn pack(project: &Project, ranked: Vec<ReadResult>, incomplete: bool) -> Result<Packed> {
    let rank_paths = ranked.iter().map(|f| f.path.clone()).collect();
    let mut source = String::new();
    let mut files = Vec::new();
    for f in ranked.into_iter().take(FILES) {
        if f.truncated {
            continue;
        }
        let exact = project.read(&f.path)?;
        ensure!(!exact.truncated && exact.text == f.text, "snapshot drift");
        let part = format!("{}\n{}", f.path, f.text.trim_end_matches('\n'));
        let sep = if source.is_empty() { "" } else { "\n\n" };
        if source.len() + sep.len() + part.len() > CAP {
            continue;
        }
        source.push_str(sep);
        source.push_str(&part);
        files.push(PackedFile {
            path: f.path,
            bytes: f.text.len(),
            sha256: digest(&f.text),
        });
    }
    Ok(Packed {
        ranked: rank_paths,
        files,
        source_bytes: source.len(),
        source_sha256: digest(&source),
        incomplete,
        error: false,
    })
}
pub(crate) fn measure(
    project: &Project,
    inventory: &[String],
    q: &str,
    arm: &str,
) -> Result<Packed> {
    let (ranked, incomplete) = match arm {
        "flat-lexical" => lexical(project, inventory, q),
        "production" | "normalized-lab" => {
            let r = if arm == "production" {
                retrieve(project, q)
            } else {
                retrieve_lab(project, q, LabRetrieval::Normalized)
            };
            match r {
                Ok(c) => (c.files, c.incomplete),
                Err(_) => {
                    return Ok(Packed {
                        ranked: vec![],
                        files: vec![],
                        source_bytes: 0,
                        source_sha256: digest(""),
                        incomplete: true,
                        error: true,
                    })
                }
            }
        }
        _ => anyhow::bail!("arm"),
    };
    pack(project, ranked, incomplete)
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    ensure!(args.len() == 1, "public verified snapshot path required");
    let p = Project::new(Path::new(&args[0]))?;
    let e = experiment()?;
    let inventory = neutral_inventory(&p)?;
    let mut rows = Vec::new();
    for (index, task) in e.tasks.iter().enumerate() {
        let mut results = Vec::new();
        // Rotate order without depending on observed output; report all arms.
        for round in 0..3 {
            for offset in 0..3 {
                let arm = ARMS[(index + round + offset) % 3];
                let start = Instant::now();
                let packed = measure(&p, &inventory, &task.question, arm)?;
                let us = start.elapsed().as_micros();
                results.push((arm, round, packed, us));
            }
        }
        for arm in ARMS {
            let matches = results.iter().filter(|r| r.0 == arm).collect::<Vec<_>>();
            ensure!(
                matches.len() == 3 && matches.iter().all(|r| r.2 == matches[0].2),
                "unstable retrieval"
            );
            rows.push(
                serde_json::json!({"task":task.id,"arm":arm,"packed":matches[0].2,
                "elapsed_us":matches.iter().map(|r|r.3).collect::<Vec<_>>() }),
            );
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &serde_json::json!({"schema":1,"repo_commit":e.commit,"inventory_count":inventory.len(),"rows":rows})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_questions_are_frozen_and_do_not_include_oracle() -> Result<()> {
        let e = experiment()?;
        let v: serde_json::Value = serde_json::from_str(QUESTIONS)?;
        assert!(v["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t.as_object().unwrap().len() == 2 && t.get("required").is_none()));
        assert_eq!(e.tasks.len(), 12);
        assert_eq!(
            words("alpha Alpha beta! x"),
            BTreeSet::from(["alpha".to_owned(), "beta".to_owned()])
        );
        Ok(())
    }
    #[test]
    fn whole_file_budget_and_exact_snapshot() -> Result<()> {
        let temp = tempfile::tempdir()?;
        std::fs::write(temp.path().join("a.php"), "a".repeat(6000))?;
        std::fs::write(temp.path().join("b.php"), "b".repeat(3000))?;
        std::fs::write(temp.path().join("c.php"), "c".repeat(1000))?;
        let p = Project::new(temp.path())?;
        let r = pack(
            &p,
            ["a.php", "b.php", "c.php"]
                .iter()
                .map(|x| p.read(x))
                .collect::<Result<Vec<_>>>()?,
            false,
        )?;
        assert_eq!(
            r.files.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(),
            ["a.php", "c.php"]
        );
        assert!(r.source_bytes <= CAP);
        Ok(())
    }
}
