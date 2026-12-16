//! Tests for the real non-streaming HTTP reader. No child or credentials.
use super::*;
use std::net::{Shutdown, TcpListener};

fn pair() -> (TcpStream, TcpStream) {
    let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let client = TcpStream::connect(l.local_addr().unwrap()).unwrap();
    let server = l.accept().unwrap().0;
    server
        .set_write_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    (client, server)
}

fn read(wire: &str) -> Result<Value> {
    let (mut client, mut server) = pair();
    server.write_all(wire.as_bytes()).unwrap();
    server.shutdown(Shutdown::Write).unwrap();
    read_response(&mut client, Instant::now() + Duration::from_secs(3))
}

fn frame(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\n\r\n{body}",body.len())
}

#[test]
fn negative_wire_cases() {
    let valid = frame("{}");
    let header = valid.split_once("\r\n\r\n").unwrap().0;
    assert_eq!(read(&valid).unwrap(), serde_json::json!({}));
    assert_eq!(
        parse_header(
            valid
                .replace("Length: 2", &format!("Length: {BODY_MAX}"))
                .split_once("\r\n\r\n")
                .unwrap()
                .0
                .as_bytes()
        )
        .unwrap()
        .1,
        BODY_MAX
    );
    for (wire, expected) in [
        (frame("{"), "Invalid server JSON"),
        (header.to_owned(), "Incomplete HTTP header"),
        (
            valid.replace("Length: 2", "Length: 3"),
            "Incomplete HTTP body",
        ),
        (
            valid.replace("Length: 2", &format!("Length: {}", BODY_MAX + 1)),
            "Response too large",
        ),
        (
            valid.replace("Length: 2", "Length: 2\r\ncontent-length: 2"),
            "Ambiguous response length",
        ),
        (
            valid.replace("OK", "OK\r\nTransfer-Encoding: chunked"),
            "Unsupported transfer encoding",
        ),
        (
            valid.replace("application/json", "text/event-stream"),
            "Expected JSON response",
        ),
        (
            format!("HTTP/1.1 200 OK\r\nX: {}\r\n\r\n", "a".repeat(HEADER_MAX)),
            "HTTP header too large",
        ),
        (
            frame("private").replace("200 OK", "401 private"),
            "Model HTTP status 401",
        ),
        (
            frame("private").replace("200 OK", "302 private"),
            "Model HTTP status 302",
        ),
    ] {
        assert_eq!(read(&wire).unwrap_err().to_string(), expected);
    }
}

#[test]
fn characterize_duplicate_json() {
    let result = read(&frame(r#"{"id":"wrong","id":"right","extra":true}"#)).unwrap();
    assert_eq!(result, serde_json::json!({"id":"right","extra":true}));
}

#[test]
fn expired_and_stalled_reads() {
    let (mut client, mut server) = pair();
    let expired = Instant::now();
    server.write_all(frame("{}").as_bytes()).unwrap();
    assert_eq!(
        read_response(&mut client, expired).unwrap_err().to_string(),
        "Local request timed out"
    );
    for partial in [
        "",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{",
    ] {
        let (mut client, mut server) = pair();
        server.write_all(partial.as_bytes()).unwrap();
        let start = Instant::now();
        let error = read_response(&mut client, start + Duration::from_millis(100)).unwrap_err();
        let io = error.downcast_ref::<std::io::Error>().unwrap();
        assert!(matches!(
            io.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
        ));
        assert!(start.elapsed() < Duration::from_secs(3));
    }
}

#[test]
fn two_sided_close_interrupts_incomplete_reader() {
    // Transport primitive only. The public Runtime does not expose this socket.
    let (mut client, mut server) = pair();
    let cancel = client.try_clone().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    server.write_all(b"X").unwrap();
    let reader = thread::spawn(move || {
        client
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        client.read_exact(&mut [0]).unwrap();
        tx.send(()).unwrap();
        read_response(&mut client, Instant::now() + Duration::from_secs(4))
    });
    rx.recv_timeout(Duration::from_secs(2)).unwrap();
    let start = Instant::now();
    cancel.shutdown(Shutdown::Both).unwrap();
    let _ = cancel.shutdown(Shutdown::Both);
    // A local shutdown alone did not reliably interrupt Winsock recv.
    drop(server);
    assert!(reader.join().unwrap().is_err());
    assert!(start.elapsed() < Duration::from_secs(3));
}
