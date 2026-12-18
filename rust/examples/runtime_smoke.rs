//! Explicit Windows x64 smoke lab. Ordinary builds can run only the trusted fixture.
//! No model discovery, proxy, arbitrary prompt, action, or retry.
#![cfg_attr(not(windows), allow(dead_code))]
#[path = "smoke/contract.rs"]
mod contract;
#[path = "smoke/diagnostic.rs"]
mod diagnostic;
#[cfg(windows)]
#[path = "smoke/fixture.rs"]
mod fixture;
#[cfg(windows)]
#[path = "smoke/identity.rs"]
mod identity;
#[path = "smoke/policy.rs"]
mod policy;
#[cfg(windows)]
#[allow(dead_code)] // Shared Job also exposes the product Drop path.
#[path = "smoke/windows.rs"]
mod windows;
#[path = "smoke/wire.rs"]
mod wire;

#[cfg(windows)]
#[path = "smoke/driver.rs"]
mod driver;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use std::process::ExitCode;
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--fixture-peer"] {
        return if fixture::serve().is_ok() {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }
    let result = (|| -> anyhow::Result<_> {
        windows::console()?;
        match args.as_slice() {
            [flag, mode] if flag == "--fixture" => driver::run(mode, None),
            [flag, record, driver] if flag == "--approved" => {
                let pins = identity::approved(std::path::Path::new(record), driver)?;
                driver::run("approved", Some(&pins))
            }
            _ => anyhow::bail!("arguments"),
        }
    })();
    if let Ok(report) = result {
        println!("{report}");
        if report["accepted"] == true {
            return ExitCode::SUCCESS;
        }
    } else {
        eprintln!("Smoke blocked before operation. Use --fixture ok for a model-free rehearsal.");
    }
    ExitCode::FAILURE
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows x64 only");
    std::process::exit(1);
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn peer() {
        if std::env::var_os("TB_CASE").is_some() {
            fixture::serve().unwrap();
        }
    }
    #[test]
    fn supervised_matrix() {
        for (case, result) in [
            ("ok", "complete"),
            ("unready", "operation_failed"),
            ("no_key", "operation_failed"),
            ("bad_key", "operation_failed"),
            ("denied", "operation_failed"),
            ("wrong_build", "operation_failed"),
            ("wrong_alias", "operation_failed"),
            ("wrong_prompt", "operation_failed"),
            ("wrong_ids", "operation_failed"),
            ("chat_http", "operation_failed"),
            ("chat_content", "response_rejected"),
            ("chat_fingerprint", "response_rejected"),
            ("fail", "server_exit_unverified"),
            ("fail_tree", "server_exit_unverified"),
            ("mismatch", "token_mismatch"),
            ("blocked", "cancelled"),
            ("before", "cancelled"),
            ("telemetry", "resource_stop"),
            ("parse", "cancelled"),
            ("cleanup", "cancelled"),
            ("timeout", "deadline"),
        ] {
            policy::CANCEL.store(false, std::sync::atomic::Ordering::SeqCst);
            let report = driver::run(case, None).unwrap();
            assert_eq!(report["outcome"], result, "{case} {report}");
            assert_eq!(report["accepted"], case == "ok");
            assert_eq!(report["resumed"], case != "before");
            assert_eq!(report["joined"], true);
            assert_eq!(report["cleanup"]["remaining"], 0);
            assert_eq!(report["cleanup"]["listener_released"], true);
            let cleanup = &report["cleanup"];
            if case.starts_with("fail") {
                assert_eq!(cleanup["exit_code"], 1);
                assert_eq!(cleanup["running_before_stop"], false);
                if case == "fail_tree" {
                    assert_eq!(cleanup["forced"], true);
                }
            } else {
                assert_eq!(cleanup["forced"], true);
                assert_eq!(cleanup["exit_code"], policy::SUPERVISOR_EXIT);
            }
            assert!(report["monitor"]["samples"].as_u64().unwrap() > 0);
            // Windows may also place a console host in this job.
            let rows = report["monitor"]["processes"].as_object().unwrap();
            assert!(rows.len() >= 2);
            assert_eq!(rows.values().filter(|r| r["in_job"] == false).count(), 1);
            assert!(rows
                .values()
                .all(|r| r["created_100ns"].as_u64().unwrap() > 0
                    && r["last_cpu_100ns"].as_u64() >= r["first_cpu_100ns"].as_u64()));
            assert_eq!(report.get("completion").is_some(), case == "ok");
            let expected = match case {
                "unready" => ("readiness", "readiness response", 200),
                "no_key" => ("auth_missing", "auth bypass", 200),
                "bad_key" => ("auth_invalid", "auth bypass", 200),
                "denied" => {
                    assert_eq!(report["failure"]["runtime_error"], "authentication_error");
                    ("properties", "expected HTTP success", 401)
                }
                "wrong_build" => ("properties", "build fingerprint", 200),
                "wrong_alias" => ("models", "alias mismatch", 200),
                "wrong_prompt" => ("apply_template", "rendered prompt", 200),
                "wrong_ids" => ("tokenize", "token ids", 200),
                "mismatch" => ("input_tokens", "token count", 200),
                "chat_http" => ("completion", "unexpected HTTP status", 400),
                "chat_content" => ("completion_validation", "unexpected choice", 200),
                "chat_fingerprint" => ("completion_validation", "completion fingerprint", 200),
                "telemetry" => ("monitor", "measurement or memory stop", 0),
                "before" | "blocked" | "cleanup" => ("supervisor", "cancelled", 0),
                "parse" => ("completion", "cancelled", 200),
                "timeout" => ("completion", "deadline", 200),
                "fail" | "fail_tree" => {
                    assert_eq!(report["cleanup_failure"]["stage"], "termination");
                    continue;
                }
                "ok" => {
                    assert!(report.get("failure").is_none());
                    continue;
                }
                _ => unreachable!(),
            };
            let detail = &report["failure"];
            assert_eq!(detail["stage"], expected.0, "{case} {detail}");
            assert_eq!(detail["reason"], expected.1, "{case} {detail}");
            assert_eq!(
                detail["http_status"].as_u64().unwrap_or(0),
                expected.2,
                "{case} {detail}"
            );
            match case {
                "timeout" | "chat_http" => assert_eq!(detail["phase"], "receive"),
                "parse" => assert_eq!(detail["phase"], "decode"),
                "denied" | "wrong_build" | "wrong_ids" | "chat_content" => {
                    assert_eq!(detail["phase"], "validate")
                }
                _ => {}
            }
            assert!(detail.to_string().len() <= 256);
            assert!(!report.to_string().contains("private-"));
        }
        policy::CANCEL.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}
