//! Bounded server for the same test executable only. No files or code from callers.
use super::{contract, wire};
use anyhow::{ensure, Result};
use serde_json::{json, Value};
use std::{
    env,
    io::{Read, Write},
    net::TcpListener,
    thread,
    time::{Duration, Instant},
};

pub const TEMPLATE: &str = "synthetic template";
pub const PROMPT: &str = "synthetic rendered prompt";
pub const BUILD: &str = "fixture-b12658";
pub fn serve() -> Result<()> {
    let port = env::var("TB_PORT")?.parse::<u16>()?;
    let alias = env::var("TB_ALIAS")?;
    let key = env::var("LLAMA_API_KEY")?;
    let mode = env::var("TB_CASE")?;
    ensure!(key.len() == 48 && alias.len() == 36, "invalid fixture");
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    listener.set_nonblocking(true)?;
    let end = Instant::now() + Duration::from_secs(20);
    let stages = [
        "/health",
        "/props",
        "/props",
        "/props",
        "/v1/models",
        "/apply-template",
        "/tokenize",
        wire::COUNT,
        wire::CHAT,
    ];
    for (i, path) in stages.iter().enumerate() {
        let mut s = loop {
            ensure!(Instant::now() < end, "fixture timeout");
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(_) => anyhow::bail!("fixture accept"),
            }
        };
        s.set_nonblocking(false)?;
        s.set_read_timeout(Some(Duration::from_secs(3)))?;
        s.set_write_timeout(Some(Duration::from_secs(3)))?;
        let mut buf = Vec::new();
        while !buf.ends_with(b"\r\n\r\n") {
            ensure!(buf.len() < 2048 && Instant::now() < end, "fixture header");
            let mut b = [0];
            s.read_exact(&mut b)?;
            buf.push(b[0]);
        }
        let h = std::str::from_utf8(&buf)?;
        let verb = if i < 5 { "GET" } else { "POST" };
        ensure!(
            h.starts_with(&format!("{verb} {path} HTTP/1.1\r\n")),
            "fixture sequence"
        );
        let auth: Vec<_> = h
            .lines()
            .filter_map(|l| l.strip_prefix("Authorization: Bearer "))
            .collect();
        match i {
            0 | 1 => ensure!(auth.is_empty(), "unexpected auth"),
            2 => ensure!(auth == ["invalid-session"], "negative probe"),
            _ => ensure!(auth == [key.as_str()], "fixture auth"),
        }
        let n = h
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length: "))
            .unwrap()
            .parse::<usize>()?;
        ensure!(n <= 4096, "fixture size");
        let mut body = vec![0; n];
        s.read_exact(&mut body)?;
        if i >= 5 {
            let expected = if i == 6 {
                json!({"content":PROMPT,"add_special":true,"parse_special":true})
            } else {
                contract::request(&alias)
            };
            ensure!(contract::decode(&body)? == expected, "fixture payload");
        } else {
            ensure!(body.is_empty(), "unexpected request body")
        }
        let mut code = 200;
        let reply: Value = match i {
            0 => json!({"status":"ok"}),
            1 | 2 => {
                code = 401;
                json!({"error":{"code":401}})
            }
            3 => {
                json!({"total_slots":1,"model_alias":alias,"build_info":BUILD,"chat_template":TEMPLATE,
                "default_generation_settings":{"n_ctx":4096}})
            }
            4 => json!({"data":[{"id":alias}]}),
            5 => json!({"prompt":PROMPT}),
            6 => json!({"tokens":(0..12).collect::<Vec<_>>()}),
            7 => {
                json!({"object":"response.input_tokens","input_tokens":if mode=="mismatch"{11}else{12}})
            }
            _ => contract::synthetic(&alias),
        };
        #[cfg(test)]
        let (code, reply) = match (mode.as_str(), i) {
            ("unready", 0) => (200, json!({"status":"not ready"})),
            ("no_key", 1) | ("bad_key", 2) => (200, json!({})),
            ("denied", 3) => (
                401,
                json!({"error":{"type":"authentication_error","message":key}}),
            ),
            ("wrong_build", 3) => {
                let mut v = reply;
                v["build_info"] = json!("private-build-string");
                (200, v)
            }
            ("wrong_alias", 4) => (200, json!({"data":[]})),
            ("wrong_prompt", 5) => (200, json!({"prompt":"private-rendering"})),
            ("wrong_ids", 6) => (200, json!({"tokens":[17]})),
            ("chat_http", 8) => (400, json!({"error":{"message":"private-runtime-error"}})),
            ("chat_content", 8) => {
                let mut v = reply;
                v["choices"][0]["message"]["content"] = json!("private-generated-text");
                (200, v)
            }
            ("chat_fingerprint", 8) => {
                let mut v = reply;
                v["system_fingerprint"] = json!("private-build-string");
                (200, v)
            }
            _ => (code, reply),
        };
        let text = reply.to_string();
        write!(s,"HTTP/1.1 {code} Fixture\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n",text.len())?;
        if i == 8 && matches!(mode.as_str(), "blocked" | "timeout") {
            s.write_all(b"{")?;
            thread::sleep(end.saturating_duration_since(Instant::now()));
            return Ok(());
        }
        s.write_all(text.as_bytes())?;
    }
    #[cfg(test)]
    if matches!(mode.as_str(), "fail" | "fail_tree") {
        let mut byte = [0];
        std::io::Read::read(&mut std::io::stdin(), &mut byte)?;
        std::process::exit(1);
    }
    // No second completion. Keep ownership observable until the supervisor closes the job.
    thread::sleep(end.saturating_duration_since(Instant::now()));
    Ok(())
}
