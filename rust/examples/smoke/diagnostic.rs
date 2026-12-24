//! Only static labels, fixed-size digests and bounded numbers cross the reporting boundary.
use anyhow::Error;
use serde_json::{json, Value};

#[derive(Debug)]
pub struct Stage {
    name: &'static str,
    pub status: Option<u16>,
    pub phase: Option<&'static str>,
    pub template: Option<(usize, sha2::digest::Output<sha2::Sha256>)>,
    runtime_error: Option<&'static str>,
}

impl Stage {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            status: None,
            phase: None,
            runtime_error: None,
            template: None,
        }
    }

    pub fn rename(&mut self, name: &'static str) {
        self.name = name;
    }

    pub fn response(&mut self, value: &Value) {
        // Never retain the server's message, body or a user-supplied type.
        self.runtime_error = match value["error"]["type"].as_str() {
            Some("authentication_error") => Some("authentication_error"),
            Some("unavailable_error") => Some("unavailable_error"),
            Some("permission_error") => Some("permission_error"),
            Some("invalid_request_error") => Some("invalid_request_error"),
            Some("server_error") => Some("server_error"),
            Some(_) => Some("other"),
            None => None,
        };
    }
}

impl std::fmt::Display for Stage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

// Match only known internal errors. In particular, never format an OS error,
// nested anyhow chain, request, path, peer text or model answer into a report.
pub fn reason(err: &Error) -> &'static str {
    match err.downcast_ref::<&'static str>().copied() {
        Some(
            s @ ("cancelled"
            | "deadline"
            | "worker failed"
            | "measurement or memory stop"
            | "missing child"
            | "job members"
            | "job changed"
            | "job changed during sample"
            | "process unavailable"
            | "process identity changed"
            | "missing process sample"
            | "available memory missing"
            | "invalid pid"
            | "duplicate pid"
            | "cpu overflow"
            | "working set overflow"
            | "private overflow"
            | "TCP table size unavailable"
            | "TCP table unavailable"
            | "Malformed TCP table"
            | "listener changed"
            | "listener lost"
            | "invalid tuple"
            | "request limit"
            | "socket mode"
            | "connect"
            | "local address"
            | "peer address"
            | "send failed"
            | "receive failed"
            | "short write"
            | "header limit"
            | "invalid status"
            | "unexpected HTTP status"
            | "invalid header"
            | "ambiguous header"
            | "missing length"
            | "bad length"
            | "length limit"
            | "transfer encoding"
            | "content encoding"
            | "content type"
            | "Job assignment failed"
            | "Job creation failed"
            | "Job configuration failed"
            | "excess data"
            | "missing header"
            | "short body"
            | "invalid JSON"
            | "expected object"
            | "body limit"
            | "expected HTTP success"
            | "readiness response"
            | "auth bypass"
            | "context mismatch"
            | "slot mismatch"
            | "model alias"
            | "build fingerprint"
            | "template missing"
            | "template type"
            | "template empty"
            | "template digest"
            | "alias mismatch"
            | "rendered prompt"
            | "token ids"
            | "token count"
            | "prompt budget"
            | "completion fields"
            | "usage fields"
            | "timing fields"
            | "completion identity"
            | "completion fingerprint"
            | "unexpected choice"
            | "usage conflict"
            | "timing type"
            | "timing conflict"
            | "timing counts"
            | "missing duration"),
        ) => s,
        _ if err.is::<std::io::Error>() => "io",
        _ => "unclassified",
    }
}

/// Optional Laravel rejection detail. Only fixed categories, no peer values.
#[derive(Debug, serde::Serialize)]
pub(super) struct RejectedChoice {
    pub count: Option<u16>,
    pub shape: &'static str,
    pub finish: &'static str,
    pub content: &'static str,
}

impl std::fmt::Display for RejectedChoice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("choice diagnostics")
    }
}

pub fn failure(err: &Error) -> Value {
    let at = err.downcast_ref::<Stage>();
    let io = err.downcast_ref::<std::io::Error>();
    let mut detail = json!({
        "phase": at.and_then(|s| s.phase),
        "stage": at.map_or("supervisor", |s| s.name),
        "reason": reason(err),
        "http_status": at.and_then(|s| s.status),
        "runtime_error": at.and_then(|s| s.runtime_error),
        "os_code": io.and_then(|e| e.raw_os_error()),
    });
    if let Some(summary) = err.downcast_ref::<RejectedChoice>() {
        detail["choice"] = json!(summary);
    }
    if let Some((bytes, digest)) = at.and_then(|s| s.template.as_ref()) {
        detail["template_bytes"] = json!(bytes);
        detail["template_sha256"] = json!(format!("{digest:x}"));
    }
    detail
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;

    #[test]
    fn no_untrusted_strings() {
        let private = r"Bearer SECRET C:\private\model.gguf".repeat(4096);
        let mut at = Stage::new("completion");
        at.response(&json!({"error":{"type":private,"message":private}}));
        let detail = failure(&Error::msg(private).context(at));
        assert_eq!(detail["runtime_error"], "other");
        assert_eq!(detail["reason"], "unclassified");
        assert!(detail.to_string().len() <= 256);
        assert!(!detail.to_string().contains("SECRET"));
        let result: anyhow::Result<()> = Err(std::io::Error::from_raw_os_error(10061))
            .context("connect")
            .context(Stage::new("readiness"));
        let detail = failure(&result.unwrap_err());
        assert_eq!(detail["os_code"], 10061);
        assert_eq!(detail["reason"], "connect");
    }
}
