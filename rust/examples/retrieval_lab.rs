//! Model-free lab retrieval probe. No target paths, fixture answers or runtime.
use anyhow::{ensure, Result};
use clap::Parser;
use serde_json::json;
use std::{path::PathBuf, time::Instant};
use tinybuilder::{context::{region_overhead, retrieve_lab, retrieve_lab_aligned, retrieve_lab_declarations, retrieve_lab_regions, retrieve_lab_regions_reusing_source, retrieve_lab_regions_sharing_masks, retrieve_lab_php_windows, retrieve_lab_php_namespace, retrieve_lab_php_namespace_byte_budgeted, retrieve_lab_php_namespace_candidate, retrieve_lab_php_namespace_extended, retrieve_lab_php_namespace_ranked, LabRetrieval, PhpWindows}, project::Project};

#[derive(Parser)]
struct Args {
    #[arg(long)]
    project: PathBuf,
    #[arg(long, value_enum)]
    strategy: LabRetrieval,
    /// Compare identifier-aligned excerpts with the same normalized ranking.
    #[arg(long)]
    align_excerpts: bool,
    /// Give identifier matches on code lines more weight than line comments.
    #[arg(long, requires = "align_excerpts")]
    prefer_code_anchors: bool,
    #[arg(long, conflicts_with_all = ["align_excerpts", "prefer_code_anchors"])]
    region_limit: Option<usize>,
    /// Experiment with explicitly requested pairs of PHP declarations.
    #[arg(long, requires = "region_limit")]
    declaration_pairs: bool,
    /// Compare reusing the source already used for the aligned excerpt.
    #[arg(long, requires = "region_limit")]
    reuse_source: bool,
    /// Share per-line lexical masks with the aligned excerpt.
    #[arg(long, requires = "reuse_source")]
    share_line_masks: bool,
    /// Resolve explicitly qualified PHP names in a checked long file.
    #[arg(long, requires = "reuse_source", conflicts_with = "share_line_masks")]
    scoped_php: bool,
    /// Compare namespace-qualified lookup within checked PHP files.
    #[arg(long, requires = "scoped_php")]
    namespace_php: bool,
    /// Rank verified literal PHP owners ahead of lexical distractors.
    #[arg(long, requires = "namespace_php")]
    rank_php_owner: bool,
    /// Use the file-byte budget for complete verified PHP methods.
    #[arg(long, requires = "namespace_php", conflicts_with = "rank_php_owner")]
    byte_budget_php: bool,
    /// Reject actual PHP mode exits while allowing close-tag text in supported literals.
    #[arg(long, requires = "byte_budget_php")]
    lex_php: bool,
    /// Rank verified owners while retaining the method byte budget.
    #[arg(long, requires = "byte_budget_php")]
    rank_byte_php_owner: bool,
    /// Use the experimental extended PHP grammar and shared line scoring.
    #[arg(long, requires = "byte_budget_php", conflicts_with_all = ["lex_php", "rank_byte_php_owner"])]
    php_retrieval_v2: bool,
    /// Include a matching method's closing brace when a split window clips it.
    #[arg(long, requires = "reuse_source", conflicts_with = "share_line_masks")]
    complete_php_edge: bool,
    /// Include source bytes for scoring disposable public fixtures.
    #[arg(long)]
    include_evidence: bool,
    task: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    ensure!(!args.align_excerpts || args.strategy == LabRetrieval::Normalized,
        "Excerpt alignment requires the normalized strategy");
    ensure!(args.region_limit.is_none_or(|limit| (1..=3).contains(&limit)
        && args.strategy == LabRetrieval::Normalized), "Regions require normalized retrieval and a limit of 1–3");
    let project = Project::new(&args.project)?;
    let mut rows = Vec::new();
    for _ in 0..3 {
        let start = Instant::now();
        let mut resolution = None;
        let result = if args.namespace_php {
            let retrieve = if args.byte_budget_php {
                retrieve_lab_php_namespace_byte_budgeted
            } else if args.rank_php_owner {
                retrieve_lab_php_namespace_ranked
            } else {
                retrieve_lab_php_namespace
            };
            let lookup = if args.php_retrieval_v2 {
                retrieve_lab_php_namespace_extended(
                    &project, &args.task, args.region_limit.unwrap(), args.declaration_pairs, args.complete_php_edge,
                )
            } else if args.lex_php || args.rank_byte_php_owner {
                retrieve_lab_php_namespace_candidate(
                    &project, &args.task, args.region_limit.unwrap(), args.declaration_pairs,
                    args.complete_php_edge, args.lex_php, args.rank_byte_php_owner,
                )
            } else {
                retrieve(&project, &args.task, args.region_limit.unwrap(),
                    args.declaration_pairs, args.complete_php_edge)
            };
            lookup.map(|lookup| {
                resolution = lookup.candidates.map(|items| {
                    let status = match items.len() {
                        0 => "unresolved",
                        1 => "single_in_context",
                        _ => "ambiguous",
                    };
                    json!({"status": status, "scope": "ranked_checked_files", "candidates": items.into_iter().map(|item| {
                        let mut candidate = json!({"path": item.path, "owner": item.owner,
                            "method": item.method, "evidence_included": item.evidence_included});
                        if args.byte_budget_php && !item.evidence_included {
                            candidate["evidence_omission"] = json!("byte_budget");
                        }
                        candidate
                    }).collect::<Vec<_>>()})
                });
                (lookup.context, Some(lookup.regions))
            })
        } else if let Some(limit) = args.region_limit {
            let split = if args.scoped_php || args.complete_php_edge {
                retrieve_lab_php_windows(
                    &project, &args.task, limit, args.declaration_pairs,
                    PhpWindows { scope: args.scoped_php, complete_edge: args.complete_php_edge },
                )
            } else if args.share_line_masks {
                retrieve_lab_regions_sharing_masks(&project, &args.task, limit, args.declaration_pairs)
            } else if args.reuse_source {
                retrieve_lab_regions_reusing_source(&project, &args.task, limit, args.declaration_pairs)
            } else if args.declaration_pairs {
                retrieve_lab_declarations(&project, &args.task, limit)
            } else {
                retrieve_lab_regions(&project, &args.task, limit)
            };
            split.map(|(context, regions)| (context, Some(regions)))
        } else if args.align_excerpts {
            retrieve_lab_aligned(&project, &args.task, args.prefer_code_anchors).map(|context| (context, None))
        } else {
            retrieve_lab(&project, &args.task, args.strategy).map(|context| (context, None))
        };
        let elapsed_us = start.elapsed().as_micros() as u64;
        let mut observation = match result {
            Ok((context, split)) => json!({
                "status": "selected", "elapsed_us": elapsed_us, "incomplete": context.incomplete,
                "files": context.files.iter().zip(&context.ranges).enumerate().map(|(i, (file, (first, last)))| {
                    if let Some(regions) = split.as_ref().and_then(|items| items[i].as_ref()) {
                        let overhead: usize = regions.iter().enumerate()
                            .map(|(n, r)| region_overhead(r.first_line, r.last_line, n != 0)).sum();
                        return json!({"path": file.path, "complete": false,
                            "bytes": regions.iter().map(|r| r.text.len()).sum::<usize>(), "overhead": overhead,
                            "regions": regions.iter().map(|r| {
                                let mut value = json!({"first_line":r.first_line,"last_line":r.last_line,
                                    "start_byte":r.start_byte,"end_byte":r.end_byte,"bytes":r.text.len()});
                                if args.include_evidence { value["text"] = json!(r.text); }
                                value
                            }).collect::<Vec<_>>()});
                    }
                    let mut value = json!({"path": file.path, "complete": !file.truncated, "bytes": file.text.len(),
                        "first_line": first, "last_line": last});
                    if args.include_evidence { value["text"] = json!(file.text); }
                    value
                }).collect::<Vec<_>>()
            }),
            Err(_) => json!({"status": "no_context", "elapsed_us": elapsed_us, "files": []}),
        };
        if let Some(resolution) = resolution {
            observation["php_resolution"] = resolution;
        }
        observation["peak_rss_bytes"] = json!(peak_rss_bytes());
        rows.push(observation);
    }
    println!("{}", json!(rows));
    Ok(())
}

#[cfg(windows)]
fn peak_rss_bytes() -> Option<usize> {
    use std::ffi::c_void;
    use std::mem::size_of;

    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemoryCounters {
        size: u32,
        page_fault_count: u32,
        peak_working_set: usize,
        working_set: usize,
        peak_paged_pool: usize,
        paged_pool: usize,
        peak_nonpaged_pool: usize,
        nonpaged_pool: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut c_void,
            counters: *mut ProcessMemoryCounters,
            size: u32,
        ) -> i32;
    }

    let size = size_of::<ProcessMemoryCounters>() as u32;
    let mut counters = ProcessMemoryCounters { size, ..Default::default() };
    // Use the current process pseudo-handle and a writable ABI-sized buffer.
    let available = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) };
    (available != 0).then_some(counters.peak_working_set)
}

#[cfg(target_os = "linux")]
fn peak_rss_bytes() -> Option<usize> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let peak = status.lines().find_map(|line| line.strip_prefix("VmHWM:"))?;
    Some(peak.split_whitespace().next()?.parse::<usize>().ok()? * 1024)
}

#[cfg(not(any(windows, target_os = "linux")))]
fn peak_rss_bytes() -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn frozen_strategies_do_not_surface_parent_restricted_or_linked_sources() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source");
        fs::create_dir(&root).unwrap();
        let outside = temp.path().join("outside.rs");
        fs::write(&outside, "pub fn canary_token() {}").unwrap();
        fs::write(root.join(".env"), "canary_token=outside").unwrap();
        fs::hard_link(&outside, root.join("linked.rs")).unwrap();
        let project = Project::new(&root).unwrap();
        for arm in <LabRetrieval as clap::ValueEnum>::value_variants() {
            assert!(retrieve_lab(&project, "Find canary_token in ../outside.rs or .env", *arm).is_err());
        }
        for prefer_code in [false, true] {
            assert!(retrieve_lab_aligned(&project, "Find canary_token in ../outside.rs or .env", prefer_code).is_err());
        }
        assert!(retrieve_lab_regions(&project, "Find canary_token in ../outside.rs or .env", 3).is_err());
    }
}
