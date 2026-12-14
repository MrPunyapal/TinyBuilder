//! The reviewed rehearsal binary has no live approval. No discovery or fallback.
use super::contract;
use anyhow::{ensure, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::Read,
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

const MANIFEST: &str = "14e4d644a3ea6a082171bbe707bb705e3bfee1e01988943741a880fa89242693";
const MODEL: &str = "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046";
const SERVER: &str = "38c5affb81c9a8f88f5538c7d11bc445e13bc46a2c6eda05694b8b31a8d45995";
const IMPL: &str = "c81c23738405831cacda737e64ce8f08870d4f44beb63e3aa9515b3ad2e4286e";
const REV: &str = "f86cb2c1fa58255f8052cc32aeede1b7482d4361";

pub struct Pins {
    pub exe: PathBuf,
    pub model: PathBuf,
    pub build: String,
    pub template: String,
    pub prompt: String,
    pub tokens: Vec<u32>,
    pub record: String,
    pub driver: String,
    _locks: Vec<File>,
}

fn plain(p: &Path) -> Result<()> {
    use std::path::{Component, Prefix};
    // Avoid even a metadata lookup on a UNC path or mapped remote drive.
    let mut parts = p.components();
    let letter = match parts.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::Disk(d) | Prefix::VerbatimDisk(d) => d,
            _ => anyhow::bail!("local drive only"),
        },
        _ => anyhow::bail!("absolute path required"),
    };
    ensure!(
        matches!(parts.next(), Some(Component::RootDir))
            && parts.all(
                |part| matches!(part,Component::Normal(s) if !s.to_string_lossy().contains(':'))
            ),
        "noncanonical path"
    );
    extern "system" {
        fn GetDriveTypeW(root: *const u16) -> u32;
    }
    let root = [letter as u16, 58, 92, 0];
    ensure!(
        unsafe { GetDriveTypeW(root.as_ptr()) } == 3,
        "fixed local drive required"
    );
    for a in p.ancestors() {
        ensure!(
            a.symlink_metadata()?.file_attributes() & 0x400 == 0,
            "reparse path"
        );
    }
    Ok(())
}

fn lock(p: &Path, max: u64) -> Result<File> {
    plain(p)?;
    // FILE_SHARE_READ only. Keep the handle until cleanup.
    let f = OpenOptions::new()
        .read(true)
        .share_mode(1)
        .custom_flags(0x00200000)
        .open(p)?;
    let m = f.metadata()?;
    ensure!(
        m.is_file() && m.file_attributes() & 0x400 == 0 && m.len() > 0 && m.len() <= max,
        "invalid file"
    );
    Ok(f)
}

fn digest(mut f: &File) -> Result<String> {
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}

pub fn approved(record: &Path, expected_driver: &str) -> Result<Pins> {
    // An owner-reviewed private record must be bound before compiling an independently
    // reviewed live binary. A CLI switch or environment variable at run time cannot arm it.
    let expected = option_env!("TINYBUILDER_SMOKE_RECORD_SHA256")
        .ok_or_else(|| anyhow::anyhow!("unarmed build"))?;
    ensure!(
        option_env!("TINYBUILDER_RUNTIME_MANIFEST_SHA256") == Some(MANIFEST),
        "unbound runtime"
    );
    let driver_file = lock(&std::env::current_exe()?, 128 << 20)?;
    let driver = digest(&driver_file)?;
    ensure!(expected_driver == driver, "driver digest");
    let mut data = Vec::new();
    lock(record, 64 << 10)?.read_to_end(&mut data)?;
    ensure!(
        format!("{:x}", Sha256::digest(&data)) == expected,
        "unapproved record"
    );
    let source =
        option_env!("TINYBUILDER_SMOKE_SOURCE").ok_or_else(|| anyhow::anyhow!("unbound source"))?;
    let (r, tokens) = validate_record(&data, source)?;
    let field = |k: &str| {
        r[k].as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow::anyhow!("missing pin"))
    };
    let root = PathBuf::from(field("runtime_root")?);
    plain(&root)?;
    let mut locks = vec![driver_file];
    for item in root.read_dir()? {
        ensure!(locks.len() < 259, "inventory limit");
        locks.push(lock(&item?.path(), 256 << 20)?);
    }
    let exe = tinybuilder::runtime::verify_runtime(&root)?;
    let mut raw = Vec::new();
    lock(&root.join("runtime-manifest.json"), 1 << 20)?.read_to_end(&mut raw)?;
    ensure!(
        format!("{:x}", Sha256::digest(&raw)) == MANIFEST,
        "manifest digest"
    );
    let inventory = contract::decode(&raw)?;
    ensure!(
        inventory["revision"] == "b12359"
            && inventory["files"]["llama-server.exe"] == SERVER
            && inventory["files"]["llama-server-impl.dll"] == IMPL,
        "binary identity"
    );
    let model = PathBuf::from(field("model_path")?);
    ensure!(
        model.file_name().and_then(|s| s.to_str())
            == Some("qwen2.5-coder-1.5b-instruct-q4_k_m.gguf"),
        "model name"
    );
    let f = lock(&model, 1117320768)?;
    ensure!(
        f.metadata()?.len() == 1117320768 && digest(&f)? == MODEL,
        "model identity"
    );
    locks.push(f);
    Ok(Pins {
        exe,
        model,
        build: field("build_info")?.into(),
        template: field("template_sha256")?.into(),
        prompt: field("prompt_sha256")?.into(),
        tokens,
        record: expected.into(),
        driver,
        _locks: locks,
    })
}

fn validate_record(data: &[u8], source: &str) -> Result<(serde_json::Value, Vec<u32>)> {
    let r = contract::decode(data)?;
    ensure!(
        r.as_object().unwrap().len() == 21,
        "unexpected record fields"
    );
    ensure!(
        r["platform"] == "windows-x64"
            && r["offline_verified"] == true
            && r["advisories_reviewed"] == true
            && r["license_reviewed"] == true
            && r["license"] == "Apache-2.0"
            && r["model_revision"] == REV
            && r["model_sha256"] == MODEL
            && r["model_bytes"] == 1117320768u64
            && r["manifest_sha256"] == MANIFEST
            && r["model"] == "Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF"
            && r["quantization"] == "Q4_K_M"
            && r["runtime"] == "b12359"
            && r["runtime_source"] == "b1b770d90d94cad9e9ea5b993bdbc383a522fb28",
        "identity"
    );
    let field = |k: &str| {
        r[k].as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow::anyhow!("missing pin"))
    };
    for k in [
        "template_sha256",
        "prompt_sha256",
        "tokenizer_sha256",
        "source",
    ] {
        let v = field(k)?;
        ensure!(
            v.len() == if k == "source" { 40 } else { 64 }
                && v.bytes().all(|b| b.is_ascii_hexdigit()),
            "malformed pin"
        );
    }
    ensure!(field("source")? == source, "source");
    let tokens: Vec<u32> = serde_json::from_value(r["prompt_ids"].clone())?;
    contract::reserve(tokens.len() as u64)?;

    for key in ["runtime_root", "model_path", "build_info"] {
        field(key)?;
    }
    Ok((r, tokens))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn static_identity() {
        // No runtime arguments or file contents can supply a missing build binding.
        assert!(option_env!("TINYBUILDER_SMOKE_RECORD_SHA256").is_none());
        let blocked = approved(Path::new("missing-fixture-record"), &"0".repeat(64));
        assert_eq!(blocked.err().unwrap().to_string(), "unarmed build");
        let hash = "1".repeat(64);
        let source = "2".repeat(40);
        let r = json!({"platform":"windows-x64","offline_verified":true,"advisories_reviewed":true,
        "license_reviewed":true,"license":"Apache-2.0","model_revision":REV,
        "model_sha256":MODEL,"model_bytes":1117320768u64,"manifest_sha256":MANIFEST,
        "model":"Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF","quantization":"Q4_K_M",
        "runtime":"b12359","runtime_source":"b1b770d90d94cad9e9ea5b993bdbc383a522fb28",
        "template_sha256":hash,"prompt_sha256":hash,"tokenizer_sha256":hash,"source":source,
        "prompt_ids":[1,2],"runtime_root":"fixture","model_path":"fixture","build_info":"fixture"});
        let check = |v: &serde_json::Value| validate_record(v.to_string().as_bytes(), &source);
        check(&r).unwrap();
        for k in r.as_object().unwrap().keys() {
            let mut altered = r.clone();
            altered[k] = serde_json::Value::Null;
            assert!(check(&altered).is_err(), "{k}");
        }
        for (key, value) in [
            ("model_sha256", json!(hash)),
            ("runtime", json!("b6500")),
            ("source", json!("0".repeat(40))),
            ("extra", json!(false)),
            ("prompt_ids", json!([])),
        ] {
            let mut altered = r.clone();
            altered[key] = value;
            assert!(check(&altered).is_err());
        }
        assert!(plain(Path::new(r"\\invalid\share\fixture")).is_err());
        let temp = tempfile::tempdir().unwrap();
        let f = temp.path().join("fixture.bin");
        std::fs::write(&f, b"fixture").unwrap();
        let held = lock(&f, 7).unwrap();
        assert!(std::fs::write(&f, b"changed").is_err());
        drop(held);
    }
}
