use agentbell_protocol::{AgentEvent, SessionSnapshot, DEFAULT_HOST};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
const IO_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

pub fn post_event(port: u16, event: &AgentEvent) -> Result<SessionSnapshot, String> {
    let payload = serde_json::to_string(event).map_err(|e| format!("serialize event: {e}"))?;
    let resp = send_request(port, "POST", "/v1/events", Some(&payload))?;
    if resp.status >= 400 {
        return Err(format!("daemon returned {}: {}", resp.status, resp.body));
    }
    serde_json::from_str(&resp.body).map_err(|e| format!("parse response: {e}"))
}

pub fn list_sessions(port: u16) -> Result<Vec<SessionSnapshot>, String> {
    let resp = send_request(port, "GET", "/v1/sessions", None)?;
    if resp.status >= 400 {
        return Err(format!("daemon returned {}: {}", resp.status, resp.body));
    }
    serde_json::from_str(&resp.body).map_err(|e| format!("parse sessions: {e}"))
}

pub fn dismiss_session(port: u16, session_id: &str) -> Result<(), String> {
    let encoded = percent_encode_segment(session_id);
    let path = format!("/v1/sessions/{encoded}");
    let resp = send_request(port, "DELETE", &path, None)?;
    if resp.status >= 400 {
        return Err(format!("daemon returned {}: {}", resp.status, resp.body));
    }
    Ok(())
}

pub fn show_overlay(port: u16) -> Result<(), String> {
    let resp = send_request(port, "POST", "/v1/show", Some(""))?;
    if resp.status >= 400 {
        return Err(format!("daemon returned {}: {}", resp.status, resp.body));
    }
    Ok(())
}

pub fn open_settings(port: u16) -> Result<(), String> {
    let resp = send_request(port, "POST", "/v1/settings", Some(""))?;
    if resp.status >= 400 {
        return Err(format!("daemon returned {}: {}", resp.status, resp.body));
    }
    Ok(())
}

pub fn send_request(
    port: u16,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> Result<HttpResponse, String> {
    let addr: SocketAddr = format!("{DEFAULT_HOST}:{port}")
        .parse()
        .map_err(|e| format!("invalid address: {e}"))?;
    let mut stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT)
        .map_err(|e| format!("could not connect to agentbell overlay at {addr}: {e}"))?;
    stream
        .set_read_timeout(Some(IO_TIMEOUT))
        .map_err(|e| format!("set read timeout: {e}"))?;
    stream
        .set_write_timeout(Some(IO_TIMEOUT))
        .map_err(|e| format!("set write timeout: {e}"))?;

    let body_bytes = body.map(|b| b.as_bytes()).unwrap_or(&[]);
    let mut req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {DEFAULT_HOST}:{port}\r\nConnection: close\r\n"
    );
    if body.is_some() {
        req.push_str("Content-Type: application/json\r\n");
        req.push_str(&format!("Content-Length: {}\r\n", body_bytes.len()));
    }
    req.push_str("\r\n");

    stream
        .write_all(req.as_bytes())
        .and_then(|_| stream.write_all(body_bytes))
        .map_err(|e| format!("write request: {e}"))?;

    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .map_err(|e| format!("read response: {e}"))?;

    parse_http_response(&raw)
}

fn parse_http_response(raw: &str) -> Result<HttpResponse, String> {
    let (head, body) = raw
        .split_once("\r\n\r\n")
        .ok_or_else(|| "malformed HTTP response from daemon".to_string())?;
    let status_line = head
        .lines()
        .next()
        .ok_or_else(|| "missing HTTP status line".to_string())?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| format!("invalid HTTP status line: {status_line}"))?;

    Ok(HttpResponse {
        status,
        body: body.trim().to_string(),
    })
}

fn percent_encode_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_http_response() {
        let raw = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"ok\":true}";
        let parsed = parse_http_response(raw).unwrap();
        assert_eq!(parsed.status, 200);
        assert_eq!(parsed.body, "{\"ok\":true}");
    }

    #[test]
    fn encodes_session_segments() {
        assert_eq!(percent_encode_segment("my session/1"), "my%20session%2F1");
    }
}
