use super::{
    fixture, identity,
    policy::{gate, CANCEL},
    windows, wire,
};
use anyhow::{ensure, Result};
use rand::{distributions::Alphanumeric, Rng};
use serde_json::{json, Value};
use std::{
    net::TcpListener,
    os::windows::process::CommandExt,
    process::{Command, Stdio},
    sync::{atomic::Ordering, mpsc},
    thread,
    time::{Duration, Instant},
};

fn nonce(n: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(n)
        .map(char::from)
        .collect()
}

pub fn run(mode: &str, pins: Option<&identity::Pins>) -> Result<Value> {
    ensure!(cfg!(target_arch = "x86_64"), "unsupported architecture");
    ensure!(
        matches!(
            mode,
            "ok" | "mismatch" | "blocked" | "before" | "parse" | "cleanup" | "timeout"
        ) && pins.is_none()
            || cfg!(test) && matches!(mode, "telemetry" | "fail" | "fail_tree") && pins.is_none()
            || mode == "approved" && pins.is_some(),
        "invalid mode"
    );
    let alias = format!("tinybuilder-{}", nonce(24));
    let key = nonce(48);
    let port = TcpListener::bind(("127.0.0.1", 0))?.local_addr()?.port();
    super::policy::PARTIAL.store(false, Ordering::SeqCst);
    let mut command = match pins {
        Some(p) => Command::new(&p.exe),
        None => Command::new(std::env::current_exe()?),
    };
    let system = std::env::var_os("SystemRoot").ok_or_else(|| anyhow::anyhow!("SystemRoot"))?;
    command
        .env_clear()
        .env("SystemRoot", &system)
        .env("WINDIR", &system)
        .env("LLAMA_API_KEY", &key)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x00000004 | 0x08000000);
    let (build, template_sha, prompt_sha, tokens) = if let Some(p) = pins {
        let dir = p.exe.parent().unwrap();
        command
            .current_dir(dir)
            .env(
                "PATH",
                std::env::join_paths([
                    dir.to_owned(),
                    std::path::PathBuf::from(system).join("System32"),
                ])?,
            )
            .arg("--model")
            .arg(&p.model)
            .args([
                "--host",
                "127.0.0.1",
                "--port",
                &port.to_string(),
                "--alias",
                &alias,
                "--device",
                "none",
                "--n-gpu-layers",
                "0",
                "--offline",
                "--no-agent",
                "--no-webui-mcp-proxy",
                "--no-webui",
                "--no-slots",
                "--jinja",
                "--log-disable",
                "--ctx-size",
                "4096",
                "--parallel",
                "1",
            ]);
        (
            p.build.clone(),
            p.template.clone(),
            p.prompt.clone(),
            p.tokens.clone(),
        )
    } else {
        #[cfg(test)]
        command.args(["--exact", "tests::peer"]);
        #[cfg(not(test))]
        command.arg("--fixture-peer");
        command
            .env("TB_PORT", port.to_string())
            .env("TB_ALIAS", &alias)
            .env("TB_CASE", mode);
        (
            fixture::BUILD.into(),
            wire::hash(fixture::TEMPLATE),
            wire::hash(fixture::PROMPT),
            (0..12).collect(),
        )
    };
    #[cfg(test)]
    if matches!(mode, "fail" | "fail_tree") {
        command.stdin(Stdio::piped());
    }
    let job = windows::Job::new()?;
    let start = Instant::now();
    let deadline = start + Duration::from_secs(if pins.is_some() { 310 } else { 20 });
    let end = deadline - Duration::from_secs(5);
    gate(end)?;
    let mut child = command.spawn()?;
    if job.attach(&child).is_err() {
        // Exact suspended handle, never a PID lookup. Do not resume on attach failure.
        let killed = child.kill().is_ok();
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until && matches!(child.try_wait(), Ok(None)) {
            thread::sleep(Duration::from_millis(10));
        }
        return Ok(
            json!({"accepted":false,"outcome":"attach_failed","forced":killed,
            "exited":matches!(child.try_wait(),Ok(Some(_))),"cleanup":"uncertain"}),
        );
    }
    let pid = child.id();
    let mut monitor = windows::Monitor::default();
    let session = wire::Session {
        alias,
        key,
        port,
        pid,
        start,
        end,
        build,
        template_sha,
        prompt_sha,
        tokens,
        rehearsal: pins.is_none().then(|| mode.to_owned()),
    };
    let mut resumed = false;
    let mut worker = None;
    let response = (|| -> Result<Value> {
        gate(end)?;
        monitor.sample(&job, pid)?;
        if mode == "before" {
            CANCEL.store(true, Ordering::SeqCst);
        }
        gate(end)?;
        windows::resume_primary(&child)?;
        resumed = true;
        gate(end)?;
        let (tx, rx) = mpsc::sync_channel(1);
        worker = Some(thread::Builder::new().spawn(move || {
            let _ = tx.send(session.run());
        })?);
        #[cfg(test)]
        if mode == "telemetry" {
            super::policy::budget(None, None)?;
        }
        loop {
            let wait = gate(end)?.min(Duration::from_millis(100));
            match rx.recv_timeout(wait) {
                Ok(value) => {
                    let (accepted, expires) = value?;
                    monitor.sample(&job, pid)?;
                    gate(expires)?;
                    return Ok(accepted);
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => anyhow::bail!("worker failed"),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    if mode == "blocked" && super::policy::PARTIAL.load(Ordering::SeqCst) {
                        // The peer deliberately stalls after a partial body.
                        // Signal the reader and independently terminate our job.
                        CANCEL.store(true, Ordering::SeqCst);
                        anyhow::bail!("cancelled");
                    }
                    monitor.sample(&job, pid)?;
                }
            }
        }
    })();
    // Stop a waiting reader even if the supervisor lost telemetry before
    // readiness. Keep the failure reason separate from this internal signal.
    let cancelled = response.is_err() && CANCEL.swap(true, Ordering::SeqCst);
    let cleanup_start = Instant::now();
    let until = deadline.min(cleanup_start + Duration::from_secs(5));
    if mode == "cleanup" {
        CANCEL.store(true, Ordering::SeqCst);
    }
    #[cfg(test)]
    if matches!(mode, "fail" | "fail_tree") {
        assert!(response.is_ok(), "{mode}: {response:?}");
        if mode == "fail_tree" {
            // Add the surviving member only after sampling has finished.
            // Keep it suspended so it cannot race the primary's exit.
            let mut extra = Command::new(std::env::current_exe()?)
                .args(["--exact", "tests::peer"])
                .env_remove("TB_CASE")
                .stdin(Stdio::null())
                .creation_flags(4 | 0x08000000)
                .spawn()?;
            if let Err(error) = job.attach(&extra) {
                let _ = extra.kill();
                return Err(error);
            }
            assert!(job.members()?.contains(&extra.id()));
        }
        drop(child.stdin.take()); // peer exits independently after verified response
        while matches!(child.try_wait(), Ok(None)) && Instant::now() < until {
            thread::sleep(Duration::from_millis(5));
        }
    }
    let mut cleanup = windows::cleanup(job, &mut child, port, until);
    let mut joined = true;
    if let Some(worker) = worker {
        while !worker.is_finished() && Instant::now() < until {
            thread::sleep(Duration::from_millis(5));
        }
        joined = worker.is_finished() && worker.join().is_ok();
    }
    drop(child);
    cleanup.deadline_exceeded |= Instant::now() >= until;
    let outcome = if !cleanup.confirmed() || !joined {
        "cleanup_unverified"
    } else if cancelled || (response.is_ok() && CANCEL.load(Ordering::SeqCst)) {
        "cancelled"
    } else if Instant::now() >= deadline {
        "deadline"
    } else if let Err(err) = &response {
        match err.to_string().as_str() {
            "deadline" => "deadline",
            "token count" => "token_mismatch",
            "measurement or memory stop" => "resource_stop",
            "invalid JSON" | "completion identity" | "usage conflict" | "unexpected choice" => {
                "response_rejected"
            }
            _ => "operation_failed",
        }
    } else if !cleanup.execution_ok() {
        "server_exit_unverified"
    } else {
        "complete"
    };
    let mut report = json!({"schema":1,"runtime_qualified":false,"model_qualified":false,"token_source":if pins.is_some(){"server"}else{"synthetic"},"kind":if pins.is_some(){"runtime_smoke"}else{"trusted_fixture"},
        "identity":pins.map(|p|json!({"record":p.record,"driver":p.driver})),
        "accepted":outcome=="complete","outcome":outcome,"monitor":monitor,"resumed":resumed,"cleanup":cleanup,"joined":joined,
        "elapsed_ms":start.elapsed().as_millis(),"cleanup_ms":cleanup_start.elapsed().as_millis()});
    if outcome == "complete" {
        report["completion"] = response.unwrap();
    }
    if gate(until).is_err() && outcome == "complete" {
        report["accepted"] = json!(false);
        report["outcome"] = json!("late_or_cancelled");
        report.as_object_mut().unwrap().remove("completion");
    }
    Ok(report)
}
