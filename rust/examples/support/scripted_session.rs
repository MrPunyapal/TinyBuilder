//! Scripted-only session boundary. No real runtime, process, network or apply API.
use super::{sha, Edit, Plan, MAX_PLAN_BYTES};
use anyhow::{ensure, Context, Result};
use serde::de::{value::MapAccessDeserializer, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use tinybuilder::{multi_edit::{RoundOutcome, MAX_EDITS, MAX_EDIT_BYTES, MAX_FRAGMENT_BYTES,
    MAX_FILES, MAX_FILE_BYTES, MAX_STATE_BYTES, MAX_JSON_BYTES, MAX_REQUEST_BYTES,
    MAX_ROUNDS, ROUND_OUTPUT_TOKENS}, project::{Project, ReadResult}};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind { Plan, CuratedPlan, Single, Batch, Sequential }

#[derive(Clone, Copy)]
struct Limits {
    request_total: usize,
    response_total: usize,
    edit_total: usize,
    edit_bytes_total: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self { request_total: MAX_ROUNDS * MAX_REQUEST_BYTES,
            response_total: MAX_ROUNDS * MAX_JSON_BYTES,
            edit_total: MAX_EDITS, edit_bytes_total: MAX_EDIT_BYTES }
    }
}

#[derive(Default, Serialize)]
pub(super) struct Ledger {
    pub attempted_rounds: usize,
    pub budget_slots: usize,
    pub budgeted_request_bytes: usize,
    pub budgeted_output_tokens: usize,
    pub curated_slots: usize,
    pub response_envelope_bytes_observed: usize,
    pub response_content_bytes_observed: usize,
    pub admitted_response_bytes: usize,
    pub attempted_edits: usize,
    pub attempted_edit_bytes: usize,
    pub staged_edits: usize,
    pub staged_edit_bytes: usize,
    pub unparseable_edit_responses: usize,
    pub malformed_responses: usize,
    pub abstentions: usize,
    pub unsupported_abstentions: usize,
    pub callback_failures: usize,
    pub stale_before: usize,
    pub stale_after: usize,
    pub budget_rejections: usize,
    pub denied_steps: usize,
    pub request_sha256: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    #[serde(deserialize_with = "object_vec")]
    edits: Vec<Edit>,
}

// Serde's derived struct visitor also accepts positional JSON arrays. Keep the
// inner model protocol object-only at admission, matching multi_edit's parser.
fn object_only<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct ObjectVisitor<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
        type Value = T;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }
    deserializer.deserialize_map(ObjectVisitor(std::marker::PhantomData))
}

struct ObjectOnly<T>(T);
impl<'de, T: Deserialize<'de>> Deserialize<'de> for ObjectOnly<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        object_only(deserializer).map(Self)
    }
}

fn object_vec<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct ObjectVecVisitor<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVecVisitor<T> {
        type Value = Vec<T>;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a sequence of JSON objects")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Vec<T>, A::Error> {
            let mut values = Vec::new();
            while let Some(value) = sequence.next_element::<ObjectOnly<T>>()? {
                values.push(value.0);
            }
            Ok(values)
        }
    }
    deserializer.deserialize_seq(ObjectVecVisitor(std::marker::PhantomData))
}

fn parse_object<T: for<'de> Deserialize<'de>>(raw: &str) -> Result<T> {
    let mut deserializer = serde_json::Deserializer::from_str(raw);
    let value = object_only(&mut deserializer).map_err(anyhow::Error::from)?;
    deserializer.end().map_err(anyhow::Error::from)?;
    Ok(value)
}

pub(super) struct Session<'a> {
    project: &'a Project,
    evidence: &'a [ReadResult],
    arm: &'a str,
    limits: Limits,
    pub ledger: Ledger,
    closed: bool,
    // Do not equate a validated response with a staged edit.
    pending: Option<(usize, usize)>,
}
impl<'a> Session<'a> {
    pub fn new(project: &'a Project, evidence: &'a [ReadResult], arm: &'a str) -> Result<Self> {
        ensure!(matches!(arm, "single" | "batch" | "sequential" |
            "plan_sequential" | "curated_sequential"), "Unknown session arm");
        ensure!(!evidence.is_empty() && evidence.len() <= MAX_FILES &&
            evidence.iter().all(|r| !r.truncated && r.text.len() <= MAX_FILE_BYTES)
            && evidence.iter().map(|r| r.text.len()).sum::<usize>() <= MAX_STATE_BYTES,
            "Invalid complete session evidence");
        let s = Self { project, evidence, arm, limits: Limits::default(),
            ledger: Ledger::default(), closed: false, pending: None };
        s.fresh()?;
        Ok(s)
    }

    fn fresh(&self) -> Result<()> {
        for expected in self.evidence {
            let read = self.project.read(&expected.path)
                .context("Source snapshot changed or unavailable")?;
            ensure!(!read.truncated && read.path == expected.path && read.text == expected.text,
                "Source snapshot changed or is incomplete");
        }
        Ok(())
    }

    fn budget(&mut self, allowed: bool, label: &str) -> Result<()> {
        if !allowed {
            self.ledger.budget_rejections += 1;
            anyhow::bail!("{label} budget exceeded");
        }
        Ok(())
    }

    fn expected(&self, kind: Kind) -> bool {
        match (self.arm, self.ledger.budget_slots, kind) {
            ("single", 0, Kind::Single) | ("batch", 0, Kind::Batch)
            | ("sequential", _, Kind::Sequential)
            | ("plan_sequential", 0, Kind::Plan)
            | ("curated_sequential", 0, Kind::CuratedPlan) => true,
            ("plan_sequential" | "curated_sequential", n, Kind::Sequential) => n > 0,
            _ => false,
        }
    }

    /// Trusted scripted closures only. Curated planning reserves a slot, not
    /// a candidate callback. An already allocated Value is not a bounded
    /// transport: observed oversized bytes are recorded but not admitted.
    pub fn exchange(&mut self, request: Value, kind: Kind,
        complete: impl FnOnce(Value) -> Result<Value>) -> Result<Value> {
        let result = self.exchange_inner(request, kind, complete);
        if result.is_err() { self.closed = true; self.pending = None; }
        result
    }

    fn exchange_inner(&mut self, request: Value, kind: Kind,
        complete: impl FnOnce(Value) -> Result<Value>) -> Result<Value> {
        if self.closed || self.pending.is_some() || !self.expected(kind) {
            self.ledger.denied_steps += 1;
            anyhow::bail!("Session step denied");
        }
        self.budget(self.ledger.budget_slots < MAX_ROUNDS, "Session slot")?;
        let bytes = serde_json::to_vec(&request)?;
        self.budget(bytes.len() <= MAX_REQUEST_BYTES &&
            self.ledger.budgeted_request_bytes + bytes.len() <= self.limits.request_total,
            "Session request")?;
        self.budget(request["max_tokens"].as_u64() == Some(ROUND_OUTPUT_TOKENS as u64) &&
            self.ledger.budgeted_output_tokens + ROUND_OUTPUT_TOKENS <= MAX_ROUNDS * ROUND_OUTPUT_TOKENS,
            "Session requested output tokens")?;
        if let Err(error) = self.fresh() {
            self.ledger.stale_before += 1;
            return Err(error);
        }
        self.ledger.budget_slots += 1;
        self.ledger.budgeted_request_bytes += bytes.len();
        self.ledger.budgeted_output_tokens += ROUND_OUTPUT_TOKENS;
        self.ledger.request_sha256.push(sha(&bytes));
        if kind == Kind::CuratedPlan { self.ledger.curated_slots += 1; }
        else { self.ledger.attempted_rounds += 1; }

        let response = match complete(request) {
            Ok(message) => self.validate_response(message, kind),
            Err(error) => {
                self.ledger.callback_failures += 1;
                Err(error.context("Scripted callback failed"))
            }
        };
        // Account for the callback and returned bytes even if evidence became
        // stale, then reject before forwarding the response to the engine.
        if let Err(error) = self.fresh() {
            self.ledger.stale_after += 1;
            return Err(error);
        }
        if let Ok(ref message) = response {
            self.ledger.admitted_response_bytes += serde_json::to_vec(message)?.len();
        }
        response
    }

    fn malformed(&mut self, kind: Kind) -> anyhow::Error {
        self.ledger.malformed_responses += 1;
        if matches!(kind, Kind::Single | Kind::Batch | Kind::Sequential) {
            self.ledger.unparseable_edit_responses += 1;
        }
        anyhow::anyhow!(match kind {
            Kind::Single => "Invalid model patch proposal",
            Kind::Batch | Kind::Sequential => "Invalid multi-edit response",
            _ => "Invalid plan response",
        })
    }

    fn validate_response(&mut self, message: Value, kind: Kind) -> Result<Value> {
        let envelope = serde_json::to_vec(&message)?.len();
        self.ledger.response_envelope_bytes_observed += envelope;
        let raw = message["content"].as_str().unwrap_or("");
        self.ledger.response_content_bytes_observed += raw.len();
        self.budget(envelope <= MAX_JSON_BYTES && raw.len() <= MAX_JSON_BYTES &&
            self.ledger.response_envelope_bytes_observed <= self.limits.response_total,
            "Session response")?;
        if message["role"].as_str() != Some("assistant") || raw.trim().is_empty()
            || !message.get("tool_calls").is_none_or(|v| v.is_null() ||
                v.as_array().is_some_and(|a| a.is_empty()))
            || !message.get("function_call").is_none_or(Value::is_null) {
            return Err(self.malformed(kind));
        }
        if matches!(kind, Kind::Plan | Kind::CuratedPlan) {
            let plan: Plan = parse_object(raw).map_err(|_| self.malformed(kind))?;
            if plan.plan.trim().is_empty() || plan.plan.len() > MAX_PLAN_BYTES {
                return Err(self.malformed(kind));
            }
        } else {
            let edits = if kind == Kind::Single {
                // Keep the frozen unsupported single-abstention diagnostic.
                if raw == "{\"edits\":[]}" { Vec::new() }
                else { vec![parse_object::<Edit>(raw).map_err(|_| self.malformed(kind))?] }
            } else {
                parse_object::<Batch>(raw).map_err(|_| self.malformed(kind))?.edits
            };
            let n = edits.len();
            let edit_bytes = edits.iter().map(|e| e.old.len() + e.new.len()).sum::<usize>();
            self.ledger.attempted_edits += n;
            self.ledger.attempted_edit_bytes += edit_bytes;
            self.budget(self.ledger.attempted_edits <= self.limits.edit_total &&
                self.ledger.attempted_edit_bytes <= self.limits.edit_bytes_total &&
                edits.iter().all(|e| e.old.len() <= MAX_FRAGMENT_BYTES && e.new.len() <= MAX_FRAGMENT_BYTES),
                "Session edit")?;
            if kind == Kind::Sequential && n > 1 {
                self.ledger.denied_steps += 1;
                anyhow::bail!("Sequential arm permits one replacement per round");
            }
            if n == 0 {
                self.ledger.abstentions += 1;
                if kind == Kind::Single { self.ledger.unsupported_abstentions += 1; }
            }
            self.pending = Some((n, edit_bytes));
        }
        Ok(message)
    }

    pub fn finish_edit(&mut self, outcome: &Result<RoundOutcome>) -> Result<()> {
        let result = self.finish_edit_inner(outcome);
        if result.is_err() {
            self.closed = true;
            self.pending = None;
        }
        result
    }

    fn finish_edit_inner(&mut self, outcome: &Result<RoundOutcome>) -> Result<()> {
        let pending = self.pending.take();
        match outcome {
            Ok(RoundOutcome::Staged(preview)) => {
                let (n, bytes) = pending.context("Missing admitted response")?;
                ensure!(n > 0 && preview.edits == self.ledger.staged_edits + n,
                    "Staged edit accounting mismatch");
                self.ledger.staged_edits = preview.edits;
                self.ledger.staged_edit_bytes += bytes;
                if matches!(self.arm, "single" | "batch") { self.closed = true; }
            }
            Ok(RoundOutcome::Abstained) => {
                ensure!(pending == Some((0, 0)), "Abstention accounting mismatch");
                self.closed = true;
            }
            Err(_) => self.closed = true,
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use tinybuilder::multi_edit::VirtualWorkspace;

    fn fixture() -> (tempfile::TempDir, Project, Vec<ReadResult>, Vec<String>) {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"), "alpha\n").unwrap();
        fs::write(dir.path().join("b.txt"), "support\n").unwrap();
        let project = Project::new(dir.path()).unwrap();
        let paths = vec!["a.txt".to_owned(), "b.txt".to_owned()];
        let evidence = paths.iter().map(|p| project.read(p).unwrap()).collect();
        (dir, project, evidence, paths)
    }
    fn request() -> Value { json!({"max_tokens":ROUND_OUTPUT_TOKENS,"messages":[]}) }
    fn reply(raw: &str) -> Value { json!({"role":"assistant","content":raw}) }
    fn edit(old: &str, new: &str) -> String {
        json!({"edits":[{"path":"a.txt","old":old,"new":new}]}).to_string()
    }
    fn stage(s: &mut Session<'_>, w: &mut VirtualWorkspace<'_>, raw: &str) -> Result<()> {
        let result = w.propose_round("change value", |r| s.exchange(r, Kind::Sequential, |_| Ok(reply(raw))));
        s.finish_edit(&result)?;
        result.map(|_| ())
    }

    #[test]
    fn four_slots_are_cumulative_and_fifth_never_calls() {
        let (_d,p,e,paths)=fixture();
        let mut w=VirtualWorkspace::new(&p,&e,&paths).unwrap();
        let mut s=Session::new(&p,&e,"sequential").unwrap();
        for (a,b) in [("alpha","beta"),("beta","gamma"),("gamma","delta"),("delta","epsilon")] {
            stage(&mut s,&mut w,&edit(a,b)).unwrap();
        }
        assert!(s.exchange(request(),Kind::Sequential,|_| panic!("fifth callback")).is_err());
        assert_eq!(s.ledger.attempted_rounds,4);
        assert_eq!(s.ledger.staged_edits,4);
        assert_eq!(s.ledger.budgeted_output_tokens,4096);
        assert_eq!(s.ledger.budget_rejections,1);
        assert_eq!(w.virtual_source("a.txt").unwrap(),"epsilon\n");
    }
    #[test]
    fn planning_slot_and_curated_accounting() {
        let (_d,p,e,_)=fixture();
        let mut s=Session::new(&p,&e,"curated_sequential").unwrap();
        s.exchange(request(),Kind::CuratedPlan,|_| Ok(reply(r#"{"plan":"generic checklist"}"#))).unwrap();
        assert_eq!(s.ledger.budget_slots,1);
        assert_eq!(s.ledger.curated_slots,1);
        assert_eq!(s.ledger.attempted_rounds,0);
        assert!(s.exchange(request(),Kind::CuratedPlan,|_| panic!("second plan")).is_err());
    }
    #[test]
    fn malformed_or_abstained_session_cannot_retry() {
        let (_d,p,e,_)=fixture();
        let mut s=Session::new(&p,&e,"batch").unwrap();
        assert!(s.exchange(request(),Kind::Batch,|_| Ok(reply("{"))).is_err());
        assert_eq!(s.ledger.unparseable_edit_responses,1);
        assert_eq!(s.ledger.attempted_rounds,1);
        assert!(s.exchange(request(),Kind::Batch,|_| panic!("retry")).is_err());
        let mut s=Session::new(&p,&e,"single").unwrap();
        s.exchange(request(),Kind::Single,|_| Ok(reply(r#"{"edits":[]}"#))).unwrap();
        s.finish_edit(&Ok(RoundOutcome::Abstained)).unwrap();
        assert_eq!(s.ledger.unsupported_abstentions,1);
        assert_eq!(s.ledger.staged_edits,0);
        assert!(s.exchange(request(),Kind::Single,|_| panic!("retry")).is_err());
    }
    #[test]
    fn inner_protocol_requires_objects_at_every_struct_boundary() {
        for (arm, kind, raw) in [
            ("plan_sequential", Kind::Plan, r#"["a plan"]"#),
            ("single", Kind::Single, r#"["a.php","alpha","beta"]"#),
            ("batch", Kind::Batch, r#"{"edits":[["a.php","alpha","beta"]]}"#),
        ] {
            let (_d, p, e, _) = fixture();
            let mut s = Session::new(&p, &e, arm).unwrap();
            let result = s.exchange(request(), kind, |_| Ok(reply(raw)));
            assert!(result.is_err(), "accepted positional struct for {arm}: {raw}");
            assert_eq!(s.ledger.malformed_responses, 1);
            assert_eq!(s.ledger.admitted_response_bytes, 0);
            assert!(s.exchange(request(), kind, |_| panic!("malformed session retried")).is_err());
        }
    }
    #[test]
    fn accounting_invariant_failure_closes_session() {
        let (_d, p, e, _) = fixture();
        let mut s = Session::new(&p, &e, "sequential").unwrap();
        s.exchange(request(), Kind::Sequential, |_| Ok(reply(&edit("alpha", "beta"))))
            .unwrap();
        assert!(s.finish_edit(&Ok(RoundOutcome::Abstained)).is_err());
        assert!(s.exchange(request(), Kind::Sequential, |_| panic!("invariant failure retried")).is_err());
        assert_eq!(s.ledger.denied_steps, 1);
    }
    #[test]
    fn stale_support_after_failed_callback_and_before_next_session_call() {
        let (d,p,e,_)=fixture();
        let mut s=Session::new(&p,&e,"plan_sequential").unwrap();
        let r=s.exchange(request(),Kind::Plan,|_| {
            fs::write(d.path().join("b.txt"),"changed").unwrap();
            anyhow::bail!("scripted failure")
        });
        assert!(r.unwrap_err().to_string().contains("snapshot changed"));
        assert_eq!(s.ledger.callback_failures,1);
        assert_eq!(s.ledger.stale_after,1);
        fs::write(d.path().join("b.txt"),"support\n").unwrap();
        let mut s=Session::new(&p,&e,"batch").unwrap();
        fs::write(d.path().join("b.txt"),"changed").unwrap();
        assert!(s.exchange(request(),Kind::Batch,|_| panic!("stale before")).is_err());
        assert_eq!(s.ledger.stale_before,1);
        assert_eq!(s.ledger.attempted_rounds,0);
    }
    #[test]
    fn request_and_response_ceilings_charge_rejected_attempts() {
        let (_d,p,e,_)=fixture();
        let mut s=Session::new(&p,&e,"plan_sequential").unwrap();
        s.limits.request_total=serde_json::to_vec(&request()).unwrap().len();
        s.exchange(request(),Kind::Plan,|_| Ok(reply(r#"{"plan":"x"}"#))).unwrap();
        assert!(s.exchange(request(),Kind::Sequential,|_| panic!("cumulative request")).is_err());
        assert_eq!(s.ledger.attempted_rounds,1);
        let mut s=Session::new(&p,&e,"plan_sequential").unwrap();
        let plan=reply(r#"{"plan":"x"}"#);
        s.limits.response_total=serde_json::to_vec(&plan).unwrap().len();
        s.exchange(request(),Kind::Plan,|_| Ok(plan)).unwrap();
        assert!(s.exchange(request(),Kind::Sequential,|_| Ok(reply(r#"{"edits":[]}"#))).is_err());
        assert_eq!(s.ledger.attempted_rounds,2);
        assert!(s.ledger.response_envelope_bytes_observed > s.ledger.admitted_response_bytes);
        let mut s=Session::new(&p,&e,"batch").unwrap();
        assert!(s.exchange(request(),Kind::Batch,|_| Ok(reply(&"x".repeat(MAX_JSON_BYTES+1)))).is_err());
        assert_eq!(s.ledger.admitted_response_bytes,0);
        assert_eq!(s.ledger.budget_rejections,1);
    }
    #[test]
    fn cumulative_edit_bytes_and_count_stop_before_staging() {
        let (_d,p,e,paths)=fixture();
        for count_limit in [false,true] {
            let mut w=VirtualWorkspace::new(&p,&e,&paths).unwrap();
            let mut s=Session::new(&p,&e,"sequential").unwrap();
            if count_limit { s.limits.edit_total=1; }
            else { s.limits.edit_bytes_total=9; }
            stage(&mut s,&mut w,&edit("alpha","beta")).unwrap();
            assert!(stage(&mut s,&mut w,&edit("beta","gamma")).is_err());
            assert_eq!(s.ledger.attempted_edits,2);
            assert_eq!(s.ledger.staged_edits,1);
            assert_eq!(s.ledger.staged_edit_bytes,9);
            assert_eq!(w.virtual_source("a.txt").unwrap(),"beta\n");
        }
    }
    #[test]
    fn native_actions_and_multiedit_sequential_response_denied() {
        let (_d,p,e,_)=fixture();
        let mut s=Session::new(&p,&e,"batch").unwrap();
        let mut m=reply(r#"{"edits":[]}"#);
        m["function_call"]=json!({});
        assert!(s.exchange(request(),Kind::Batch,|_| Ok(m)).is_err());
        assert_eq!(s.ledger.malformed_responses,1);
        let mut s=Session::new(&p,&e,"sequential").unwrap();
        assert!(s.exchange(request(),Kind::Sequential,|_| Ok(reply(
            r#"{"edits":[{"path":"a.txt","old":"a","new":"b"},{"path":"a.txt","old":"b","new":"c"}]}"#))).is_err());
        assert_eq!(s.ledger.attempted_edits,2);
        assert_eq!(s.ledger.staged_edits,0);
    }
}
