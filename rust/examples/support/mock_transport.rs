//! Mock framing/preflight only. No process, socket, real tokenizer or execution API.
//! One bounded length-prefixed response followed by EOF; not a llama.cpp protocol.
use serde::{Deserialize, Deserializer, Serialize};
use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
use serde_json::{json, Value};
use std::{fmt, io::{self, Write}};
use tinybuilder::multi_edit::{MAX_JSON_BYTES, MAX_REQUEST_BYTES, MAX_ROUNDS, ROUND_OUTPUT_TOKENS};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Fault {
    Closed, SlotBudget, RequestBudget, RequestSchema, EstimateUnavailable,
    ContextBudget, OutputBudget, Timeout, Cancelled, Truncated, ResponseBudget,
    Trailing, Encoding, ResponseSchema, Identity, Allocation, CallbackInfrastructure,
}
impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "mock transport: {self:?}") }
}
impl std::error::Error for Fault {}
type Checked<T> = Result<T, Fault>;

#[derive(Clone, Copy)]
struct Limits {
    slots: usize,
    request_each: usize,
    request_total: usize,
    response_each: usize,
    response_wire_total: usize,
    context_units: u64,
    output_each: u64,
    output_total: u64,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            slots: MAX_ROUNDS,
            request_each: MAX_REQUEST_BYTES,
            request_total: MAX_ROUNDS * MAX_REQUEST_BYTES,
            response_each: MAX_JSON_BYTES,
            // Header bytes are charged separately from the bounded payload.
            response_wire_total: MAX_ROUNDS * (MAX_JSON_BYTES + 4),
            context_units: 4096,
            output_each: ROUND_OUTPUT_TOKENS as u64,
            output_total: (MAX_ROUNDS * ROUND_OUTPUT_TOKENS) as u64,
        }
    }
}

/// A future real tokenizer must count the actual rendered template, special
/// tokens, schema overhead and generated tokens. This mock-only interface
/// cannot claim that its units are real tokens or that a model fits.
pub(super) trait MockTokenizer {
    fn prompt_units(&self, serialized_request: &[u8]) -> Checked<u64>;
    fn output_units(&self, decoded_content: &str) -> Checked<u64>;
}
/// Fixed test-double values deliberately independent of content. They test
/// accounting/denial, not model feasibility (including oversized edit fixtures).
pub(super) struct FixedMock;
impl MockTokenizer for FixedMock {
    fn prompt_units(&self, _: &[u8]) -> Checked<u64> { Ok(512) }
    fn output_units(&self, _: &str) -> Checked<u64> { Ok(32) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum FailureStage {
    Preflight, Callback, IncompleteFrame, InvalidResponse, OutputValidation,
}

#[derive(Default, Serialize)]
pub(super) struct Ledger {
    pub slots: usize,
    pub transport_submissions: usize,
    pub curated_slots: usize,
    pub request_bytes: usize,
    pub requested_output_units: u64,
    pub mock_prompt_units: u64,
    pub mock_output_units_observed: u64,
    pub response_wire_bytes_read: usize,
    pub admitted_frames: usize,
    pub faults: Vec<Fault>,
    pub failure_stage: Option<FailureStage>,
}

struct CappedWriter { bytes: Vec<u8>, cap: usize }
impl Write for CappedWriter {
    fn write(&mut self, chunk: &[u8]) -> io::Result<usize> {
        if chunk.len() > self.cap.saturating_sub(self.bytes.len()) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "request ceiling"));
        }
        self.bytes.extend_from_slice(chunk);
        Ok(chunk.len())
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

// Deserialize directly from the original JSON map. Derived struct visitors
// otherwise accept positional sequences. Passing MapAccess through preserves
// duplicate-key detection by the derived deny_unknown_fields visitors.
fn object_only<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where D: Deserializer<'de>, T: Deserialize<'de> {
    struct ObjectVisitor<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
        type Value = T;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }
    deserializer.deserialize_map(ObjectVisitor(std::marker::PhantomData))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Message { role: String, content: String }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Response {
    version: u32, id: u32, finish: String,
    #[serde(deserialize_with = "object_only")]
    message: Message,
}

// Concrete in-memory source only. A fixture can split reads at arbitrary byte
// offsets, including within UTF-8, and inject a cancellation/timeout before
// any next byte or EOF. No threads, sleeps or real wall-clock promises.
pub(super) struct MockFrame {
    bytes: Vec<u8>,
    offset: usize,
    chunk: usize,
    interrupt: Option<(usize, Fault)>,
}
impl MockFrame {
    fn raw(bytes: Vec<u8>) -> Self {
        Self { bytes, offset: 0, chunk: 17, interrupt: None }
    }
    fn payload(payload: &[u8]) -> Self {
        let mut bytes = u32::try_from(payload.len()).expect("trusted fixture length").to_be_bytes().to_vec();
        bytes.extend_from_slice(payload);
        Self::raw(bytes)
    }
    pub fn reply(id: u32, message: Value) -> Self {
        Self::payload(&serde_json::to_vec(&json!({
            "version":1,"id":id,"finish":"stop","message":message
        })).expect("trusted fixture serialization"))
    }
    fn read(&mut self, dst: &mut [u8]) -> Checked<usize> {
        if let Some((at, fault)) = self.interrupt {
            if self.offset >= at { return Err(fault); }
        }
        let until_fault = self.interrupt.map_or(usize::MAX, |(at,_)| at-self.offset);
        let n = dst.len().min(self.chunk).min(self.bytes.len()-self.offset).min(until_fault);
        dst[..n].copy_from_slice(&self.bytes[self.offset..self.offset+n]);
        self.offset += n;
        Ok(n)
    }
}

fn read_exact(frame: &mut MockFrame, dst: &mut [u8], ledger: &mut Ledger) -> Checked<()> {
    let mut offset = 0;
    while offset < dst.len() {
        let n = frame.read(&mut dst[offset..])?;
        if n == 0 { return Err(Fault::Truncated); }
        ledger.response_wire_bytes_read += n;
        offset += n;
    }
    Ok(())
}

fn decode(frame: &mut MockFrame, id: u32, limits: Limits, ledger: &mut Ledger) -> Checked<String> {
    // Check cumulative budget even before the four-byte header read.
    if limits.response_wire_total.saturating_sub(ledger.response_wire_bytes_read) < 4 {
        return Err(Fault::ResponseBudget);
    }
    let mut header = [0u8; 4];
    read_exact(frame, &mut header, ledger)?;
    let n = u32::from_be_bytes(header) as usize;
    if n == 0 { return Err(Fault::ResponseSchema); }
    if n > limits.response_each || n > limits.response_wire_total.saturating_sub(ledger.response_wire_bytes_read) {
        return Err(Fault::ResponseBudget);
    }
    // Untrusted declared length cannot cause an unbounded allocation. A
    // bounded frame may still truncate; retain observed bytes, not claimed size.
    let mut body = Vec::new();
    body.try_reserve_exact(n).map_err(|_| Fault::Allocation)?;
    body.resize(n, 0);
    read_exact(frame, &mut body, ledger)?;
    // Exactly one response and EOF. One sentinel byte is permitted only to
    // detect an invalid trailing frame; it is observed, never admitted.
    let mut sentinel = [0u8;1];
    let extra = frame.read(&mut sentinel)?;
    ledger.response_wire_bytes_read += extra;
    if extra != 0 { return Err(Fault::Trailing); }
    let utf8 = std::str::from_utf8(&body).map_err(|_| Fault::Encoding)?;
    let mut deserializer = serde_json::Deserializer::from_str(utf8);
    let response: Response = object_only(&mut deserializer).map_err(|_| Fault::ResponseSchema)?;
    deserializer.end().map_err(|_| Fault::ResponseSchema)?;
    if response.version != 1 || response.id != id { return Err(Fault::Identity); }
    if response.finish != "stop" || response.message.role != "assistant" ||
        response.message.content.trim().is_empty() { return Err(Fault::ResponseSchema); }
    Ok(response.message.content)
}

pub(super) struct Boundary<T> {
    tokenizer: T,
    limits: Limits,
    pub ledger: Ledger,
    closed: bool,
}
impl<T: MockTokenizer> Boundary<T> {
    pub fn new(tokenizer: T) -> Self {
        Self { tokenizer, limits: Limits::default(), ledger: Ledger::default(), closed: false }
    }

    /// Call only inside the existing #31 Session callback. The latter still
    /// owns source freshness, protocol/edits, pending stage and abstention.
    /// A preflight failure does not submit a fixture; its enclosing callback
    /// attempt may still count in the session ledger. No retry or refund.
    pub fn exchange(&mut self, request: &Value, curated: bool,
        scripted: impl FnOnce(u32, &[u8]) -> anyhow::Result<MockFrame>) -> anyhow::Result<Value> {
        // A closed session cannot allocate additional fault-log entries or
        // invoke a fixture, even if its trusted caller repeatedly retries.
        if self.closed { return Err(Fault::Closed.into()); }
        let mut phase = FailureStage::Preflight;
        let result = self.exchange_inner(request, curated, scripted, &mut phase);
        if let Err(fault) = result {
            self.closed = true;
            // One terminal category only. No unbounded strings or retry log.
            self.ledger.faults.push(fault);
            self.ledger.failure_stage = Some(phase);
            return Err(fault.into());
        }
        result.map_err(Into::into)
    }

    fn exchange_inner(&mut self, request: &Value, curated: bool,
        scripted: impl FnOnce(u32, &[u8]) -> anyhow::Result<MockFrame>,
        phase: &mut FailureStage) -> Checked<Value> {
        if self.ledger.slots >= self.limits.slots { return Err(Fault::SlotBudget); }
        let requested = request["max_tokens"].as_u64().ok_or(Fault::RequestSchema)?;
        if requested == 0 || requested > self.limits.output_each ||
            requested > self.limits.output_total.saturating_sub(self.ledger.requested_output_units) {
            return Err(Fault::OutputBudget);
        }
        // Request is a caller-built Value, not untrusted raw JSON. Do not
        // create a second unbounded serialized copy at this boundary.
        let cap = self.limits.request_each.min(self.limits.request_total.saturating_sub(self.ledger.request_bytes));
        let mut writer = CappedWriter { bytes: Vec::new(), cap };
        serde_json::to_writer(&mut writer, request).map_err(|_| Fault::RequestBudget)?;
        let prompt = self.tokenizer.prompt_units(&writer.bytes)?;
        if prompt == 0 || prompt.checked_add(requested).is_none_or(|n| n > self.limits.context_units) {
            return Err(Fault::ContextBudget);
        }
        self.ledger.slots += 1;
        self.ledger.request_bytes += writer.bytes.len();
        self.ledger.requested_output_units += requested;
        self.ledger.mock_prompt_units = self.ledger.mock_prompt_units.checked_add(prompt).ok_or(Fault::ContextBudget)?;
        if curated { self.ledger.curated_slots += 1; }
        else { self.ledger.transport_submissions += 1; }
        let id = self.ledger.slots as u32;
        *phase = FailureStage::Callback;
        let mut frame = scripted(id, &writer.bytes)
            .map_err(|error| error.downcast::<Fault>().unwrap_or(Fault::CallbackInfrastructure))?;
        *phase = FailureStage::InvalidResponse;
        let content = decode(&mut frame, id, self.limits, &mut self.ledger).map_err(|fault| {
            if matches!(fault, Fault::Timeout | Fault::Cancelled | Fault::Truncated) {
                *phase = FailureStage::IncompleteFrame;
            }
            fault
        })?;
        *phase = FailureStage::OutputValidation;
        let output = self.tokenizer.output_units(&content)?;
        self.ledger.mock_output_units_observed = self.ledger.mock_output_units_observed.checked_add(output).ok_or(Fault::OutputBudget)?;
        if output == 0 || output > requested ||
            self.ledger.mock_output_units_observed > self.limits.output_total {
            return Err(Fault::OutputBudget);
        }
        self.ledger.admitted_frames += 1;
        Ok(json!({"role":"assistant","content":content}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scripted_session::{Kind, Session};
    use std::fs;
    use tinybuilder::{multi_edit::VirtualWorkspace, project::Project};

    fn req() -> Value { json!({"max_tokens":ROUND_OUTPUT_TOKENS,"messages":[]}) }
    fn msg(content: &str) -> Value { json!({"role":"assistant","content":content}) }
    fn ok(id: u32, _: &[u8]) -> anyhow::Result<MockFrame> { Ok(MockFrame::reply(id,msg(r#"{"edits":[]}"#))) }
    fn fault(err: anyhow::Error, want: Fault) { assert_eq!(err.downcast_ref::<Fault>(),Some(&want)); }
    fn rejected(frame: MockFrame, want: Fault, observed: usize) {
        let mut b=Boundary::new(FixedMock);
        fault(b.exchange(&req(),false,|_,_| Ok(frame)).unwrap_err(),want);
        assert_eq!(b.ledger.response_wire_bytes_read,observed);
        assert_eq!(b.ledger.admitted_frames,0);
        assert_eq!(b.ledger.transport_submissions,1);
        assert_eq!(b.ledger.requested_output_units,1024);
        assert_eq!(b.ledger.mock_prompt_units,512);
        assert_eq!(b.ledger.mock_output_units_observed,0);
        let phase = if matches!(want, Fault::Timeout | Fault::Cancelled | Fault::Truncated) {
            FailureStage::IncompleteFrame
        } else { FailureStage::InvalidResponse };
        assert_eq!(b.ledger.failure_stage,Some(phase));
        for _ in 0..100 {
            fault(b.exchange(&req(),false,|_,_| panic!("retry")).unwrap_err(),Fault::Closed);
        }
        assert_eq!(b.ledger.faults,vec![want]);
        assert_eq!(b.ledger.transport_submissions,1);
        assert_eq!(b.ledger.slots,1);
    }
    #[test]
    fn split_header_and_utf8_content_preserved() {
        let mut b=Boundary::new(FixedMock);
        let v=b.exchange(&req(),false,|id,bytes| {
            assert_eq!(bytes,serde_json::to_vec(&req()).unwrap());
            let mut f=MockFrame::reply(id,msg("α😀\r\n"));
            f.chunk=1;
            Ok(f)
        }).unwrap();
        assert_eq!(v,msg("α😀\r\n"));
        assert_eq!(b.ledger.admitted_frames,1);
        assert_eq!(b.ledger.mock_prompt_units,512);
        assert_eq!(b.ledger.mock_output_units_observed,32);
        assert_eq!(b.ledger.response_wire_bytes_read,MockFrame::reply(1,msg("α😀\r\n")).bytes.len());
        assert_eq!(b.ledger.failure_stage,None);
    }
    #[test]
    fn oversized_header_rejected_without_reading_body() {
        let mut bytes=u32::MAX.to_be_bytes().to_vec();
        bytes.extend_from_slice(b"unread");
        rejected(MockFrame::raw(bytes),Fault::ResponseBudget,4);
        rejected(MockFrame::raw(0u32.to_be_bytes().to_vec()),Fault::ResponseSchema,4);
        rejected(MockFrame::raw(((MAX_JSON_BYTES+1) as u32).to_be_bytes().to_vec()),Fault::ResponseBudget,4);
    }
    #[test]
    fn truncated_header_and_body_never_admitted() {
        rejected(MockFrame::raw(vec![0,0,0]),Fault::Truncated,3);
        let mut f=MockFrame::reply(1,msg("abc"));
        f.bytes.pop();
        let n=f.bytes.len();
        rejected(f,Fault::Truncated,n);
    }
    #[test]
    fn malformed_encoding_schema_identity_finish_and_trailing() {
        let cases: Vec<(&[u8],Fault)> = vec![
            (b"\xff",Fault::Encoding),
            (b"{",Fault::ResponseSchema),
            (br#"{"version":1,"id":1,"finish":"stop","message":{"role":"assistant","content":"x","tool_calls":[]}}"#,Fault::ResponseSchema),
            (br#"{"version":1,"id":1,"id":1,"finish":"stop","message":{"role":"assistant","content":"x"}}"#,Fault::ResponseSchema),
            (br#"{"version":1,"id":1,"finish":"stop","message":{"role":"user","content":"x"}}"#,Fault::ResponseSchema),
            (br#"{"version":1,"id":1,"finish":"length","message":{"role":"assistant","content":"x"}}"#,Fault::ResponseSchema),
            (br#"{"version":1,"id":2,"finish":"stop","message":{"role":"assistant","content":"x"}}"#,Fault::Identity),
            (br#"{"version":2,"id":1,"finish":"stop","message":{"role":"assistant","content":"x"}}"#,Fault::Identity),
        ];
        for (payload,want) in cases { rejected(MockFrame::payload(payload),want,payload.len()+4); }
        let mut f=MockFrame::reply(1,msg("abc"));
        f.bytes.push(0);
        let n=f.bytes.len();
        rejected(f,Fault::Trailing,n);
    }
    #[test]
    fn legacy_struct_shapes_reproduce_and_strict_decoder_rejects() {
        // Reproduce the exact old derive pattern without touching frozen
        // branches. Legacy parsing accepted arrays and unit enum objects.
        #[allow(dead_code)]
        #[derive(Deserialize)]
        #[serde(rename_all="snake_case")]
        enum LegacyRole { Assistant }
        #[allow(dead_code)]
        #[derive(Deserialize)]
        #[serde(rename_all="snake_case")]
        enum LegacyFinish { Stop }
        #[allow(dead_code)]
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct LegacyMessage { role: LegacyRole, content: String }
        #[allow(dead_code)]
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct LegacyResponse { version: u32, id: u32, finish: LegacyFinish, message: LegacyMessage }
        let legacy: &[&[u8]] = &[
            br#"[1,1,"stop",{"role":"assistant","content":"x"}]"#,
            br#"{"version":1,"id":1,"finish":"stop","message":["assistant","x"]}"#,
            br#"[1,1,"stop",["assistant","x"]]"#,
            br#"{"version":1,"id":1,"finish":{"stop":null},"message":{"role":"assistant","content":"x"}}"#,
            br#"{"version":1,"id":1,"finish":"stop","message":{"role":{"assistant":null},"content":"x"}}"#,
        ];
        for payload in legacy {
            assert!(serde_json::from_slice::<LegacyResponse>(payload).is_ok(), "legacy reproduction");
            rejected(MockFrame::payload(payload),Fault::ResponseSchema,payload.len()+4);
        }
        let invalid: &[&[u8]] = &[
            br#"{"version":1,"id":1,"finish":"stop","message":{"role":"assistant","role":"assistant","content":"x"}}"#,
            br#"{"version":1,"id":1,"finish":"stop","message":{"role":"assistant","content":"x","content":"y"}}"#,
            br#"{"version":1,"id":1,"finish":0,"message":{"role":"assistant","content":"x"}}"#,
            br#"{"version":1,"id":1,"finish":"stop","message":{"role":["assistant"],"content":"x"}}"#,
            br#"{"version":1,"id":1,"finish":"STOP","message":{"role":"assistant","content":"x"}}"#,
            br#"{"version":1,"id":1,"finish":"stop","message":{"role":"assistant","content":"x"}} {}"#,
        ];
        for payload in invalid {
            rejected(MockFrame::payload(payload),Fault::ResponseSchema,payload.len()+4);
        }
    }

    #[test]
    fn stage_attribution_and_accounting_for_ordinary_callback_errors() {
        let mut b=Boundary::new(FixedMock);
        fault(b.exchange(&json!({}),false,|_,_| panic!("preflight")).unwrap_err(),Fault::RequestSchema);
        assert_eq!(b.ledger.failure_stage,Some(FailureStage::Preflight));
        assert_eq!(b.ledger.slots,0);
        assert_eq!(b.ledger.transport_submissions,0);
        assert_eq!(b.ledger.mock_prompt_units,0);
        let mut b=Boundary::new(FixedMock);
        fault(b.exchange(&req(),false,|_,_| anyhow::bail!("fixture infrastructure failed"))
            .unwrap_err(),Fault::CallbackInfrastructure);
        assert_eq!(b.ledger.failure_stage,Some(FailureStage::Callback));
        assert_eq!(b.ledger.faults,vec![Fault::CallbackInfrastructure]);
        assert_eq!(b.ledger.transport_submissions,1);
        assert_eq!(b.ledger.slots,1);
        assert_eq!(b.ledger.request_bytes,serde_json::to_vec(&req()).unwrap().len());
        assert_eq!(b.ledger.requested_output_units,1024);
        assert_eq!(b.ledger.mock_prompt_units,512);
        assert_eq!(b.ledger.mock_output_units_observed,0);
        assert_eq!(b.ledger.response_wire_bytes_read,0);
        assert_eq!(b.ledger.admitted_frames,0);
        for _ in 0..100 {
            fault(b.exchange(&req(),false,|_,_| panic!("retry")).unwrap_err(),Fault::Closed);
        }
        assert_eq!(b.ledger.faults,vec![Fault::CallbackInfrastructure]);
        assert_eq!(b.ledger.failure_stage,Some(FailureStage::Callback));
        rejected(MockFrame::raw(vec![0,0]),Fault::Truncated,2);
        rejected(MockFrame::payload(b"{"),Fault::ResponseSchema,5);
        let mut b=Boundary::new(FixedMock);
        b.exchange(&req(),false,ok).unwrap();
        assert_eq!(b.ledger.admitted_frames,1);
        assert_eq!(b.ledger.failure_stage,None);
        assert_eq!(b.ledger.mock_output_units_observed,32);
        assert_eq!(b.ledger.response_wire_bytes_read,MockFrame::reply(1,msg(r#"{"edits":[]}"#)).bytes.len());
    }

    #[test]
    fn framed_limit_is_conservative_relative_to_session_envelope() {
        let dir=tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"),"alpha\n").unwrap();
        let p=Project::new(dir.path()).unwrap();
        let evidence=vec![p.read("a.txt").unwrap()];
        // Padding is part of the decoded inner JSON text; the batch remains
        // a valid abstention. Compare the unchanged #31 Session directly.
        let small=r#"{"edits":[]}"#;
        let base_len=MockFrame::reply(1,msg(small)).bytes.len()-4;
        for size in [MAX_JSON_BYTES-1,MAX_JSON_BYTES,MAX_JSON_BYTES+1] {
            let content=format!("{small}{}", " ".repeat(size-base_len));
            let message=msg(&content);
            let envelope=serde_json::to_vec(&message).unwrap().len();
            let frame=MockFrame::reply(1,message.clone());
            assert_eq!(frame.bytes.len(),size+4);
            assert!(envelope <= MAX_JSON_BYTES);
            let mut direct=Session::new(&p,&evidence,"batch").unwrap();
            direct.exchange(req(),Kind::Batch,|_| Ok(message.clone())).unwrap();
            direct.finish_edit(&Ok(tinybuilder::multi_edit::RoundOutcome::Abstained)).unwrap();
            assert_eq!(direct.ledger.admitted_response_bytes,envelope);
            let mut s=Session::new(&p,&evidence,"batch").unwrap();
            let mut b=Boundary::new(FixedMock);
            let outcome=s.exchange(req(),Kind::Batch,|r|b.exchange(&r,false,|_,_|Ok(frame)));
            if size <= MAX_JSON_BYTES {
                assert_eq!(outcome.unwrap(),message);
                s.finish_edit(&Ok(tinybuilder::multi_edit::RoundOutcome::Abstained)).unwrap();
                assert_eq!(b.ledger.response_wire_bytes_read,size+4);
                assert_eq!(b.ledger.mock_output_units_observed,32);
                assert_eq!(s.ledger.admitted_response_bytes,envelope);
            } else {
                fault(outcome.unwrap_err(),Fault::ResponseBudget);
                assert_eq!(b.ledger.response_wire_bytes_read,4);
                assert_eq!(b.ledger.mock_output_units_observed,0);
                assert_eq!(s.ledger.admitted_response_bytes,0);
                assert_eq!(s.ledger.callback_failures,1);
            }
        }
    }

    #[test]
    fn timeout_cancel_before_header_mid_body_and_eof() {
        for which in [Fault::Timeout,Fault::Cancelled] {
            let total=MockFrame::reply(1,msg("abc")).bytes.len();
            for at in [0,2,5,total] {
                let mut f=MockFrame::reply(1,msg("abc"));
                f.interrupt=Some((at,which));
                rejected(f,which,at);
            }
        }
    }
    struct Units { prompt: Checked<u64>, output: Checked<u64> }
    impl MockTokenizer for Units {
        fn prompt_units(&self,_:&[u8])->Checked<u64>{self.prompt}
        fn output_units(&self,_:&str)->Checked<u64>{self.output}
    }
    #[test]
    fn context_exact_fit_overflow_unknown_and_output_overrun() {
        let mut b=Boundary::new(Units{prompt:Ok(3072),output:Ok(1024)});
        b.exchange(&req(),false,ok).unwrap();
        for prompt in [Ok(3073),Ok(u64::MAX),Ok(0),Err(Fault::EstimateUnavailable)] {
            let mut b=Boundary::new(Units{prompt,output:Ok(1)});
            let expected=prompt.err().unwrap_or(Fault::ContextBudget);
            fault(b.exchange(&req(),false,|_,_| panic!("preflight must deny")).unwrap_err(),expected);
            assert_eq!(b.ledger.slots,0);
            assert_eq!(b.ledger.failure_stage,Some(FailureStage::Preflight));
            assert_eq!(b.ledger.response_wire_bytes_read,0);
        }
        for output in [Ok(1025),Ok(0),Err(Fault::EstimateUnavailable)] {
            let mut b=Boundary::new(Units{prompt:Ok(1),output});
            let expected=output.err().unwrap_or(Fault::OutputBudget);
            fault(b.exchange(&req(),false,ok).unwrap_err(),expected);
            assert_eq!(b.ledger.admitted_frames,0);
            assert_eq!(b.ledger.transport_submissions,1);
            assert_eq!(b.ledger.failure_stage,Some(FailureStage::OutputValidation));
            assert_eq!(b.ledger.mock_prompt_units,1);
            assert_eq!(b.ledger.mock_output_units_observed,output.unwrap_or(0));
            assert_eq!(b.ledger.response_wire_bytes_read,MockFrame::reply(1,msg(r#"{"edits":[]}"#)).bytes.len());
        }
    }
    #[test]
    fn request_and_cumulative_output_response_budgets() {
        let mut b=Boundary::new(FixedMock);
        let mut r=req(); r["extra"]=json!("x".repeat(MAX_REQUEST_BYTES));
        fault(b.exchange(&r,false,|_,_| panic!("request too big")).unwrap_err(),Fault::RequestBudget);
        assert_eq!(b.ledger.slots,0);
        let mut b=Boundary::new(FixedMock);
        b.limits.request_total=serde_json::to_vec(&req()).unwrap().len();
        b.exchange(&req(),false,ok).unwrap();
        fault(b.exchange(&req(),false,|_,_| panic!("aggregate request")).unwrap_err(),Fault::RequestBudget);
        let mut b=Boundary::new(FixedMock);
        b.limits.output_total=1024;
        b.exchange(&req(),true,ok).unwrap();
        fault(b.exchange(&req(),false,|_,_| panic!("aggregate output")).unwrap_err(),Fault::OutputBudget);
        assert_eq!(b.ledger.curated_slots,1);
        assert_eq!(b.ledger.transport_submissions,0);
        let mut b=Boundary::new(FixedMock);
        b.limits.response_wire_total=MockFrame::reply(1,msg(r#"{"edits":[]}"#)).bytes.len()+4;
        b.exchange(&req(),false,ok).unwrap();
        let before=b.ledger.response_wire_bytes_read;
        fault(b.exchange(&req(),false,ok).unwrap_err(),Fault::ResponseBudget);
        assert_eq!(b.ledger.response_wire_bytes_read,before+4);
    }
    #[test]
    fn four_slots_and_curated_reservation_deny_fifth() {
        let mut b=Boundary::new(FixedMock);
        for i in 0..4 { b.exchange(&req(),i==0,ok).unwrap(); }
        fault(b.exchange(&req(),false,|_,_| panic!("fifth")).unwrap_err(),Fault::SlotBudget);
        assert_eq!(b.ledger.slots,4);
        assert_eq!(b.ledger.transport_submissions,3);
        assert_eq!(b.ledger.requested_output_units,4096);
    }
    #[test]
    fn existing_session_rejects_stale_before_and_after_framed_callback() {
        let dir=tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"),"alpha\n").unwrap();
        fs::write(dir.path().join("b.txt"),"support\n").unwrap();
        let project=Project::new(dir.path()).unwrap();
        let paths=vec!["a.txt".to_owned(),"b.txt".to_owned()];
        let evidence:Vec<_>=paths.iter().map(|p|project.read(p).unwrap()).collect();
        let mut s=Session::new(&project,&evidence,"batch").unwrap();
        let mut b=Boundary::new(FixedMock);
        fs::write(dir.path().join("b.txt"),"stale").unwrap();
        assert!(s.exchange(req(),Kind::Batch,|_| panic!("stale before")).is_err());
        assert_eq!(b.ledger.slots,0);
        assert_eq!(s.ledger.stale_before,1);
        fs::write(dir.path().join("b.txt"),"support\n").unwrap();
        let mut s=Session::new(&project,&evidence,"batch").unwrap();
        let mut w=VirtualWorkspace::new(&project,&evidence,&paths).unwrap();
        let result=w.propose_round("replace alpha",|r|s.exchange(r,Kind::Batch,|r|{
            b.exchange(&r,false,|id,_|{
                fs::write(dir.path().join("b.txt"),"stale").unwrap();
                Ok(MockFrame::reply(id,msg(r#"{"edits":[{"path":"a.txt","old":"alpha","new":"beta"}]}"#)))
            })
        }));
        assert!(result.is_err());
        s.finish_edit(&result).unwrap();
        assert_eq!(s.ledger.stale_after,1);
        assert_eq!(s.ledger.staged_edits,0);
        assert_eq!(b.ledger.admitted_frames,1);
        fs::write(dir.path().join("b.txt"),"support\n").unwrap();
        assert_eq!(w.virtual_source("a.txt").unwrap(),"alpha\n");
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(),"alpha\n");
    }
    #[test]
    fn framing_failure_consumes_existing_session_callback_without_staging() {
        let dir=tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.txt"),"alpha\n").unwrap();
        let project=Project::new(dir.path()).unwrap();
        let paths=vec!["a.txt".to_owned()];
        let evidence=vec![project.read("a.txt").unwrap()];
        let mut s=Session::new(&project,&evidence,"sequential").unwrap();
        let mut w=VirtualWorkspace::new(&project,&evidence,&paths).unwrap();
        let mut b=Boundary::new(FixedMock);
        let result=w.propose_round("replace alpha",|r|s.exchange(r,Kind::Sequential,|r|{
            b.exchange(&r,false,|id,_|{
                let mut f=MockFrame::reply(id,msg(r#"{"edits":[]}"#));
                f.interrupt=Some((5,Fault::Timeout)); Ok(f)
            })
        }));
        assert!(result.is_err());
        s.finish_edit(&result).unwrap();
        assert_eq!(s.ledger.attempted_rounds,1);
        assert_eq!(s.ledger.callback_failures,1);
        assert_eq!(s.ledger.staged_edits,0);
        assert_eq!(b.ledger.faults,vec![Fault::Timeout]);
        assert_eq!(w.virtual_source("a.txt").unwrap(),"alpha\n");
        assert!(s.exchange(req(),Kind::Sequential,|_|panic!("retry")).is_err());
    }
}
