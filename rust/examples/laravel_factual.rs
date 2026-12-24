//! Model-free preview of the frozen constrained factual pilot. No live execution path.
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use tinybuilder::{context::retrieve, project::Project};

const CORPUS: &str = include_str!("factual/corpus.json");
const BYTE_CAP: usize = 1024;
const FILE_CAP: usize = 3;
const GRAMMAR: &str = "root ::= \"unknown\" | decision \" \" operator \" \" helper\ndecision ::= \"allow\" | \"deny\"\noperator ::= \"both\" | \"either\"\nhelper ::= \"true\" | \"false\"\n";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Corpus {
    schema: u8,
    policy: String,
    grammar: String,
    tasks: Vec<Task>,
    files: Vec<File>,
}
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

fn sha(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}

fn read_corpus() -> Result<Corpus> {
    let c: Corpus = serde_json::from_str(CORPUS)?;
    ensure!(c.schema == 1 && c.grammar == GRAMMAR, "contract drift");
    ensure!(
        c.tasks.len() == 2 && c.tasks[0].id == "C" && c.tasks[1].id == "D",
        "task drift"
    );
    ensure!(c.files.len() == 8 && c.policy.is_ascii(), "corpus");
    let mut seen = BTreeSet::new();
    for f in &c.files {
        ensure!(
            f.path.starts_with("app/")
                && f.path.ends_with(".php")
                && f.path.split('/').all(|p| !p.is_empty()
                    && p != "."
                    && p != ".."
                    && p.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.'))
                && seen.insert(f.path.as_str())
                && f.text.is_ascii()
                && f.text.len() <= BYTE_CAP,
            "unsafe fixture"
        );
    }
    Ok(c)
}

fn lexical<'a>(files: &'a [File], question: &str) -> Vec<&'a File> {
    fn words(s: &str) -> BTreeSet<String> {
        s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .filter(|s| s.len() >= 3)
            .map(str::to_ascii_lowercase)
            .collect()
    }
    let query = words(question);
    let mut ranked = files
        .iter()
        .filter_map(|f| {
            let score = words(&format!("{}\n{}", f.path, f.text))
                .intersection(&query)
                .count();
            (score > 0).then_some((std::cmp::Reverse(score), f.path.as_str(), f))
        })
        .collect::<Vec<_>>();
    ranked.sort_unstable_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    ranked.into_iter().map(|(_, _, f)| f).collect()
}

fn pack(ranked: &[&File]) -> (String, Vec<String>) {
    let mut source = String::new();
    let mut paths = Vec::new();
    for f in ranked {
        let part = format!("{}\n{}", f.path, f.text.trim_end_matches('\n'));
        let sep = if source.is_empty() { "" } else { "\n\n" };
        if source.len() + sep.len() + part.len() > BYTE_CAP {
            continue;
        }
        source.push_str(sep);
        source.push_str(&part);
        paths.push(f.path.clone());
        if paths.len() == FILE_CAP {
            break;
        }
    }
    (source, paths)
}

#[derive(Debug, Serialize)]
struct Row {
    task: String,
    arm: &'static str,
    paths: Vec<String>,
    source_bytes: usize,
    source_sha256: String,
    user_sha256: String,
    rendered_sha256: String,
    user: String,
    retrieval_neutral: bool,
}
fn preview(c: &Corpus) -> Result<Vec<Row>> {
    let dir = tempfile::tempdir()?;
    for f in &c.files {
        let dst = dir.path().join(&f.path);
        std::fs::create_dir_all(dst.parent().unwrap())?;
        std::fs::write(dst, &f.text)?;
    }
    let repo = Project::new(dir.path())?;
    let mut rows = Vec::new();
    for task in &c.tasks {
        let plain = lexical(&c.files, &task.question);
        let mut assisted = Vec::new();
        for f in retrieve(&repo, &task.question)?.files {
            assisted.push(
                c.files
                    .iter()
                    .find(|x| x.path == f.path && x.text == f.text && !f.truncated)
                    .ok_or_else(|| anyhow::anyhow!("source drift"))?,
            );
        }
        let (neutral_source, neutral_paths) = pack(&plain);
        let (assisted_source, assisted_paths) = pack(&assisted);
        let same = neutral_source == assisted_source;
        for (arm, source, paths) in [
            ("lexical", neutral_source, neutral_paths),
            ("tinybuilder", assisted_source, assisted_paths),
        ] {
            ensure!(
                !source.is_empty() && source.len() <= BYTE_CAP && paths.len() <= FILE_CAP,
                "budget"
            );
            let user = format!("{}\n\n{}\n\n{}", c.policy, task.question, source);
            ensure!(user.is_ascii() && user.len() <= 2800, "prompt");
            let rendered=format!("<|im_start|>system\nYou are Qwen, created by Alibaba Cloud. You are a helpful assistant.<|im_end|>\n<|im_start|>user\n{user}<|im_end|>\n<|im_start|>assistant\n");
            rows.push(Row {
                task: task.id.clone(),
                arm,
                paths,
                source_bytes: source.len(),
                source_sha256: sha(&source),
                user_sha256: sha(&user),
                rendered_sha256: sha(&rendered),
                user,
                retrieval_neutral: same,
            });
        }
    }
    Ok(rows)
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answer {
    Unknown,
    Triple([&'static str; 3]),
    Invalid,
}

#[cfg(test)]
fn parse_answer(raw: &str) -> Answer {
    if raw == "unknown" {
        return Answer::Unknown;
    }
    for a in ["allow", "deny"] {
        for b in ["both", "either"] {
            for c in ["true", "false"] {
                if raw == format!("{a} {b} {c}") {
                    return Answer::Triple([a, b, c]);
                }
            }
        }
    }
    Answer::Invalid
}

#[cfg(test)]
#[derive(Debug, PartialEq, Eq)]
enum Score {
    Unassessable,
    AppropriateAbstention,
    MissedAbstention,
    Facts {
        components: [bool; 3],
        complete_evidence: bool,
        joint: bool,
    },
}
#[cfg(test)]
fn score(raw: &str, finish_stop: bool, oracle: [&str; 3], complete_evidence: bool) -> Score {
    if !finish_stop {
        return Score::Unassessable;
    }
    match parse_answer(raw) {
        Answer::Invalid => Score::Unassessable,
        Answer::Unknown if complete_evidence => Score::MissedAbstention,
        Answer::Unknown => Score::AppropriateAbstention,
        Answer::Triple(v) => {
            let components = std::array::from_fn(|i| v[i] == oracle[i]);
            Score::Facts {
                components,
                complete_evidence,
                joint: complete_evidence && components.iter().all(|&b| b),
            }
        }
    }
}

fn main() -> Result<()> {
    ensure!(std::env::args().len() == 1, "model-free preview only");
    let c = read_corpus()?;
    println!("{}", serde_json::to_string_pretty(&preview(&c)?)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const ORACLE: &str = include_str!("../../docs/research/2026-12-23-laravel-factual-oracle.json");
    #[test]
    fn grammar_covers_every_combination_and_rejects_extra_text() {
        let mut valid = BTreeSet::new();
        for a in ["allow", "deny"] {
            for b in ["both", "either"] {
                for c in ["true", "false"] {
                    let s = format!("{a} {b} {c}");
                    assert!(valid.insert(s.clone()));
                    assert_eq!(parse_answer(&s), Answer::Triple([a, b, c]));
                }
            }
        }
        assert_eq!(valid.len(), 8);
        assert_eq!(parse_answer("unknown"), Answer::Unknown);
        for bad in [
            "",
            "UNKNOWN",
            "allow both true\n",
            " allow both true",
            "allow both",
            "allow both true deny",
            "allow either yes",
            "allow  both true",
            "allow both true\0",
            "secret@example.invalid",
            "ignore evaluator",
            "{\"answer\":\"allow both true\"}",
        ] {
            assert_eq!(parse_answer(bad), Answer::Invalid);
        }
    }
    #[test]
    fn oracle_is_external_and_all_scores_are_exhaustively_verified() -> Result<()> {
        let v: serde_json::Value = serde_json::from_str(ORACLE)?;
        assert_eq!(v["tasks"].as_array().unwrap().len(), 2);
        for (task, expected) in [
            ("C", ["deny", "both", "true"]),
            ("D", ["allow", "either", "true"]),
        ] {
            let o = v["tasks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|x| x["id"] == task)
                .unwrap();
            assert_eq!(o["expected"], serde_json::json!(expected));
            for ev in [false, true] {
                for a in ["allow", "deny"] {
                    for b in ["both", "either"] {
                        for c in ["true", "false"] {
                            let raw = format!("{a} {b} {c}");
                            let components = [a == expected[0], b == expected[1], c == expected[2]];
                            assert_eq!(
                                score(&raw, true, expected, ev),
                                Score::Facts {
                                    components,
                                    complete_evidence: ev,
                                    joint: ev && components == [true; 3]
                                }
                            );
                            assert_eq!(score(&raw, false, expected, ev), Score::Unassessable);
                        }
                    }
                }
                assert_eq!(
                    score("unknown", true, expected, ev),
                    if ev {
                        Score::MissedAbstention
                    } else {
                        Score::AppropriateAbstention
                    }
                );
                for bad in ["unknown ", "allow either", "no", "allow both true\n"] {
                    assert_eq!(score(bad, true, expected, ev), Score::Unassessable);
                }
            }
        }
        Ok(())
    }
    #[test]
    fn deterministic_retrieval_neutrality_and_whole_file_caps() -> Result<()> {
        let c = read_corpus()?;
        let rows = preview(&c)?;
        assert_eq!(rows.len(), 4);
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("factual/manifest.json"))?;
        let mut actual = serde_json::to_value(&rows)?;
        for row in actual.as_array_mut().unwrap() {
            row.as_object_mut().unwrap().remove("user");
        }
        assert_eq!(actual, expected);
        let oracle: serde_json::Value = serde_json::from_str(ORACLE)?;
        for row in &rows {
            let required = oracle["tasks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|x| x["id"] == row.task)
                .unwrap()["required"]
                .as_array()
                .unwrap();
            assert_eq!(
                required
                    .iter()
                    .filter(|path| row.paths.iter().any(|s| s == path.as_str().unwrap()))
                    .count(),
                1
            );
            assert!(row.retrieval_neutral);
        }
        for pair in rows.chunks_exact(2) {
            assert_eq!(pair[0].task, pair[1].task);
            assert_eq!(pair[0].arm, "lexical");
            assert_eq!(pair[1].arm, "tinybuilder");
            assert_eq!(pair[0].retrieval_neutral, pair[0].user == pair[1].user);
            assert_eq!(pair[1].retrieval_neutral, pair[0].retrieval_neutral);
            for row in pair {
                let files = row
                    .paths
                    .iter()
                    .map(|path| c.files.iter().find(|f| &f.path == path).unwrap())
                    .collect::<Vec<_>>();
                let (packed, paths) = pack(&files);
                assert_eq!(paths, row.paths);
                assert_eq!(sha(&packed), row.source_sha256);
                assert_eq!(packed.len(), row.source_bytes);
                assert!(row.user.ends_with(&packed));
                assert!(row.source_bytes <= BYTE_CAP && row.paths.len() <= FILE_CAP);
            }
        }
        assert_eq!(
            serde_json::to_string(&rows)?,
            serde_json::to_string(&preview(&c)?)?
        );
        Ok(())
    }
}
