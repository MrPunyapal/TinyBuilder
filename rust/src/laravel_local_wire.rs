use crate::{
    contract::{self, decode},
    diagnostic::Stage,
    policy::gate,
};
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    net::TcpStream,
    thread,
    time::{Duration, Instant},
};

pub const CHAT: &str = "/v1/chat/completions";
pub const COUNT: &str = "/v1/chat/completions/input_tokens";

pub struct Session {
    pub port: u16,
    pub alias: String,
    pub key: String,
    pub pid: u32,
    pub build: String,
    pub template_sha: String,
    pub prompt_sha: String,
    pub tokens: Vec<u32>,
    pub start: Instant,
    pub end: Instant,
    pub rehearsal: Option<String>,
}
pub fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}

pub(crate) fn check_template(props: &Value, expected: &str, at: &mut Stage) -> Result<()> {
    let value = props.get("chat_template").context("template missing")?;
    let text = value.as_str().context("template type")?;
    let digest = Sha256::digest(text.as_bytes());
    if text.is_empty() || format!("{digest:x}") != expected {
        at.template = Some((text.len(), digest));
        ensure!(!text.is_empty(), "template empty");
        bail!("template digest");
    }
    Ok(())
}

fn header(raw: &[u8], at: &mut Stage) -> Result<(u16, usize)> {
    ensure!(raw.is_ascii() && raw.len() <= 32768, "header limit");
    let mut lines = std::str::from_utf8(raw)?.split("\r\n");
    let status = lines.next().unwrap_or("");
    let mut parts = status.splitn(3, ' ');
    ensure!(
        parts.next() == Some("HTTP/1.1") && status.bytes().all(|b| (32..127).contains(&b)),
        "invalid status"
    );
    let status = parts.next();
    at.status = status
        .filter(|s| s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|n| (100..=599).contains(n));
    let code = match status {
        Some("200") => 200,
        Some("401") => 401,
        Some("503") => 503,
        _ => bail!("unexpected HTTP status"),
    };
    let mut fields = std::collections::BTreeMap::new();
    for line in lines {
        let (k, v) = line
            .split_once(':')
            .ok_or_else(|| anyhow::anyhow!("invalid header"))?;
        ensure!(
            !k.is_empty()
                && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && v.bytes().all(|b| (32..127).contains(&b) || b == 9)
                && fields.insert(k.to_ascii_lowercase(), v.trim()).is_none(),
            "ambiguous header"
        );
    }
    let n = fields
        .get("content-length")
        .ok_or_else(|| anyhow::anyhow!("missing length"))?;
    ensure!(
        n.bytes().all(|b| b.is_ascii_digit()) && n.len() <= 8,
        "bad length"
    );
    let len = n.parse::<usize>().context("bad length")?;
    ensure!((1..=contract::LIMIT).contains(&len), "length limit");
    ensure!(
        !fields.contains_key("transfer-encoding"),
        "transfer encoding"
    );
    ensure!(
        fields
            .get("content-encoding")
            .is_none_or(|v| v.eq_ignore_ascii_case("identity")),
        "content encoding"
    );
    ensure!(
        fields.get("content-type").is_some_and(|s| s
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .eq_ignore_ascii_case("application/json")),
        "content type"
    );
    Ok((code, len))
}

fn pause(end: Instant) -> Result<()> {
    thread::sleep(gate(end)?.min(Duration::from_millis(5)));
    Ok(())
}

fn exchange(
    mut s: TcpStream,
    data: &[u8],
    end: Instant,
    scenario: Option<&str>,
    at: &mut Stage,
) -> Result<(u16, Value)> {
    at.phase = Some("send");
    s.set_nonblocking(true).context("socket mode")?;
    let mut sent = 0;
    while sent < data.len() {
        gate(end)?;
        match s.write(&data[sent..]) {
            Ok(0) => bail!("short write"),
            Ok(n) => sent += n,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => pause(end)?,
            Err(e) => return Err(e).context("send failed"),
        }
    }
    at.phase = Some("receive");
    let mut buf = [0; 8192];
    let mut wire = Vec::new();
    let mut framing = None;
    loop {
        gate(end)?;
        match s.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let previous = wire.len();
                wire.extend_from_slice(&buf[..n]);
                if framing.is_none() {
                    let begin = previous.saturating_sub(3);
                    if let Some(i) = wire[begin..].windows(4).position(|b| b == b"\r\n\r\n") {
                        let pos = begin + i;
                        let (code, n) = header(&wire[..pos], at)?;
                        framing = Some((code, pos + 4, n));
                    } else {
                        ensure!(wire.len() <= 32771, "header limit");
                    }
                }
                if let Some((_, offset, n)) = framing {
                    ensure!(wire.len() <= offset + n, "excess data");
                    if scenario == Some("blocked") && wire.len() > offset && wire.len() < offset + n
                    {
                        super::policy::PARTIAL.store(true, std::sync::atomic::Ordering::SeqCst);
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => pause(end)?,
            Err(e) => return Err(e).context("receive failed"),
        }
    }
    let (code, offset, n) = framing.ok_or_else(|| anyhow::anyhow!("missing header"))?;
    ensure!(wire.len() == offset + n, "short body");
    at.phase = Some("decode");
    let value = if scenario == Some("parse") {
        // Inject cancellation after reading the first byte, inside serde's reader.
        struct Interrupt<'a>(&'a [u8]);
        impl Read for Interrupt<'_> {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                let n = self.0.read(buf)?;
                super::policy::CANCEL.store(true, std::sync::atomic::Ordering::SeqCst);
                Ok(n)
            }
        }
        contract::interruptible(Interrupt(&wire[offset..]))?
    } else {
        decode(&wire[offset..])?
    };
    gate(end)?;
    at.response(&value);
    Ok((code, value))
}

pub(super) fn request_body(path: &str, payload: Option<&Value>) -> Result<String> {
    let body = payload.map(Value::to_string).unwrap_or_default();
    ensure!(
        body.len()
            <= if path == CHAT {
                contract::CHAT_LIMIT
            } else {
                contract::PREFLIGHT_LIMIT
            },
        "request limit"
    );
    Ok(body)
}

pub(super) fn check_rendered(prompt: &Value, digest: &str) -> Result<()> {
    ensure!(
        prompt.as_object().is_some_and(|obj| obj.len() == 1)
            && prompt["prompt"]
                .as_str()
                .is_some_and(|s| !s.is_empty() && hash(s) == digest),
        "rendered prompt"
    );
    Ok(())
}
pub(super) fn check_ids(ids: &Value, expected: &[u32]) -> Result<u64> {
    // Product input is arbitrary user text: the verified local tokenizer
    // must return a bounded vector of valid Qwen IDs; the separate input
    // count endpoint must agree. No claim of independent vector matching.
    ensure!(expected.is_empty(), "dynamic token profile");
    let tokens = ids["tokens"].as_array().context("token vector")?;
    ensure!(
        ids.as_object().is_some_and(|m| m.len() == 1),
        "token vector shape"
    );
    let n = tokens.len() as u64;
    contract::reserve(n)?;
    ensure!(
        tokens
            .iter()
            .all(|v| v.as_u64().is_some_and(|id| id < contract::VOCAB_SIZE)),
        "token ids"
    );
    Ok(n)
}
pub(super) fn check_count(count: &Value, n: u64) -> Result<()> {
    ensure!(
        count == &json!({"object":"response.input_tokens","input_tokens":n}),
        "token count"
    );
    Ok(())
}

impl Session {
    #[cfg(windows)]
    fn owned(&self) -> Result<bool> {
        crate::windows::listener_owned(self.pid, self.port)
    }
    #[cfg(not(windows))]
    fn owned(&self) -> Result<bool> {
        bail!("unsupported host")
    }
    fn call(
        &self,
        at: &mut Stage,
        path: &str,
        key: Option<&str>,
        payload: Option<&Value>,
        end: Instant,
    ) -> Result<(u16, Value)> {
        gate(end)?;
        at.phase = Some("listener_owner");
        ensure!(self.owned()?, "listener changed");
        at.phase = Some("connect");
        let s = TcpStream::connect_timeout(
            &([127, 0, 0, 1], self.port).into(),
            gate(end)?.min(Duration::from_secs(2)),
        )
        .context("connect")?;
        at.phase = Some("connection_owner");
        let client = s.local_addr().context("local address")?;
        ensure!(
            client.ip().is_loopback()
                && client.port() != self.port
                && s.peer_addr().context("peer address")? == ([127, 0, 0, 1], self.port).into(),
            "invalid tuple"
        );
        #[cfg(windows)]
        {
            let limit = end.min(Instant::now() + Duration::from_secs(2));
            while !crate::windows::connection_owned(self.pid, self.port, client.port())? {
                pause(limit)?;
            }
            gate(limit)?;
        }
        at.phase = Some("request");
        let method = if payload.is_some() { "POST" } else { "GET" };
        let body = contract::outgoing(&self.alias, path, payload)?;
        let auth = key
            .map(|k| format!("Authorization: Bearer {k}\r\n"))
            .unwrap_or_default();
        let raw=format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n{auth}Content-Type: application/json\r\nAccept-Encoding: identity\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",self.port,body.len());
        let scenario = if path == CHAT {
            self.rehearsal.as_deref()
        } else {
            None
        };
        let result = exchange(s, raw.as_bytes(), end, scenario, at)?;
        at.phase = Some("listener_recheck");
        ensure!(self.owned()?, "listener lost");
        gate(end)?;
        at.phase = Some("validate");
        Ok(result)
    }
    fn ok(&self, at: &mut Stage, path: &str, body: Option<&Value>, end: Instant) -> Result<Value> {
        let (code, v) = self.call(at, path, Some(&self.key), body, end)?;
        ensure!(code == 200, "expected HTTP success");
        Ok(v)
    }
    // Consumed once. The only retry loop is public readiness.
    pub fn run(self) -> Result<(Value, Instant)> {
        let mut at = Stage::new("listener");
        self.run_inner(&mut at).context(at)
    }
    fn run_inner(&self, at: &mut Stage) -> Result<(Value, Instant)> {
        let startup = self.end.min(self.start + Duration::from_secs(180));
        loop {
            *at = Stage::new("listener");
            gate(startup)?;
            if self.owned()? {
                *at = Stage::new("readiness");
                match self.call(at, "/health", None, None, startup)? {
                    (200, v) if v["status"] == "ok" => break,
                    (503, _) => (),
                    _ => bail!("readiness response"),
                }
            }
            pause(startup)?;
        }
        for key in [None, Some("invalid-session")] {
            *at = Stage::new(if key.is_none() {
                "auth_missing"
            } else {
                "auth_invalid"
            });
            ensure!(
                self.call(at, "/props", key, None, startup)?.0 == 401,
                "auth bypass"
            );
        }
        *at = Stage::new("properties");
        let p = self.ok(at, "/props", None, startup)?;
        ensure!(
            p["default_generation_settings"]["n_ctx"].as_u64() == Some(contract::CONTEXT),
            "context mismatch"
        );
        ensure!(p["total_slots"] == 1, "slot mismatch");
        ensure!(p["model_alias"] == self.alias, "model alias");
        ensure!(p["build_info"] == self.build, "build fingerprint");
        check_template(&p, &self.template_sha, at)?;
        *at = Stage::new("models");
        let m = self.ok(at, "/v1/models", None, startup)?;
        ensure!(
            m["data"]
                .as_array()
                .is_some_and(|a| a.len() == 1 && a[0]["id"] == self.alias),
            "alias mismatch"
        );
        gate(startup)?;
        let ready = self.start.elapsed();
        let tokens = self.end.min(Instant::now() + Duration::from_secs(5));
        let body = contract::request(&self.alias);
        *at = Stage::new("apply_template");
        let prompt = self.ok(at, "/apply-template", Some(&body), tokens)?;
        check_rendered(&prompt, &self.prompt_sha)?;
        *at = Stage::new("tokenize");
        let ids = self.ok(
            at,
            "/tokenize",
            Some(&json!({"content":prompt["prompt"],"add_special":true,"parse_special":true})),
            tokens,
        )?;
        let n = check_ids(&ids, &self.tokens)?;
        *at = Stage::new("input_tokens");
        let count = self.ok(at, COUNT, Some(&body), tokens)?;
        check_count(&count, n)?;
        gate(tokens)?;
        let sent = Instant::now();
        let completion = if self.rehearsal.as_deref() == Some("timeout") {
            Duration::from_millis(400)
        } else {
            Duration::from_secs(120)
        };
        let done = self.end.min(sent + completion);
        *at = Stage::new("completion");
        let answer = self.ok(at, CHAT, Some(&body), done)?;
        at.rename("completion_validation");
        let mut accepted = contract::completion(&answer, &self.alias, &self.build, n)?;
        accepted["ready_ms"] = json!(ready.as_millis());
        accepted["request_ms"] = json!(sent.elapsed().as_millis());
        accepted["request_bytes"] = json!(body.to_string().len());
        gate(done)?;
        Ok((accepted, done))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejected_status_never_echoes_text() {
        let mut stage = Stage::new("completion");
        let err = header(b"HTTP/1.1 500 SECRET\r\nX-Private: SECRET", &mut stage).unwrap_err();
        let report = crate::diagnostic::failure(&err.context(stage));
        assert_eq!(report["http_status"], 500);
        assert_eq!(report["reason"], "unexpected HTTP status");
        assert!(!report.to_string().contains("SECRET"));
    }

    #[test]
    fn serialized_request_boundaries() {
        for (path, cap) in [
            (CHAT, contract::CHAT_LIMIT),
            (COUNT, contract::PREFLIGHT_LIMIT),
            ("/apply-template", contract::PREFLIGHT_LIMIT),
            ("/tokenize", contract::PREFLIGHT_LIMIT),
        ] {
            // Include the JSON quotes in the byte limit.
            let exact = Value::String("x".repeat(cap - 2));
            let over = Value::String("x".repeat(cap - 1));
            assert_eq!(request_body(path, Some(&exact)).unwrap().len(), cap);
            assert!(request_body(path, Some(&over)).is_err());
        }
    }

    #[test]
    fn dynamic_token_vector_is_bounded() {
        assert_eq!(check_ids(&json!({"tokens":[1,151935]}), &[]).unwrap(), 2);
        for bad in [
            json!({"tokens":[]}),
            json!({"tokens":[151936]}),
            json!({"tokens":[-1]}),
            json!({"tokens":[1],"extra":1}),
        ] {
            assert!(check_ids(&bad, &[]).is_err());
        }
        assert!(check_ids(&json!({"tokens":vec![1;3073]}), &[]).is_err());
        assert!(check_count(
            &json!({"object":"response.input_tokens","input_tokens":2}),
            2
        )
        .is_ok());
        assert!(check_count(
            &json!({"object":"response.input_tokens","input_tokens":3}),
            2
        )
        .is_err());
    }
    #[test]
    fn framing() {
        let header = |raw: &[u8]| super::header(raw, &mut Stage::new("test"));
        let h = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Type: application/json";
        assert_eq!(header(h.as_bytes()).unwrap(), (200, 2));
        for extra in [
            "\r\nContent-length: 2",
            "\r\nTransfer-Encoding: chunked",
            "\r\nContent-Encoding: gzip",
            "\r\nBad",
        ] {
            assert!(header(format!("{h}{extra}").as_bytes()).is_err());
        }
        assert!(header(h.replace("Length: 2", "Length: 2097153").as_bytes()).is_err());
    }
}
