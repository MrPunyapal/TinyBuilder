//! Fresh second-app retrieval comparison. No oracle, model or application execution.
#[allow(dead_code)]
#[path = "basic_crud_retrieval.rs"]
pub(crate) mod base;
use anyhow::{ensure, Result};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path, time::Instant};
use tinybuilder::{context::retrieve_lab_budgeted_normalized, project::Project};

const QUESTIONS: &str = include_str!("real_chat/questions.json");
const ARMS: [&str; 4] = [
    "flat-lexical",
    "production",
    "normalized-lab",
    "budgeted-normalized",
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
            && e.repository == "MrPunyapal/livewire-chat-app"
            && e.commit == "92572230f7d5ea3a2ff8d9f9e4fa3ba45bacf352"
            && e.tree == "8874e9a92a3968aeb4404eb94da99fd31f65704b"
            && e.source_archive_sha256
                == "58317017e76563fc7f2acbcfa8bf729028f264aeccc9540f22196a300b0ce45b"
    );
    ensure!(
        e.budget.max_files == MAX_FILES
            && e.budget.max_source_bytes == CAP
            && e.budget.whole_files_only
            && e.arms == ARMS.map(str::to_owned)
            && e.tasks.len() == 12
    );
    let mut seen = BTreeSet::new();
    ensure!(e
        .tasks
        .iter()
        .all(|t| seen.insert(&t.id) && !t.question.trim().is_empty()));
    Ok(e)
}
pub(crate) fn measure(p: &Project, inventory: &[String], q: &str, arm: &str) -> Result<Value> {
    if arm != "budgeted-normalized" {
        return Ok(
            json!({"packed":base::measure(p,inventory,q,arm)?,"considered":null,"skipped":null}),
        );
    }
    match retrieve_lab_budgeted_normalized(p, q, MAX_FILES, CAP) {
        Ok(out) => {
            let packed = base::pack(p, out.context.files, out.context.incomplete)?;
            ensure!(
                packed.source_bytes == out.charged_source_bytes,
                "source accounting"
            );
            Ok(json!({"packed":packed,"considered":out.considered,"skipped":out.skipped}))
        }
        Err(_) => {
            let mut packed = serde_json::to_value(base::pack(p, vec![], true)?)?;
            packed["error"] = json!(true);
            Ok(json!({"packed":packed,"considered":null,"skipped":null}))
        }
    }
}
fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    ensure!(args.len() == 1, "public verified snapshot path required");
    let e = experiment()?;
    let p = Project::new(Path::new(&args[0]))?;
    let inventory = base::neutral_inventory(&p)?;
    let mut rows = Vec::new();
    for (index, task) in e.tasks.iter().enumerate() {
        let mut results = Vec::new();
        // Four offset-rotated sweeps, identical contexts required for each arm.
        for round in 0..4 {
            for offset in 0..4 {
                let arm = ARMS[(index + round + offset) % 4];
                let start = Instant::now();
                let value = measure(&p, &inventory, &task.question, arm)?;
                results.push((arm, value, start.elapsed().as_micros()));
            }
        }
        for arm in ARMS {
            let matches = results.iter().filter(|r| r.0 == arm).collect::<Vec<_>>();
            ensure!(
                matches.len() == 4 && matches.iter().all(|r| r.1 == matches[0].1),
                "unstable output"
            );
            rows.push(
                json!({"task":task.id,"arm":arm,"packed":matches[0].1["packed"],
                "considered":matches[0].1["considered"],"skipped":matches[0].1["skipped"],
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
    fn frozen_questions_and_oracle_separation() -> Result<()> {
        let e = experiment()?;
        let v: Value = serde_json::from_str(QUESTIONS)?;
        assert!(v["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t.get("required").is_none() && t.as_object().unwrap().len() == 2));
        assert_eq!(e.tasks.len(), 12);
        Ok(())
    }
    #[test]
    fn candidate_and_shared_packer_charge_same_source_bytes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        std::fs::write(dir.path().join("Order.php"), "<?php\n// order\n")?;
        let p = Project::new(dir.path())?;
        let inventory = base::neutral_inventory(&p)?;
        let r = measure(&p, &inventory, "Find Order.php", "budgeted-normalized")?;
        assert!(r["packed"]["source_bytes"].as_u64().unwrap() > 0);
        assert_eq!(r["considered"], 1);
        Ok(())
    }
}
