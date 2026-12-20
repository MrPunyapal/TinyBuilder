//! Model-free in-process latency measurement on a disposable fixture.
use anyhow::{ensure, Context, Result};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    time::Instant,
};
use tinybuilder::project::Project;

fn measure<T>(count: usize, mut operation: impl FnMut() -> Result<T>) -> Result<(u64, u64)> {
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        let start = Instant::now();
        std::hint::black_box(operation()?);
        values.push(start.elapsed().as_nanos().min(u64::MAX as u128) as u64);
    }
    values.sort_unstable();
    Ok((
        values[(count - 1) / 2],
        values[(count * 95).div_ceil(100) - 1],
    ))
}
fn run(root: &Path) -> Result<serde_json::Value> {
    let p = Project::new(root)?;
    ensure!(
        p.read("probe.txt")?.text == "tinybuilder-bench-marker\n",
        "Unexpected fixture"
    );
    // The fixture generator places only one occurrence of the marker.
    ensure!(
        p.search("tinybuilder-bench-marker")? == "probe.txt:1: tinybuilder-bench-marker",
        "Search result mismatch"
    );
    let read = measure(1000, || p.read("probe.txt"))?;
    let search = measure(20, || p.search("tinybuilder-bench-marker"))?;
    let patch = measure(100, || {
        let change = p.propose("patch.txt", "original", "updated")?;
        p.apply(change, true)?;
        ensure!(
            p.read("patch.txt")?.text == "updated\n",
            "Patch verification failed"
        );
        let revert = p.propose("patch.txt", "updated", "original")?;
        p.apply(revert, true)
    })?;
    ensure!(
        p.read("patch.txt")?.text == "original\n",
        "Fixture restoration failed"
    );
    ensure!(
        p.read("probe.txt")?.text == "tinybuilder-bench-marker\n",
        "Read fixture changed"
    );
    Ok(json!({"unit":"ns","cache":"warm; OS cache not controlled",
        "read":{"trials":1000,"p50":read.0,"p95":read.1},
        "search":{"trials":20,"p50":search.0,"p95":search.1},
        "patch_and_restore":{"trials":100,"p50":patch.0,"p95":patch.1}}))
}

const SYNTHETIC_FILES: usize = 20 * 50 + 2;

fn create_fixture(root: &Path) -> Result<()> {
    let content = "ordinary source line\n".repeat(128);
    for i in 0..20 {
        let directory = root.join(format!("folder-{i:02}"));
        fs::create_dir(&directory)?;
        for j in 0..50 {
            fs::write(directory.join(format!("source-{j:02}.txt")), &content)?;
        }
    }
    fs::write(root.join("probe.txt"), b"tinybuilder-bench-marker\n")?;
    fs::write(root.join("patch.txt"), b"original\n")?;
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let input = args
        .next()
        .context("Use --synthetic or supply a disposable fixture root")?;
    ensure!(args.next().is_none(), "Expected exactly one argument");
    if input == "--synthetic" {
        // The CI entry point only mutates files that it created for this run.
        let fixture = tempfile::Builder::new()
            .prefix("tinybuilder-file-bench-")
            .tempdir()?;
        create_fixture(fixture.path())?;
        let result = run(fixture.path())?;
        println!(
            "{}",
            json!({"format":"tinybuilder-native-file-benchmark-v1",
            "files":SYNTHETIC_FILES, "rust":result})
        );
        fixture.close()?;
    } else {
        // Preserve the interface for replaying the historical Python comparison.
        println!("{}", run(&PathBuf::from(input))?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixture_matches_historical_size_and_probe() -> Result<()> {
        let dir = tempfile::tempdir()?;
        create_fixture(dir.path())?;
        let mut count = 0;
        for entry in fs::read_dir(dir.path())? {
            let entry = entry?;
            count += if entry.file_type()?.is_dir() {
                fs::read_dir(entry.path())?
                    .collect::<std::io::Result<Vec<_>>>()?
                    .len()
            } else {
                1
            };
        }
        assert_eq!(count, SYNTHETIC_FILES);
        let project = Project::new(dir.path())?;
        assert_eq!(project.read("patch.txt")?.text, "original\n");
        assert_eq!(
            project.search("tinybuilder-bench-marker")?,
            "probe.txt:1: tinybuilder-bench-marker"
        );
        Ok(())
    }
}
