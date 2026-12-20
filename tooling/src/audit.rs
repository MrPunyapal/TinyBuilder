//! Build-only OSV inventory for both locks, including the patched path crate.
use crate::{
    archive::hash,
    repo,
    runtime::{create, json_bytes},
};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
    time::SystemTime,
};

const VENDOR: &str = "8de5d6533e6b9e711b9cbd0a8943a2db103546b6787d985d185a6136bafd2947";
const URL: &str = "https://api.osv.dev/v1/querybatch";
const LIMIT: usize = 8 << 20;

fn tree(path: &Path, prefix: &str, files: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    for child in path.read_dir()? {
        let child = child?;
        let path = child.path();
        let name = format!(
            "{prefix}{}",
            child.file_name().to_str().context("Vendor path")?
        );
        let meta = path.symlink_metadata()?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            ensure!(meta.file_attributes() & 0x400 == 0, "Vendor reparse point");
        }
        if meta.is_dir() {
            tree(&path, &format!("{name}/"), files)?;
        } else {
            ensure!(meta.is_file(), "Vendor link or special file");
            files.insert(name, Sha256::digest(fs::read(path)?).to_vec());
        }
    }
    Ok(())
}

pub(crate) fn verify_vendor() -> Result<()> {
    let mut files = BTreeMap::new();
    tree(&repo().join("rust/vendor/crossterm"), "", &mut files)?;
    let mut digest = Sha256::new();
    for (name, sha) in files {
        digest.update(name.as_bytes());
        digest.update([0]);
        digest.update(sha);
    }
    ensure!(
        format!("{:x}", digest.finalize()) == VENDOR,
        "Vendored Crossterm mismatch"
    );
    Ok(())
}

fn parse(data: &[u8]) -> Result<Value> {
    Ok(serde_json::to_value(
        std::str::from_utf8(data)?.parse::<toml::Table>()?,
    )?)
}
fn token(value: &str, extra: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}
fn packages(lock: &[u8], app: bool) -> Result<Vec<Value>> {
    let mut all = BTreeSet::new();
    let mut root = false;
    let mut vendor = false;
    let data = parse(lock)?;
    for pkg in data["package"].as_array().context("Cargo packages")? {
        let name = pkg["name"].as_str().context("name")?;
        let version = pkg["version"].as_str().context("version")?;
        ensure!(
            token(name, "_-") && token(version, ".+-"),
            "Invalid package identity"
        );
        if pkg.get("source").is_none() {
            if name
                == if app {
                    "tinybuilder"
                } else {
                    "tinybuilder-tooling"
                }
            {
                ensure!(!root, "Duplicate local root");
                root = true;
                continue;
            }
            ensure!(
                app && name == "crossterm" && version == "0.29.0" && !vendor,
                "Unknown local dependency"
            );
            vendor = true;
        } else {
            ensure!(
                pkg["source"] == "registry+https://github.com/rust-lang/crates.io-index"
                    && name != "crossterm",
                "Unknown dependency source"
            );
        }
        ensure!(all.insert((name, version)), "Duplicate crate");
    }
    ensure!(
        root && vendor == app && !all.is_empty(),
        "Incomplete lock inventory"
    );
    Ok(all
        .into_iter()
        .map(|(name, version)| json!({"name":name,"version":version}))
        .collect())
}

fn evaluate(rows: &[Value], response: Value) -> Result<Vec<Value>> {
    let results = response["results"]
        .as_array()
        .context("Missing OSV results")?;
    ensure!(rows.len() == results.len(), "Incomplete OSV results");
    let mut findings = vec![];
    for (pkg, result) in rows.iter().zip(results) {
        ensure!(
            result.is_object()
                && result.get("next_page_token").is_none()
                && result.get("error").is_none(),
            "Partial OSV result"
        );
        if let Some(vulns) = result.get("vulns") {
            for vuln in vulns.as_array().context("OSV list")? {
                let id = vuln["id"].as_str().context("Advisory ID")?;
                ensure!(id.len() <= 128 && token(id, "_.-"), "Invalid advisory ID");
                findings.push(json!({"name":pkg["name"],"version":pkg["version"],"id":id}));
            }
        }
    }
    Ok(findings)
}

fn query(rows: &[Value]) -> Result<Vec<Value>> {
    let queries=rows.iter().map(|p|json!({"package":{"name":p["name"],"ecosystem":"crates.io"},"version":p["version"]})).collect::<Vec<_>>();
    let data = serde_json::to_vec(&json!({"queries":queries}))?;
    let mut cmd = Command::new("curl");
    cmd.args([
        "--disable",
        "--proto",
        "=https",
        "--silent",
        "--show-error",
        "--fail",
        "--max-time",
        "60",
        "--max-filesize",
        "8388608",
        "--header",
        "Content-Type: application/json",
        "--data-binary",
        "@-",
        "--write-out",
        "\n%{http_code}",
        URL,
    ]);
    let output = crate::package::command(&mut cmd, &data, 65, false)?;
    let bytes = output
        .strip_suffix(b"\n200")
        .context("Unexpected OSV HTTP status")?;
    ensure!(bytes.len() <= LIMIT, "OSV response size");
    evaluate(rows, serde_json::from_slice(bytes)?)
}

fn inventory(dir: &str) -> Result<Value> {
    let app = dir == "rust";
    let path = repo().join(dir);
    let manifest = parse(&fs::read(path.join("Cargo.toml"))?)?;
    if app {
        ensure!(
            manifest["patch"] == json!({"crates-io":{"crossterm":{"path":"vendor/crossterm"}}}),
            "Unexpected patch"
        );
        verify_vendor()?;
    } else {
        ensure!(manifest.get("patch").is_none(), "Unexpected tooling patch");
    }
    let lock = fs::read(path.join("Cargo.lock"))?;
    let rows = packages(&lock, app)?;
    let mut report = json!({"lock_sha256":hash(&lock),"packages":rows});
    if app {
        report["vendored"] = json!({"name":"crossterm","version":"0.29.0","sha256":VENDOR});
    }
    Ok(report)
}

pub fn audit(out: &Path) -> Result<()> {
    let mut report = json!({"source":URL,"status":"incomplete","checked_at_unix":SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?.as_secs(),"findings":[]});
    let result = (|| -> Result<()> {
        for dir in ["rust", "tooling"] {
            let inventory = inventory(dir)?;
            let rows = inventory["packages"]
                .as_array()
                .context("Package inventory")?;
            for batch in rows.chunks(50) {
                for finding in query(batch)? {
                    eprintln!("{dir}: {finding}");
                    report["findings"].as_array_mut().unwrap().push(finding);
                }
            }
            report[dir] = inventory;
        }
        report["status"] = json!(if report["findings"] == json!([]) {
            "no known OSV matches"
        } else {
            "findings"
        });
        Ok(())
    })();
    create(out, &json_bytes(&report)?, false)?;
    result?;
    ensure!(report["status"] == "no known OSV matches", "OSV findings");
    Ok(())
}

#[test]
fn both_inventories_and_source_pins() -> Result<()> {
    for dir in ["rust", "tooling"] {
        let inventory = inventory(dir)?;
        let rows = inventory["packages"].as_array().unwrap();
        assert_eq!(
            rows.contains(&json!({"name":"crossterm","version":"0.29.0"})),
            dir == "rust"
        );
        assert_eq!(rows.iter().any(|r| r["name"] == "zip"), dir == "tooling");
    }
    let lock = include_str!("../../rust/Cargo.lock");
    for altered in [
        lock.replace("crossterm", "unknown"),
        lock.replace("registry+", "git+"),
    ] {
        assert!(packages(altered.as_bytes(), true).is_err());
    }
    Ok(())
}

#[test]
fn advisories_fail_closed() -> Result<()> {
    let rows = [json!({"name":"dep","version":"1"})];
    for result in [
        json!({}),
        json!({"results":[]}),
        json!({"results":[{"next_page_token":"more"}]}),
        json!({"results":[{"vulns":null}]}),
        json!({"results":[{"vulns":[{"id":"bad id"}]}]}),
    ] {
        assert!(evaluate(&rows, result).is_err());
    }
    assert!(evaluate(&rows, json!({"results":[{}]}))?.is_empty());
    assert_eq!(
        evaluate(
            &rows,
            json!({"results":[{"vulns":[{"id":"RUSTSEC-2026-0001"}]}]})
        )?[0]["id"],
        "RUSTSEC-2026-0001"
    );
    Ok(())
}
