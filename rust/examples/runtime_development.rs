//! Windows x64, fixed-input private development only. No fixture or strict launch mode.
#[cfg(windows)]
#[path = "smoke/contract.rs"]
mod contract;
#[cfg(windows)]
#[path = "smoke/diagnostic.rs"]
mod diagnostic;
#[cfg(windows)]
#[path = "smoke/driver.rs"]
mod driver;
#[cfg(windows)]
#[allow(dead_code)] // The shared supervisor also supports the strict example's fixture.
#[path = "smoke/fixture.rs"]
mod fixture;
#[cfg(windows)]
#[allow(dead_code)] // Strict entry point is deliberately unreachable here.
#[path = "smoke/identity.rs"]
mod identity;
#[cfg(windows)]
#[path = "smoke/policy.rs"]
mod policy;
#[cfg(windows)]
#[allow(dead_code)]
#[path = "smoke/windows.rs"]
mod windows;
#[cfg(windows)]
#[path = "smoke/wire.rs"]
mod wire;

#[cfg(windows)]
mod development {
    use super::{contract, driver, identity, windows};
    use anyhow::{ensure, Result};
    use serde::Deserialize;
    use serde_json::{json, Value};
    use std::{
        fs::{File, OpenOptions},
        io::Write,
        os::windows::fs::OpenOptionsExt,
        path::Path,
    };

    const IDS: [u32; 34] = [
        151644, 8948, 198, 2610, 525, 1207, 16948, 11, 3465, 553, 54364, 14817, 13, 1446, 525, 264,
        10950, 17847, 13, 151645, 198, 151644, 872, 198, 20841, 448, 6896, 10402, 13, 151645, 198,
        151644, 77091, 198,
    ];
    const EMBEDDED_TEMPLATE: &str =
        "d5495a1e5db0611132a97e46a65dbb64a642a499421228b9c8b93229097fa9a4";
    // b12658 Jinja consumes the final LF. The record still pins the exact GGUF bytes.
    const EFFECTIVE_B12658_TEMPLATE: &str =
        "4e9918361c284a93880606d182d64da6a9fe97cdc1f5c5a78c1c8840444246fc";
    const PROMPT: &str = "14e5d4cae163fb93767fc7b9c66c887e6acbcb7041cdbe1d1c97c19cce7d8ea4";
    const TOKENIZER: &str = "db18a59f5f900ded3a1973ad90dabce36a3ef6df8b833779b0fa3bc74f0a5547";

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct DevelopmentV1 {
        policy: String,
        connected_host_risk_accepted: bool,
        trusted_loader_verified: bool,
        attempt_id: String,
        identity: Value,
    }

    fn validate(
        data: &[u8],
        source: &str,
        attempt: &str,
    ) -> Result<(identity::Validated, &'static str)> {
        // Decode unique object keys recursively before serde can discard duplicates.
        let record: DevelopmentV1 = serde_json::from_value(contract::decode(data)?)?;
        ensure!(
            record.policy == "connected-development-v1"
                && record.connected_host_risk_accepted
                && record.trusted_loader_verified
                && record.attempt_id == attempt
                && attempt.len() == 32
                && attempt
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "development approval"
        );
        let r = record.identity;
        // The common verifier requires all 20 fields. No offline attestation belongs here.
        ensure!(
            r.as_object().is_some_and(|m| m.len() == 20)
                && r["build_info"] == "b12658-03813c56e"
                && r["template_sha256"] == EMBEDDED_TEMPLATE
                && r["prompt_sha256"] == PROMPT
                && r["tokenizer_sha256"] == TOKENIZER
                && r["prompt_ids"] == json!(IDS.as_slice()),
            "development reference"
        );
        Ok((
            identity::validate_identity(r, source)?,
            EFFECTIVE_B12658_TEMPLATE,
        ))
    }

    fn loader(root: &Path) -> Result<()> {
        use std::os::windows::ffi::OsStringExt;
        #[link(name = "kernel32")]
        extern "system" {
            fn GetSystemDirectoryW(path: *mut u16, size: u32) -> u32;
        }
        let mut buf = [0u16; 32768];
        let n = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
        ensure!(n > 0 && n < buf.len(), "system directory");
        let actual = std::ffi::OsString::from_wide(&buf[..n]);
        let expected = root.join("System32");
        ensure!(
            expected.as_os_str().eq_ignore_ascii_case(&actual),
            "unexpected loader path"
        );
        identity::plain(&expected)?;
        ensure!(
            expected.canonicalize()? == Path::new(&actual).canonicalize()?,
            "loader identity"
        );
        Ok(())
    }

    // A copied record or driver still uses the same bound model directory.
    // Consume before spawning and never remove the marker, even on failure.
    fn claim(model: &Path, id: &str, record: &str, driver: &str) -> Result<File> {
        let path = model.with_file_name(format!("tinybuilder-development-{id}.used"));
        let mut marker = OpenOptions::new()
            .create_new(true)
            .write(true)
            .share_mode(0)
            .open(path)?;
        writeln!(marker, "{id} {record} {driver}")?;
        marker.sync_all()?;
        Ok(marker)
    }

    pub fn run(args: &[String]) -> Result<Value> {
        let [flag, record, digest, id] = args else {
            anyhow::bail!("arguments")
        };
        ensure!(
            flag == "--development-v1" && cfg!(target_arch = "x86_64"),
            "unsupported"
        );
        let bound = identity::read_bound(
            Path::new(record),
            digest,
            option_env!("TINYBUILDER_DEV_V1_RECORD_SHA256"),
            option_env!("TINYBUILDER_DEV_V1_MANIFEST_SHA256"),
            option_env!("TINYBUILDER_DEV_V1_SOURCE"),
        )?;
        let (validated, effective_template) = validate(&bound.data, bound.source, id)?;
        let root = std::env::var_os("SystemRoot").ok_or_else(|| anyhow::anyhow!("SystemRoot"))?;
        loader(Path::new(&root))?;
        windows::console()?;
        let mut pins = identity::lock_pins(bound, validated)?;
        pins.template = effective_template.into();
        let _marker = claim(&pins.model, id, &pins.record, &pins.driver)?;
        let mut report = driver::run("approved", Some(&pins))?;
        report["kind"] = json!("connected-development-v1");
        report["attempt_id"] = json!(id);
        Ok(report)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        const ID: &str = "0123456789abcdef0123456789abcdef";
        const SOURCE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

        fn sample() -> Value {
            json!({"policy":"connected-development-v1","attempt_id":ID,
                "connected_host_risk_accepted":true,"trusted_loader_verified":true,
                "identity":{"platform":"windows-x64","advisories_reviewed":true,
                "license_reviewed":true,"license":"Apache-2.0",
                "model_revision":"f86cb2c1fa58255f8052cc32aeede1b7482d4361",
                "model_sha256":"cc324af070c2ecbfd324a30884d2f951a7ff756aba85cb811a6ec436933bb046",
                "model_bytes":1117320768u64,"manifest_sha256":"b5830a3d4a70624d0b6211629f810f402d51c7983a88a445c1df94d3ad74ee5c",
                "model":"Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF","quantization":"Q4_K_M",
                "runtime":"b12658","runtime_source":"03813c56e47f6cd7a9b9bc2ad8edcebed88ce342",
                "template_sha256":EMBEDDED_TEMPLATE,"prompt_sha256":PROMPT,"tokenizer_sha256":TOKENIZER,
                "source":SOURCE,"prompt_ids":IDS.as_slice(),"runtime_root":"fixture",
                "model_path":"fixture","build_info":"b12658-03813c56e"}})
        }

        fn properties(value: &Value, expected: &str) -> Result<()> {
            let mut at = crate::diagnostic::Stage::new("properties");
            at.phase = Some("validate");
            at.status = Some(200);
            crate::wire::check_template(value, expected, &mut at).map_err(|e| e.context(at))
        }

        #[test]
        fn effective_template_is_exact() {
            let raw = include_str!("smoke/qwen/chat_template.jinja");
            assert_eq!(raw.len(), 2509);
            assert_eq!(crate::wire::hash(raw), EMBEDDED_TEMPLATE);
            let effective = raw.strip_suffix('\n').unwrap();
            assert_eq!(effective.len(), 2508);
            assert!(!effective.ends_with('\n'));
            let (_, expected) = validate(sample().to_string().as_bytes(), SOURCE, ID).unwrap();
            assert_eq!(expected, EFFECTIVE_B12658_TEMPLATE);
            assert_eq!(crate::wire::hash(effective), expected);
            let reply = json!({"chat_template":effective});
            properties(&reply, expected).unwrap();
            let escaped = reply.to_string().replace("<", "\\u003c");
            assert_ne!(escaped, reply.to_string());
            properties(&contract::decode(escaped.as_bytes()).unwrap(), expected).unwrap();
            for altered in [
                raw.to_owned(),
                format!("{raw}\n"),
                format!("{effective} "),
                effective.replacen("assistant", "ASSISTANT", 1),
            ] {
                let err = properties(&json!({"chat_template":altered}), expected).unwrap_err();
                let detail = crate::diagnostic::failure(&err);
                assert_eq!(detail["reason"], "template digest");
                assert_eq!(detail["template_bytes"], altered.len());
                assert_eq!(detail["template_sha256"], crate::wire::hash(&altered));
            }
        }

        #[test]
        fn template_diagnostics_are_bounded() {
            let private = "SECRET-\u{e9}".repeat(4096);
            for (props, reason) in [
                (json!({}), "template missing"),
                (json!({"chat_template":null}), "template type"),
                (
                    json!({"chat_template":{"message":private}}),
                    "template type",
                ),
                (json!({"chat_template":false}), "template type"),
                (json!({"chat_template":""}), "template empty"),
                (json!({"chat_template":private}), "template digest"),
            ] {
                let err = properties(&props, EFFECTIVE_B12658_TEMPLATE).unwrap_err();
                let detail = crate::diagnostic::failure(&err);
                assert_eq!(detail["reason"], reason);
                assert_eq!(detail["stage"], "properties");
                assert_eq!(detail["phase"], "validate");
                assert_eq!(detail["http_status"], 200);
                if let Some(text) = props["chat_template"].as_str() {
                    assert_eq!(detail["template_bytes"], text.len());
                    assert_eq!(detail["template_sha256"], crate::wire::hash(text));
                } else {
                    assert!(detail.get("template_bytes").is_none());
                    assert!(detail.get("template_sha256").is_none());
                }
                assert!(!detail.to_string().contains("SECRET"));
                assert!(detail.to_string().len() <= 256);
            }
            assert!(properties(&json!({"chat_template":""}), &crate::wire::hash("")).is_err());
        }

        #[test]
        fn unarmed_and_strict_flags_blocked() {
            let mut args = ["--development-v1", "missing", "digest", ID].map(String::from);
            assert_eq!(run(&args).unwrap_err().to_string(), "unarmed build");
            args[0] = "--approved".into();
            assert!(run(&args).is_err());
            assert!(run(&args[..3]).is_err());
        }

        #[test]
        fn policy_and_evidence_are_closed() {
            let ok = sample();
            let check = |v: &Value| validate(v.to_string().as_bytes(), SOURCE, ID);
            check(&ok).unwrap();
            assert!(validate(
                ok.to_string().as_bytes(),
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                ID
            )
            .is_err());
            for invalid in ["", "../invalid", "0123456789ABCDEF0123456789ABCDEF"] {
                let mut v = ok.clone();
                v["attempt_id"] = json!(invalid);
                assert!(validate(v.to_string().as_bytes(), SOURCE, invalid).is_err());
            }
            for key in ok.as_object().unwrap().keys() {
                let mut v = ok.clone();
                v.as_object_mut().unwrap().remove(key);
                assert!(check(&v).is_err(), "{key}");
            }
            for key in ok["identity"].as_object().unwrap().keys() {
                let mut v = ok.clone();
                v["identity"][key] = Value::Null;
                assert!(check(&v).is_err(), "{key}");
            }
            for key in [
                "trusted_loader_verified",
                "connected_host_risk_accepted",
                "extra",
            ] {
                let mut v = ok.clone();
                v[key] = json!(false);
                assert!(check(&v).is_err());
            }
            for (key, value) in [
                ("source", json!("0".repeat(40))),
                ("prompt_ids", json!([1, 2])),
                ("tokenizer_sha256", json!("1".repeat(64))),
                ("runtime", json!("b12359")),
                ("runtime_source", json!("a".repeat(40))),
                ("model_sha256", json!("0".repeat(64))),
                ("manifest_sha256", json!("0".repeat(64))),
                ("build_info", json!("b12658-other")),
                ("template_sha256", json!(EFFECTIVE_B12658_TEMPLATE)),
                ("offline_verified", json!(true)),
                ("unknown", json!(true)),
            ] {
                let mut v = ok.clone();
                v["identity"][key] = value;
                assert!(check(&v).is_err());
            }
            let mut strict = ok["identity"].clone();
            strict["offline_verified"] = json!(true);
            assert!(check(&strict).is_err());
            let mut wrong = ok.clone();
            wrong["policy"] = json!("strict");
            assert!(check(&wrong).is_err());
            assert!(validate(
                ok.to_string().as_bytes(),
                SOURCE,
                "00000000000000000000000000000000"
            )
            .is_err());
            let duplicate =
                ok.to_string()
                    .replacen('{', r#"{"policy":"connected-development-v1","#, 1);
            assert!(validate(duplicate.as_bytes(), SOURCE, ID).is_err());
        }

        #[test]
        fn system_directory_is_not_caller_selected() {
            loader(Path::new(&std::env::var_os("SystemRoot").unwrap())).unwrap();
            assert!(loader(Path::new("fixture")).is_err());
        }

        #[test]
        fn spent_even_after_failure() {
            let tmp = tempfile::tempdir().unwrap();
            let model = tmp.path().join("fixture");
            let first = claim(&model, ID, "record", "driver").unwrap();
            assert!(claim(&model, ID, "other", "other").is_err());
            drop(first);
            assert!(claim(&model, ID, "record", "driver").is_err());
        }
    }
}

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;
    match development::run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(report) => {
            println!("{report}");
            if report["accepted"] == true {
                return ExitCode::SUCCESS;
            }
        }
        Err(_) => {
            eprintln!("Development blocked or failed. Stop and inspect the attempt register.")
        }
    }
    ExitCode::FAILURE
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows x64 only");
    std::process::exit(1);
}
