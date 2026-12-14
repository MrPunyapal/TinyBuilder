use crate::{
    contract::{self, decode},
    policy::gate,
};
use anyhow::{bail, ensure, Result};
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

fn header(raw: &[u8]) -> Result<(u16, usize)> {
    ensure!(raw.is_ascii() && raw.len() <= 32768, "header limit");
    let mut lines = std::str::from_utf8(raw)?.split("\r\n");
    let status = lines.next().unwrap_or("");
    let mut parts = status.splitn(3, ' ');
    ensure!(
        parts.next() == Some("HTTP/1.1") && status.bytes().all(|b| (32..127).contains(&b)),
        "invalid status"
    );
    let code = match parts.next() {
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
    let len = n.parse::<usize>()?;
    ensure!(
        (1..=contract::LIMIT).contains(&len)
            && !fields.contains_key("transfer-encoding")
            && fields
                .get("content-encoding")
                .is_none_or(|v| v.eq_ignore_ascii_case("identity"))
            && fields.get("content-type").is_some_and(|s| s
                .split(';')
                .next()
                .unwrap_or("")
                .trim()
                .eq_ignore_ascii_case("application/json")),
        "unsupported framing"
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
) -> Result<(u16, Value)> {
    s.set_nonblocking(true)?;
    let mut sent = 0;
    while sent < data.len() {
        gate(end)?;
        match s.write(&data[sent..]) {
            Ok(0) => bail!("short write"),
            Ok(n) => sent += n,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => pause(end)?,
            Err(_) => bail!("send failed"),
        }
    }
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
                        let (code, n) = header(&wire[..pos])?;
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
            Err(_) => bail!("receive failed"),
        }
    }
    let (code, offset, n) = framing.ok_or_else(|| anyhow::anyhow!("missing header"))?;
    ensure!(wire.len() == offset + n, "short body");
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
    Ok((code, value))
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
        path: &str,
        key: Option<&str>,
        payload: Option<&Value>,
        end: Instant,
    ) -> Result<(u16, Value)> {
        gate(end)?;
        ensure!(self.owned()?, "listener changed");
        let s = TcpStream::connect_timeout(
            &([127, 0, 0, 1], self.port).into(),
            gate(end)?.min(Duration::from_secs(2)),
        )?;
        let client = s.local_addr()?;
        ensure!(
            client.ip().is_loopback()
                && client.port() != self.port
                && s.peer_addr()? == ([127, 0, 0, 1], self.port).into(),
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
        let method = if payload.is_some() { "POST" } else { "GET" };
        let body = payload.map(Value::to_string).unwrap_or_default();
        ensure!(
            body.len() <= if path == CHAT { 256 } else { 4096 },
            "request limit"
        );
        let auth = key
            .map(|k| format!("Authorization: Bearer {k}\r\n"))
            .unwrap_or_default();
        let raw=format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n{auth}Content-Type: application/json\r\nAccept-Encoding: identity\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",self.port,body.len());
        let scenario = if path == CHAT {
            self.rehearsal.as_deref()
        } else {
            None
        };
        let result = exchange(s, raw.as_bytes(), end, scenario)?;
        ensure!(self.owned()?, "listener lost");
        gate(end)?;
        Ok(result)
    }
    fn ok(&self, path: &str, body: Option<&Value>, end: Instant) -> Result<Value> {
        let (code, v) = self.call(path, Some(&self.key), body, end)?;
        ensure!(code == 200, "expected HTTP success");
        Ok(v)
    }
    // Consumed once. The only retry loop is public readiness.
    pub fn run(self) -> Result<(Value, Instant)> {
        let startup = self.end.min(self.start + Duration::from_secs(180));
        loop {
            gate(startup)?;
            if self.owned()? {
                match self.call("/health", None, None, startup)? {
                    (200, v) if v["status"] == "ok" => break,
                    (503, _) => (),
                    _ => bail!("readiness response"),
                }
            }
            pause(startup)?;
        }
        for key in [None, Some("invalid-session")] {
            ensure!(
                self.call("/props", key, None, startup)?.0 == 401,
                "auth bypass"
            );
        }
        let p = self.ok("/props", None, startup)?;
        ensure!(
            p["default_generation_settings"]["n_ctx"].as_u64() == Some(contract::CONTEXT)
                && p["total_slots"] == 1
                && p["model_alias"] == self.alias
                && p["build_info"] == self.build
                && p["chat_template"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty() && hash(s) == self.template_sha),
            "properties mismatch"
        );
        let m = self.ok("/v1/models", None, startup)?;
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
        let prompt = self.ok("/apply-template", Some(&body), tokens)?;
        ensure!(
            prompt.as_object().unwrap().len() == 1
                && prompt["prompt"]
                    .as_str()
                    .is_some_and(|s| !s.is_empty() && hash(s) == self.prompt_sha),
            "rendered prompt"
        );
        let ids = self.ok(
            "/tokenize",
            Some(&json!({"content":prompt["prompt"],"add_special":true,"parse_special":true})),
            tokens,
        )?;
        let n = self.tokens.len() as u64;
        contract::reserve(n)?;
        ensure!(ids == json!({"tokens":self.tokens}), "token ids");
        let count = self.ok(COUNT, Some(&body), tokens)?;
        ensure!(
            count == json!({"object":"response.input_tokens","input_tokens":n}),
            "token count"
        );
        gate(tokens)?;
        let sent = Instant::now();
        let completion = if self.rehearsal.as_deref() == Some("timeout") {
            Duration::from_millis(400)
        } else {
            Duration::from_secs(120)
        };
        let done = self.end.min(sent + completion);
        let answer = self.ok(CHAT, Some(&body), done)?;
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
    fn framing() {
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
