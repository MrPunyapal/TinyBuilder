//! Model-free preview of a newly frozen reference-aware factual pilot.
//! This example has no model launch or live reservation path.
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use tinybuilder::{context::retrieve_lab_laravel_references, project::Project};
const CORPUS: &str = include_str!("reference_factual/corpus.json");
const CAP: usize = 1024;
const FILES: usize = 3;
const GRAMMAR:&str="root ::= \"unknown\" | decision \" \" operator \" \" helper\ndecision ::= \"allow\" | \"deny\"\noperator ::= \"both\" | \"either\"\nhelper ::= \"true\" | \"false\"\n";
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Task {
    id: String,
    question: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    path: String,
    text: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Corpus {
    schema: u8,
    policy: String,
    grammar: String,
    tasks: Vec<Task>,
    files: Vec<File>,
}
pub(crate) fn corpus() -> Result<Corpus> {
    let c: Corpus = serde_json::from_str(CORPUS)?;
    ensure!(c.schema == 1 && c.grammar == GRAMMAR && c.tasks.len() == 4 && c.files.len() == 13);
    ensure!(c.tasks.iter().map(|t| t.id.as_str()).collect::<Vec<_>>() == ["E", "F", "G", "H"]);
    let mut seen = BTreeSet::new();
    for f in &c.files {
        ensure!(
            (f.path == "composer.json" || f.path.starts_with("app/") && f.path.ends_with(".php"))
                && f.path.split('/').all(|p| !p.is_empty()
                    && p != "."
                    && p != ".."
                    && p.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.'))
                && seen.insert(&f.path)
                && f.text.is_ascii()
                && f.text.len() <= CAP,
            "fixture"
        );
    }
    Ok(c)
}
fn sha(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn words(s: &str) -> BTreeSet<String> {
    s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|s| s.len() >= 3)
        .map(str::to_ascii_lowercase)
        .collect()
}
fn lexical<'a>(files: &'a [File], q: &str) -> Vec<&'a File> {
    let w = words(q);
    let mut r = files
        .iter()
        .filter_map(|f| {
            let n = words(&format!("{}\n{}", f.path, f.text))
                .intersection(&w)
                .count();
            (n > 0).then_some((std::cmp::Reverse(n), f.path.as_str(), f))
        })
        .collect::<Vec<_>>();
    r.sort_unstable_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    r.into_iter().map(|x| x.2).collect()
}
fn pack(items: &[&File]) -> (String, Vec<String>) {
    let mut s = String::new();
    let mut paths = Vec::new();
    for f in items {
        let part = format!("{}\n{}", f.path, f.text.trim_end_matches('\n'));
        let sep = if s.is_empty() { "" } else { "\n\n" };
        if s.len() + sep.len() + part.len() > CAP {
            continue;
        }
        s.push_str(sep);
        s.push_str(&part);
        paths.push(f.path.clone());
        if paths.len() == FILES {
            break;
        }
    }
    (s, paths)
}
#[derive(Debug, Serialize)]
pub(crate) struct Row {
    pub(crate) task: String,
    pub(crate) arm: &'static str,
    pub(crate) paths: Vec<String>,
    pub(crate) source_bytes: usize,
    pub(crate) source_sha256: String,
    pub(crate) user_sha256: String,
    pub(crate) rendered_sha256: String,
    pub(crate) user: String,
    pub(crate) retrieval_neutral: bool,
}
pub(crate) fn preview(c: &Corpus) -> Result<Vec<Row>> {
    let dir = tempfile::tempdir()?;
    for f in &c.files {
        let p = dir.path().join(&f.path);
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, &f.text)?;
    }
    let repo = Project::new(dir.path())?;
    let mut rows = Vec::new();
    for t in &c.tasks {
        let a = pack(&lexical(&c.files, &t.question));
        let out = retrieve_lab_laravel_references(&repo, &t.question, FILES, CAP)?;
        let selected = out
            .budget
            .context
            .files
            .iter()
            .map(|r| {
                c.files
                    .iter()
                    .find(|f| f.path == r.path && f.text == r.text && !r.truncated)
                    .ok_or_else(|| anyhow::anyhow!("source drift"))
            })
            .collect::<Result<Vec<_>>>()?;
        let b = pack(&selected);
        ensure!(
            b.0.len() == out.budget.charged_source_bytes,
            "source charge"
        );
        let neutral = a.0 == b.0;
        for (arm, (source, paths)) in [("lexical", a), ("laravel-references", b)] {
            ensure!(!source.is_empty() && source.len() <= CAP && paths.len() <= FILES);
            let user = format!("{}\n\n{}\n\n{}", c.policy, t.question, source);
            let rendered=format!("<|im_start|>system\nYou are Qwen, created by Alibaba Cloud. You are a helpful assistant.<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n");
            rows.push(Row {
                task: t.id.clone(),
                arm,
                paths,
                source_bytes: source.len(),
                source_sha256: sha(&source),
                user_sha256: sha(&user),
                rendered_sha256: sha(&rendered),
                user,
                retrieval_neutral: neutral,
            });
        }
    }
    Ok(rows)
}
fn main() -> Result<()> {
    ensure!(std::env::args().len() == 1, "model-free preview only");
    println!("{}", serde_json::to_string_pretty(&preview(&corpus()?)?)?);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_free_preview_deterministic_and_bounded() -> Result<()> {
        let c = corpus()?;
        let rows = preview(&c)?;
        assert_eq!(rows.len(), 8);
        for p in rows.chunks_exact(2) {
            assert_eq!(p[0].task, p[1].task);
            assert_eq!(p[0].retrieval_neutral, p[0].user == p[1].user);
            assert_eq!(p[1].retrieval_neutral, p[0].retrieval_neutral);
            for r in p {
                let selected = r
                    .paths
                    .iter()
                    .map(|p| c.files.iter().find(|f| &f.path == p).unwrap())
                    .collect::<Vec<_>>();
                let (src, paths) = pack(&selected);
                assert_eq!(paths, r.paths);
                assert_eq!(sha(&src), r.source_sha256);
                assert_eq!(src.len(), r.source_bytes);
                assert!(r.user.ends_with(&src));
            }
        }
        assert_eq!(
            serde_json::to_string(&rows)?,
            serde_json::to_string(&preview(&c)?)?
        );
        Ok(())
    }
    #[test]
    fn oracle_is_separate() -> Result<()> {
        let v: serde_json::Value = serde_json::from_str(CORPUS)?;
        let expected: serde_json::Value = serde_json::from_str(include_str!(
            "../../docs/research/2026-12-23-reference-factual-oracle.json"
        ))?;
        assert_eq!(expected["tasks"].as_array().unwrap().len(), 4);
        assert!(v["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t.as_object().unwrap().len() == 2 && t.get("expected").is_none()));
        Ok(())
    }
}
