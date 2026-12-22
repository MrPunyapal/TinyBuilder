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

const MANIFEST: &str = "b5830a3d4a70624d0b6211629f810f402d51c7983a88a445c1df94d3ad74ee5c";
const MODEL: &str = "cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046";
const SERVER: &str = "7405c3c0bf333fcaa35a51abfecb232d8bfa32da42bcfb97ef0d0cdb0d72228c";
const IMPL: &str = "869f8a999dea7b17c617d778bb5209c495549e04f8926a0b520348d823387888";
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
    pub(super) _locks: Vec<File>,
}

pub(super) fn plain(p: &Path) -> Result<()> {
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

pub(super) fn lock(p: &Path, max: u64) -> Result<File> {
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

pub(super) fn digest(mut f: &File) -> Result<String> {
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}

// The supported verifier intentionally accepts historical product pins only.
// This lab checks every file against the separately pinned b12658 manifest,
// hashing the same handles that remain locked through Job cleanup.
fn lock_inventory(
    root: &Path,
    mut files: serde_json::Map<String, serde_json::Value>,
) -> Result<Vec<File>> {
    let mut locks = Vec::new();
    let mut saw_manifest = false;
    for item in root.read_dir()? {
        let item = item?;
        let name = item
            .file_name()
            .into_string()
            .map_err(|_| anyhow::anyhow!("invalid filename"))?;
        if name == "runtime-manifest.json" {
            ensure!(!saw_manifest, "duplicate manifest");
            saw_manifest = true;
            continue;
        }
        let expected = files
            .remove(&name)
            .ok_or_else(|| anyhow::anyhow!("unexpected runtime file"))?;
        let file = lock(&item.path(), 256 << 20)?;
        ensure!(expected == digest(&file)?, "runtime file identity");
        locks.push(file);
    }
    ensure!(saw_manifest && files.is_empty(), "missing runtime file");
    Ok(locks)
}

fn bindings<'a>(
    record: Option<&'a str>,
    manifest: Option<&str>,
    source: Option<&'a str>,
) -> Result<(&'a str, &'a str)> {
    let record = record.ok_or_else(|| anyhow::anyhow!("unarmed build"))?;
    ensure!(manifest == Some(MANIFEST), "unbound runtime");
    let source = source.ok_or_else(|| anyhow::anyhow!("unbound source"))?;
    for (value, size) in [(record, 64), (source, 40)] {
        ensure!(
            value.len() == size && value.bytes().all(|b| b.is_ascii_hexdigit()),
            "bad build pin"
        );
    }
    Ok((record, source))
}

pub(super) fn elevation() -> Option<u32> {
    use std::ffi::c_void;
    type Handle = *mut c_void;
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> Handle;
        fn CloseHandle(h: Handle) -> i32;
    }
    #[link(name = "advapi32")]
    extern "system" {
        fn OpenProcessToken(p: Handle, access: u32, out: *mut Handle) -> i32;
        fn GetTokenInformation(
            token: Handle,
            class: i32,
            info: *mut u32,
            size: u32,
            written: *mut u32,
        ) -> i32;
    }
    let mut token = std::ptr::null_mut();
    // TOKEN_QUERY, TokenElevation. TOKEN_ELEVATION contains a single DWORD.
    if unsafe { OpenProcessToken(GetCurrentProcess(), 8, &mut token) } == 0 {
        return None;
    }
    let (mut elevated, mut written) = (u32::MAX, 0);
    let ok = unsafe { GetTokenInformation(token, 20, &mut elevated, 4, &mut written) };
    let closed = unsafe { CloseHandle(token) };
    (ok != 0 && closed != 0 && written == 4).then_some(elevated)
}

pub(super) fn check_elevation(value: Option<u32>) -> Result<()> {
    ensure!(value == Some(0), "elevated or unknown token");
    Ok(())
}

pub fn approved(record: &Path, expected_driver: &str) -> Result<Pins> {
    // Isolation and one-use consent remain external for the strict path.
    let bound = read_bound(
        record,
        expected_driver,
        option_env!("TINYBUILDER_SMOKE_RECORD_SHA256"),
        option_env!("TINYBUILDER_RUNTIME_MANIFEST_SHA256"),
        option_env!("TINYBUILDER_SMOKE_SOURCE"),
    )?;
    let validated = validate_record(&bound.data, bound.source)?;
    lock_pins(bound, validated)
}

// Both examples verify the running binary and the complete record before
// interpreting any paths. Each entry point supplies its own compile-time pins.
pub(super) struct Bound {
    pub(super) data: Vec<u8>,
    pub(super) source: &'static str,
    expected: &'static str,
    driver: String,
    driver_file: File,
}

pub(super) fn read_bound(
    record: &Path,
    expected_driver: &str,
    hash: Option<&'static str>,
    manifest: Option<&str>,
    source: Option<&'static str>,
) -> Result<Bound> {
    let (expected, source) = bindings(hash, manifest, source)?;
    check_elevation(elevation())?;
    let driver_file = lock(&std::env::current_exe()?, 128 << 20)?;
    let driver = digest(&driver_file)?;
    ensure!(expected_driver == driver, "driver digest");
    let mut data = Vec::new();
    lock(record, 64 << 10)?.read_to_end(&mut data)?;
    ensure!(
        format!("{:x}", Sha256::digest(&data)) == expected,
        "unapproved record"
    );
    Ok(Bound {
        data,
        source,
        expected,
        driver,
        driver_file,
    })
}

pub(super) fn lock_pins(bound: Bound, Validated(r, tokens): Validated) -> Result<Pins> {
    let field = |k: &str| {
        r[k].as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| anyhow::anyhow!("missing pin"))
    };
    let root = PathBuf::from(field("runtime_root")?);
    plain(&root)?;
    let manifest = lock(&root.join("runtime-manifest.json"), 1 << 20)?;
    let mut raw = Vec::new();
    (&manifest).read_to_end(&mut raw)?;
    ensure!(
        format!("{:x}", Sha256::digest(&raw)) == MANIFEST,
        "manifest digest"
    );
    let inventory = contract::decode(&raw)?;
    ensure!(
        inventory["schema"] == 1
            && inventory["revision"] == "b12658"
            && inventory["os"] == "windows"
            && inventory["architecture"] == "x64"
            && inventory["backend"] == "cpu"
            && inventory["executable"] == "llama-server.exe"
            && inventory["archive"] == "llama-b12658-bin-win-cpu-x64.zip"
            && inventory["archive_sha256"]
                == "4d4d84a55dc6cf47ae22b3ff8b933b2f889e98452977924cf17dc409b620b6a8"
            && inventory["files"]["llama-server.exe"] == SERVER
            && inventory["files"]["llama-server-impl.dll"] == IMPL,
        "binary identity"
    );
    // The exact manifest hash above also binds the dependency and notice lists.
    let files = inventory["files"]
        .as_object()
        .ok_or_else(|| anyhow::anyhow!("inventory"))?;
    let mut locks = lock_inventory(&root, files.clone())?;
    locks.extend([bound.driver_file, manifest]);
    let exe = root.join("llama-server.exe");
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
        record: bound.expected.into(),
        driver: bound.driver,
        _locks: locks,
    })
}

pub(super) struct Validated(serde_json::Value, Vec<u32>);

fn validate_record(data: &[u8], source: &str) -> Result<Validated> {
    let r = contract::decode(data)?;
    ensure!(
        r.as_object().unwrap().len() == 21,
        "unexpected record fields"
    );
    ensure!(r["offline_verified"] == true, "identity");
    validate_identity(r, source)
}

pub(super) fn validate_identity(r: serde_json::Value, source: &str) -> Result<Validated> {
    ensure!(
        r["platform"] == "windows-x64"
            && r["advisories_reviewed"] == true
            && r["license_reviewed"] == true
            && r["license"] == "Apache-2.0"
            && r["model_revision"] == REV
            && r["model_sha256"] == MODEL
            && r["model_bytes"] == 1117320768u64
            && r["manifest_sha256"] == MANIFEST
            && r["model"] == "Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF"
            && r["quantization"] == "Q4_K_M"
            && r["runtime"] == "b12658"
            && r["runtime_source"] == "03813c56e47f6cd7a9b9bc2ad8edcebed88ce342",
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
    Ok(Validated(r, tokens))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn locked_fixture_inventory() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let manifest = root.join("runtime-manifest.json");
        let dep = root.join("fixture.dll");
        let hash = format!("{:x}", Sha256::digest(b"fixture"));
        let files = json!({"fixture.dll":hash});
        let check = || lock_inventory(root, files.as_object().unwrap().clone());
        std::fs::write(&dep, b"fixture").unwrap();
        assert!(check().is_err());
        std::fs::write(manifest, b"fixture").unwrap();
        let locks = check().unwrap();
        assert!(std::fs::write(&dep, b"substitute").is_err());
        drop(locks);
        let extra = root.join("other.dll");
        std::fs::write(&extra, b"extra").unwrap();
        assert!(check().is_err());
        std::fs::remove_file(extra).unwrap();
        std::fs::write(&dep, b"substitute").unwrap();
        assert!(check().is_err());
        std::fs::remove_file(dep).unwrap();
        assert!(check().is_err());
    }
    #[test]
    fn static_identity() {
        // No runtime arguments or file contents can supply a missing build binding.
        assert!(option_env!("TINYBUILDER_SMOKE_RECORD_SHA256").is_none());
        let blocked = approved(Path::new("missing-fixture-record"), &"0".repeat(64));
        assert_eq!(blocked.err().unwrap().to_string(), "unarmed build");
        let hash = "1".repeat(64);
        let source = "2".repeat(40);
        check_elevation(Some(0)).unwrap();
        for state in [None, Some(1), Some(2)] {
            assert!(check_elevation(state).is_err());
        }
        assert!(matches!(elevation(), Some(0 | 1)));
        bindings(Some(&hash), Some(MANIFEST), Some(&source)).unwrap();
        assert!(bindings(Some(&hash), Some(&hash), Some(&source)).is_err());
        assert!(bindings(Some(&hash), None, Some(&source)).is_err());
        assert!(bindings(Some(&hash), Some(MANIFEST), None).is_err());
        assert!(bindings(Some(""), Some(MANIFEST), Some(&source)).is_err());
        assert!(bindings(Some(&hash), Some(MANIFEST), Some("invalid")).is_err());
        let r = json!({"platform":"windows-x64","offline_verified":true,"advisories_reviewed":true,
        "license_reviewed":true,"license":"Apache-2.0","model_revision":REV,
        "model_sha256":MODEL,"model_bytes":1117320768u64,"manifest_sha256":MANIFEST,
        "model":"Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF","quantization":"Q4_K_M",
        "runtime":"b12658","runtime_source":"03813c56e47f6cd7a9b9bc2ad8edcebed88ce342",
        "template_sha256":hash,"prompt_sha256":hash,"tokenizer_sha256":hash,"source":source,
        "prompt_ids":[1,2],"runtime_root":"fixture","model_path":"fixture","build_info":"fixture"});
        let check = |v: &serde_json::Value| validate_record(v.to_string().as_bytes(), &source);
        check(&r).unwrap();
        let mut connected = r.clone();
        connected["offline_verified"] = json!(false);
        assert!(check(&connected).is_err());
        connected
            .as_object_mut()
            .unwrap()
            .remove("offline_verified");
        connected["connected_host_risk_accepted"] = json!(true);
        assert!(check(&connected).is_err());
        assert!(check(&json!({"policy":"connected-development-v1","identity":connected})).is_err());
        for k in r.as_object().unwrap().keys() {
            let mut altered = r.clone();
            altered[k] = serde_json::Value::Null;
            assert!(check(&altered).is_err(), "{k}");
        }
        for (key, value) in [
            ("model_sha256", json!(hash)),
            ("runtime", json!("b6500")),
            ("runtime", json!("b12359")),
            (
                "runtime_source",
                json!("b1b770d90d94cad9e9ea5b993bdbc383a522fb28"),
            ),
            (
                "manifest_sha256",
                json!("14e4d644a3ea6a082171bbe707bb705e3bfee1e01988943741a880fa89242693"),
            ),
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
