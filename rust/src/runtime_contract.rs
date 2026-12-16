//! Only the current Rust test binary is spawned. No runtime or model files.
use super::*;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

const LIMIT: Duration = Duration::from_secs(8);
const KEY: &str = "FixtureKey42";
const ALIAS: &str = "fixture-alias";

#[test]
fn http_helper() {
    let Some(file) = std::env::var_os("TB_CONTRACT_PORT") else {
        return;
    };
    let scenario = std::env::var("TB_CONTRACT_CASE").unwrap();
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut port_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)
        .unwrap();
    write!(port_file, "{}", listener.local_addr().unwrap().port()).unwrap();
    drop(port_file);
    let end = Instant::now() + LIMIT * 3;
    let mut step = 0;
    while Instant::now() < end {
        let mut peer = match listener.accept() {
            Ok((peer, _)) => peer,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
                continue;
            }
            Err(e) => panic!("{e}"),
        };
        // Winsock inherits nonblocking mode from the listening socket.
        // Wait for the client to verify ownership before it sends any headers.
        peer.set_nonblocking(false).unwrap();
        peer.set_read_timeout(Some(LIMIT)).unwrap();
        peer.set_write_timeout(Some(LIMIT)).unwrap();
        if scenario == "blocked" {
            peer.write_all(b"X").unwrap();
            thread::sleep(LIMIT);
            return;
        }
        let mut reader = BufReader::new((&peer).take(8192));
        let mut lines = Vec::new();
        loop {
            let mut line = String::new();
            assert!(reader.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
            lines.push(line.trim().to_owned());
        }
        let mut credentials = lines
            .iter()
            .filter(|h| h.to_ascii_lowercase().starts_with("authorization:"));
        let auth = credentials.next();
        assert!(credentials.next().is_none());
        assert!(lines[0].starts_with(if step == 5 { "POST " } else { "GET " }));
        let path = lines[0].split_whitespace().nth(1).unwrap();
        let mut status = 200;
        let mut body = json!({"status":"ok"});
        match (step, path) {
            (0, "/health") => {
                assert!(auth.is_none());
                if scenario == "loading" {
                    status = 503;
                }
            }
            (1, "/props") => {
                assert!(auth.is_none());
                status = 401;
            }
            (2, "/props") => {
                assert_eq!(auth.unwrap(), "Authorization: Bearer invalid-session");
                if scenario != "permissive" {
                    status = 401;
                }
            }
            (3, "/props") | (4, "/v1/models") | (5, "/v1/chat/completions") => {
                assert_eq!(auth.unwrap(), &format!("Authorization: Bearer {KEY}"));
                if step == 4 {
                    let id = if scenario == "wrong" {
                        "foreign"
                    } else {
                        ALIAS
                    };
                    body = json!({"data":[{"id":id}]});
                }
                if step == 5 {
                    assert!(lines[0].starts_with("POST "));
                    let n = lines
                        .iter()
                        .find_map(|h| h.strip_prefix("Content-Length: "))
                        .unwrap()
                        .parse::<usize>()
                        .unwrap();
                    assert!(n <= 4096);
                    let mut bytes = vec![0; n];
                    reader.read_exact(&mut bytes).unwrap();
                    assert_eq!(
                        serde_json::from_slice::<Value>(&bytes).unwrap(),
                        request(ALIAS)
                    );
                    body = json!({"choices":[{"index":0,"message":{"role":"assistant","content":"OK"},"finish_reason":"stop"}],
                        "model":ALIAS,"usage":{"prompt_tokens":12,"completion_tokens":1,"total_tokens":13}});
                }
            }
            _ => panic!("unexpected fixture step"),
        }
        if status != 503 {
            step += 1;
        }
        let text = body.to_string();
        write!(peer,"HTTP/1.1 {status} Fixture\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",text.len()).unwrap();
    }
}

fn request(model: &str) -> Value {
    json!({"model":model,"messages":[{"role":"user","content":"Reply with exactly OK."}],
        "stream":false,"max_tokens":16,"temperature":0.0,"seed":1})
}

fn fixture(case: &str, check: impl FnOnce(&mut Runtime)) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("port");
    let mut cmd = process::command(&std::env::current_exe().unwrap());
    cmd.args(["--exact", "runtime::contract::http_helper"])
        .env("TB_CONTRACT_PORT", &file)
        .env("TB_CONTRACT_CASE", case);
    let mut child = Owned::spawn(&mut cmd).unwrap();
    let end = Instant::now() + LIMIT;
    let port = loop {
        if let Some(port) = fs::read_to_string(&file)
            .ok()
            .and_then(|s| s.parse::<u16>().ok())
        {
            break port;
        }
        assert!(
            Instant::now() < end && child.try_wait().unwrap().is_none(),
            "fixture startup"
        );
        thread::sleep(Duration::from_millis(10));
    };
    let mut rt = Runtime {
        child,
        port,
        base: format!("http://127.0.0.1:{port}"),
        alias: ALIAS.into(),
        key: KEY.into(),
    };
    check(&mut rt);
    let start = Instant::now();
    drop(rt);
    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(
        matches!(TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(4)),
                 Err(ref e) if e.kind() == std::io::ErrorKind::ConnectionRefused)
    );
}

#[test]
fn authenticated_round_trip_twice() {
    let serialized = serde_json::to_vec(&request(ALIAS)).unwrap();
    assert_eq!(serialized.len(), 147);
    assert_eq!(
        format!("{:x}", Sha256::digest(&serialized)),
        "c5cb4322f2cdc1c899f71b8c77c6e13fc3c2ed91e7c73c8540b325faba063395"
    );
    for _ in 0..2 {
        fixture("ok", |rt| {
            rt.ready_until(Instant::now() + LIMIT).unwrap();
            let reply = rt.complete_with_usage(request("replaced")).unwrap();
            assert_eq!(reply.message["content"], "OK");
            assert_eq!(
                (reply.prompt_tokens, reply.completion_tokens),
                (Some(12), Some(1))
            );
        });
    }
}

#[test]
fn refuses_bad_identity_and_permissive_auth() {
    for (case, expected) in [
        ("wrong", "Runtime identity mismatch"),
        ("permissive", "Runtime accepted invalid authentication"),
    ] {
        fixture(case, |rt| {
            assert_eq!(
                rt.ready_until(Instant::now() + LIMIT)
                    .unwrap_err()
                    .to_string(),
                expected
            )
        });
    }
}

#[test]
fn readiness_deadline_releases_listener() {
    fixture("loading", |rt| {
        for interval in [Duration::ZERO, Duration::from_millis(250)] {
            assert_eq!(
                rt.ready_until(Instant::now() + interval)
                    .unwrap_err()
                    .to_string(),
                "Runtime startup timed out"
            );
        }
    });
}

#[test]
fn startup_failure_and_normal_exit() {
    let dir = tempfile::tempdir().unwrap();
    // Windows reports a spawn failure. Unix starts the supervisor, then exits.
    let mut missing = process::command(&dir.path().join("absent"));
    let mut normal = process::command(&std::env::current_exe().unwrap());
    normal
        .args(["--exact", "runtime::contract::http_helper"])
        .env_remove("TB_CONTRACT_PORT");
    for (cmd, fail) in [(&mut missing, true), (&mut normal, false)] {
        match Owned::spawn(cmd) {
            Err(_) => assert!(fail && cfg!(windows)),
            Ok(mut child) => {
                let deadline = Instant::now() + LIMIT;
                loop {
                    if let Some(status) = child.try_wait().unwrap() {
                        if cfg!(windows) {
                            assert_eq!(status.success(), !fail);
                        }
                        break;
                    }
                    assert!(Instant::now() < deadline);
                    thread::sleep(Duration::from_millis(20));
                }
            }
        }
    }
}

#[test]
fn characterize_completion_gaps() {
    // Preserve the production finding. Review this control if the parser changes.
    let reply = json!({"model":"foreign","choices":[{"finish_reason":"stop","message":{}},{}],
        "usage":{"prompt_tokens":true,"completion_tokens":7,"total_tokens":1}});
    let result = parse_completion(&reply).unwrap();
    assert_eq!(
        (result.prompt_tokens, result.completion_tokens),
        (None, Some(7))
    );
    assert_eq!(result.message, json!({}));
    let tool = json!({"choices":[{"finish_reason":"tool_calls","message":{"role":"assistant",
        "tool_calls":[{"id":"call1","type":"function","function":{"name":"read","arguments":"{}"}}]}}]});
    assert_eq!(
        parse_completion(&tool).unwrap().message,
        tool["choices"][0]["message"]
    );
}

#[test]
fn cancel_by_dropping_owner() {
    let mut reader = None;
    fixture("blocked", |rt| {
        let mut stream = TcpStream::connect(("127.0.0.1", rt.port)).unwrap();
        stream.set_read_timeout(Some(LIMIT)).unwrap();
        stream.read_exact(&mut [0]).unwrap(); // peer accepted, request pending
        assert!(rt.child.connection_owned(&stream).unwrap());
        let (tx, rx) = std::sync::mpsc::sync_channel(0);
        reader = Some(thread::spawn(move || {
            tx.send(()).unwrap();
            stream.read(&mut [0])
        }));
        rx.recv_timeout(LIMIT).unwrap();
    });
    match reader.unwrap().join().unwrap() {
        Ok(0) => (),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted
            ) =>
        {
            ()
        }
        other => panic!("expected closed peer, got {other:?}"),
    }
}

#[test]
fn credential_and_request_bounds() {
    fixture("ok", |rt| {
        for (key, body, error) in [
            ("bad\r\nkey", json!({}), "Invalid runtime credential"),
            (KEY, json!("x".repeat(256 * 1024)), "Request too large"),
        ] {
            let result = loopback::authorized(
                &rt.child,
                rt.port,
                key,
                Endpoint::Completion,
                Some(&body),
                Duration::from_secs(1),
            );
            assert_eq!(result.unwrap_err().to_string(), error);
        }
    });
}

#[test]
fn synthetic_inventory_substitutions() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().canonicalize().unwrap();
    let (os, architecture, archive, sha) = pin("b12359").unwrap();
    let exe = if cfg!(windows) {
        "llama-server.exe"
    } else {
        "llama-server"
    };
    let mut files = BTreeMap::new();
    for name in [exe, "LICENSE", "fixture.lib"] {
        fs::write(dir.join(name), name).unwrap();
        files.insert(name, digest(&dir.join(name)).unwrap());
    }
    let manifest = json!({"schema":1,"revision":"b12359","os":os,"architecture":architecture,
        "archive":archive,"archive_sha256":sha,"executable":exe,"backend":"cpu",
        "files":files,"native_dependencies":["fixture.lib"]});
    let check = |data: &Value| {
        fs::write(
            dir.join("runtime-manifest.json"),
            serde_json::to_vec(data).unwrap(),
        )
        .unwrap();
        verify_runtime(&dir)
    };
    check(&manifest).unwrap();
    for (field, bad) in [
        ("architecture", json!("other")),
        ("archive_sha256", json!("0".repeat(64))),
        ("native_dependencies", json!(["missing"])),
        ("native_dependencies", json!(["fixture.lib", "fixture.lib"])),
        ("unexpected", json!(true)),
    ] {
        let mut changed = manifest.clone();
        changed[field] = bad;
        assert!(check(&changed).is_err());
    }
    fs::write(dir.join("extra.dll"), b"unexpected").unwrap();
    assert!(check(&manifest).is_err());
    fs::remove_file(dir.join("extra.dll")).unwrap();
    fs::write(dir.join("fixture.lib"), b"substituted").unwrap();
    assert_eq!(
        check(&manifest).unwrap_err().to_string(),
        "Runtime digest mismatch"
    );
}
