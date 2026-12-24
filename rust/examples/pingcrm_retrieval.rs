//! Third, external public Laravel app: frozen five-arm source-only diagnostic.
#[allow(dead_code)]
#[path = "livewire_retrieval.rs"]
mod prior;
use anyhow::{ensure, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path, time::Instant};
use tinybuilder::{context::retrieve_lab_laravel_references, project::Project};
const QUESTIONS: &str = include_str!("pingcrm/questions.json");
const ARMS: [&str; 5] = [
    "flat-lexical",
    "production",
    "normalized-lab",
    "budgeted-normalized",
    "laravel-references",
];
const CAP: usize = 8192;
const MAX_FILES: usize = 4;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Task {
    id: String,
    question: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Budget {
    max_files: usize,
    max_source_bytes: usize,
    whole_files_only: bool,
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
            && e.repository == "inertiajs/pingcrm"
            && e.commit == "59c77d038f47758417119c28d840025caa9aac6d"
            && e.tree == "e74ac14ba457660c8bba82a6fe441fc1e8a0624f"
            && e.source_archive_sha256
                == "ea5467b998b65e6f1212afc5544bb305b7b2ecd09b7b47088708430d08a45b74"
    );
    ensure!(
        e.budget.max_files == MAX_FILES
            && e.budget.max_source_bytes == CAP
            && e.budget.whole_files_only
            && e.arms == ARMS.map(str::to_owned)
            && e.tasks.len() == 14
    );
    let mut seen = BTreeSet::new();
    ensure!(e
        .tasks
        .iter()
        .all(|t| seen.insert(&t.id) && !t.question.trim().is_empty()));
    Ok(e)
}
fn measure(p: &Project, inventory: &[String], q: &str, arm: &str) -> Result<Value> {
    if arm != "laravel-references" {
        let mut v = prior::measure(p, inventory, q, arm)?;
        v["proposed_edges"] = json!([]);
        return Ok(v);
    }
    match retrieve_lab_laravel_references(p, q, MAX_FILES, CAP) {
        Ok(out) => {
            let packed =
                prior::base::pack(p, out.budget.context.files, out.budget.context.incomplete)?;
            ensure!(
                packed.source_bytes == out.budget.charged_source_bytes,
                "source accounting"
            );
            Ok(
                json!({"packed":packed,"considered":out.budget.considered,"skipped":out.budget.skipped,
                "proposed_edges":out.proposed_edges}),
            )
        }
        Err(_) => {
            let mut packed = serde_json::to_value(prior::base::pack(p, vec![], true)?)?;
            packed["error"] = json!(true);
            Ok(json!({"packed":packed,"considered":null,"skipped":null,"proposed_edges":[]}))
        }
    }
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    ensure!(args.len() == 1, "public verified snapshot path required");
    let e = experiment()?;
    let p = Project::new(Path::new(&args[0]))?;
    let inventory = prior::base::neutral_inventory(&p)?;
    let mut rows = Vec::new();
    for (index, task) in e.tasks.iter().enumerate() {
        let mut results = Vec::new();
        for round in 0..5 {
            for offset in 0..5 {
                let arm = ARMS[(index + round + offset) % 5];
                let start = Instant::now();
                let value = measure(&p, &inventory, &task.question, arm)?;
                results.push((arm, value, start.elapsed().as_micros()));
            }
        }
        for arm in ARMS {
            let matches = results.iter().filter(|r| r.0 == arm).collect::<Vec<_>>();
            ensure!(
                matches.len() == 5 && matches.iter().all(|r| r.1 == matches[0].1),
                "unstable output"
            );
            rows.push(
                json!({"task":task.id,"arm":arm,"packed":matches[0].1["packed"],
                "considered":matches[0].1["considered"],"skipped":matches[0].1["skipped"],
                "proposed_edges":matches[0].1["proposed_edges"],
                "elapsed_us":matches.iter().map(|r|r.2).collect::<Vec<_>>() }),
            );
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"schema":1,"repo_commit":e.commit,"inventory_count":inventory.len(),"rows":rows})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frozen_questions_no_oracle_fields() -> Result<()> {
        let e = experiment()?;
        let v: Value = serde_json::from_str(QUESTIONS)?;
        assert!(v["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t.get("required").is_none() && t.as_object().unwrap().len() == 2));
        assert_eq!(e.tasks.len(), 14);
        Ok(())
    }
    #[test]
    fn reference_candidate_same_packing_contract() -> Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::write(dir.path().join("Order.php"), "<?php\n// order\n")?;
        let p = Project::new(dir.path())?;
        let inventory = prior::base::neutral_inventory(&p)?;
        let r = measure(&p, &inventory, "Find Order.php", "laravel-references")?;
        assert!(r["packed"]["source_bytes"].as_u64().unwrap() > 0);
        assert_eq!(r["considered"], 1);
        Ok(())
    }
}
