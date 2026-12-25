use crate::store::SessionStore;
use agentbell_protocol::{
    AgentEvent, HealthResponse, SessionSnapshot, DEFAULT_HOST, MAX_BODY_BYTES,
};
use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

pub enum SessionChange {
    Upsert(SessionSnapshot),
    Dismiss(String),
}

pub type OnChangeCallback = Arc<dyn Fn(SessionChange) + Send + Sync>;
pub type OnShowCallback = Arc<dyn Fn() + Send + Sync>;
pub type OnSettingsCallback = Arc<dyn Fn() + Send + Sync>;
const MAX_ACTIVE_REQUESTS: usize = 32;

struct ActiveRequest(Arc<AtomicUsize>);

impl Drop for ActiveRequest {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

pub fn spawn_http_server(
    port: u16,
    store: SessionStore,
    on_change: OnChangeCallback,
    on_show: OnShowCallback,
    on_settings: OnSettingsCallback,
) -> Result<(), String> {
    let bind_addr = format!("{DEFAULT_HOST}:{port}");
    let server = Server::http(&bind_addr)
        .map_err(|e| format!("failed to bind local server on {bind_addr}: {e}"))?;

    std::thread::Builder::new()
        .name("agentbell-http".to_string())
        .spawn(move || {
            let active = Arc::new(AtomicUsize::new(0));
            let session_order = Arc::new(Mutex::new(()));
            for request in server.incoming_requests() {
                if active
                    .fetch_update(Ordering::AcqRel, Ordering::Acquire, |count| {
                        (count < MAX_ACTIVE_REQUESTS).then_some(count + 1)
                    })
                    .is_err()
                {
                    respond_error(request, 503, "server is busy");
                    continue;
                }

                let store = store.clone();
                let on_change = on_change.clone();
                let on_show = on_show.clone();
                let on_settings = on_settings.clone();
                let active_for_handler = active.clone();
                let session_order = session_order.clone();
                if let Err(err) = std::thread::Builder::new()
                    .name("agentbell-request".to_string())
                    .spawn(move || {
                        let _slot = ActiveRequest(active_for_handler);
                        handle_request(
                            request,
                            &store,
                            &on_change,
                            &on_show,
                            &on_settings,
                            &session_order,
                        );
                    })
                {
                    active.fetch_sub(1, Ordering::AcqRel);
                    eprintln!("[agentbell] failed to spawn request handler: {err}");
                }
            }
        })
        .map_err(|e| format!("failed to spawn http server thread: {e}"))?;

    Ok(())
}

fn is_loopback_host(host: &str) -> bool {
    let trimmed = host.trim().to_ascii_lowercase();
    let without_port = if let Some(rest) = trimmed.strip_prefix("[::1]") {
        if rest.is_empty() || rest.starts_with(':') {
            return true;
        }
        return false;
    } else {
        trimmed.split(':').next().unwrap_or("")
    };
    matches!(without_port, "127.0.0.1" | "localhost")
}

fn validate_local_request(request: &Request) -> Result<(), &'static str> {
    for header in request.headers() {
        if header.field.equiv("Origin") {
            return Err("cross-origin browser requests are not allowed");
        }
        if header.field.equiv("Host") && !is_loopback_host(header.value.as_str()) {
            return Err("invalid Host header; loopback only");
        }
    }
    Ok(())
}

fn handle_request(
    mut request: Request,
    store: &SessionStore,
    on_change: &OnChangeCallback,
    on_show: &OnShowCallback,
    on_settings: &OnSettingsCallback,
    session_order: &Mutex<()>,
) {
    if let Err(msg) = validate_local_request(&request) {
        respond_error(request, 403, msg);
        return;
    }

    let method = request.method().clone();
    let url_path = request.url().split('?').next().unwrap_or("/").to_string();

    match (method, url_path.as_str()) {
        (Method::Get, "/v1/health") => {
            let body = HealthResponse {
                status: "ok".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                active_sessions: store.len(),
            };
            respond_json(request, 200, &body);
        }
        (Method::Post, "/v1/show") => {
            on_show();
            respond_json(request, 200, &serde_json::json!({ "shown": true }));
        }
        (Method::Post, "/v1/settings") => {
            on_settings();
            respond_json(request, 200, &serde_json::json!({ "opened": true }));
        }
        (Method::Get, "/v1/sessions") => {
            let sessions = store.list();
            respond_json(request, 200, &sessions);
        }
        (Method::Post, "/v1/events") => {
            if let Some(len) = request.body_length() {
                if len > MAX_BODY_BYTES {
                    respond_error(request, 413, "payload exceeds 8192 byte limit");
                    return;
                }
            }

            let mut buf = Vec::new();
            let mut limited = request.as_reader().take((MAX_BODY_BYTES + 1) as u64);
            if let Err(err) = limited.read_to_end(&mut buf) {
                respond_error(request, 400, &format!("failed to read body: {err}"));
                return;
            }
            if buf.len() > MAX_BODY_BYTES {
                respond_error(request, 413, "payload exceeds 8192 byte limit");
                return;
            }

            let event: AgentEvent = match serde_json::from_slice(&buf) {
                Ok(ev) => ev,
                Err(err) => {
                    respond_error(request, 400, &format!("invalid JSON: {err}"));
                    return;
                }
            };

            let normalized = match event.normalized() {
                Ok(ev) => ev,
                Err(err) => {
                    respond_error(request, 400, &err.to_string());
                    return;
                }
            };

            let snapshot = {
                let _order = session_order.lock().unwrap_or_else(|err| err.into_inner());
                let snapshot = store.upsert(normalized);
                on_change(SessionChange::Upsert(snapshot.clone()));
                snapshot
            };
            respond_json(request, 200, &snapshot);
        }
        (Method::Delete, path) if path.starts_with("/v1/sessions/") => {
            let raw_id = &path["/v1/sessions/".len()..];
            let session_id = percent_decode(raw_id);
            if session_id.is_empty() {
                respond_error(request, 400, "missing session_id");
                return;
            }
            let dismissed = {
                let _order = session_order.lock().unwrap_or_else(|err| err.into_inner());
                let dismissed = store.dismiss(&session_id);
                if dismissed {
                    on_change(SessionChange::Dismiss(session_id));
                }
                dismissed
            };
            if dismissed {
                respond_json(request, 200, &serde_json::json!({ "dismissed": true }));
            } else {
                respond_error(request, 404, "session not found");
            }
        }
        _ => respond_error(request, 404, "not found"),
    }
}

fn respond_json<T: serde::Serialize>(request: Request, status: u16, payload: &T) {
    let body = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let mut response = Response::from_string(body).with_status_code(StatusCode(status));
    if let Ok(header) = Header::from_bytes("Content-Type", "application/json") {
        response.add_header(header);
    }
    let _ = request.respond(response);
}

fn respond_error(request: Request, status: u16, message: &str) {
    respond_json(request, status, &serde_json::json!({ "error": message }));
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (from_hex(bytes[i + 1]), from_hex(bytes[i + 2])) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn from_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};

    fn free_port() -> u16 {
        TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    fn raw_http(port: u16, req: &str) -> String {
        let mut stream = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
        stream.write_all(req.as_bytes()).unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        resp
    }

    #[test]
    fn handles_event_lifecycle_and_validation() {
        let port = free_port();
        let store = SessionStore::new();
        let on_change: OnChangeCallback = Arc::new(|_| {});
        let shown = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let shown_flag = shown.clone();
        let on_show: OnShowCallback = Arc::new(move || {
            shown_flag.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        let opened = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let opened_flag = opened.clone();
        let on_settings: OnSettingsCallback = Arc::new(move || {
            opened_flag.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        spawn_http_server(port, store.clone(), on_change, on_show, on_settings).unwrap();

        let settings_req = format!(
            "POST /v1/settings HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let settings_resp = raw_http(port, &settings_req);
        assert!(settings_resp.starts_with("HTTP/1.1 200"));
        assert!(opened.load(std::sync::atomic::Ordering::SeqCst));

        let show_req = format!(
            "POST /v1/show HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        );
        let show_resp = raw_http(port, &show_req);
        assert!(show_resp.starts_with("HTTP/1.1 200"));
        assert!(shown.load(std::sync::atomic::Ordering::SeqCst));

        let body = r#"{"session_id":"t1","agent":"antigravity","state":"done","label":"demo"}"#;
        let post_req = format!(
            "POST /v1/events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let resp = raw_http(port, &post_req);
        assert!(resp.starts_with("HTTP/1.1 200"), "unexpected resp: {resp}");
        assert_eq!(store.len(), 1);

        let bad_body = r#"{"session_id":"  ","agent":"antigravity","state":"done"}"#;
        let bad_req = format!(
            "POST /v1/events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{bad_body}",
            bad_body.len()
        );
        let bad_resp = raw_http(port, &bad_req);
        assert!(bad_resp.starts_with("HTTP/1.1 400"));

        let del_req = format!(
            "DELETE /v1/sessions/t1 HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        );
        let del_resp = raw_http(port, &del_req);
        assert!(del_resp.starts_with("HTTP/1.1 200"));
        assert_eq!(store.len(), 0);

        let csrf_req = format!(
            "POST /v1/events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: https://evil.example\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let csrf_resp = raw_http(port, &csrf_req);
        assert!(
            csrf_resp.starts_with("HTTP/1.1 403"),
            "expected 403, got: {csrf_resp}"
        );

        let rebind_req = format!(
            "GET /v1/health HTTP/1.1\r\nHost: evil.example:{port}\r\nConnection: close\r\n\r\n"
        );
        let rebind_resp = raw_http(port, &rebind_req);
        assert!(
            rebind_resp.starts_with("HTTP/1.1 403"),
            "expected 403, got: {rebind_resp}"
        );
    }

    #[test]
    fn stalled_event_body_does_not_block_other_requests() {
        let port = free_port();
        let store = SessionStore::new();
        spawn_http_server(
            port,
            store,
            Arc::new(|_| {}),
            Arc::new(|| {}),
            Arc::new(|| {}),
        )
        .unwrap();

        let mut stalled = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
        write!(
            stalled,
            "POST /v1/events HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Length: 100\r\nConnection: close\r\n\r\n{{"
        )
        .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));

        let req = format!(
            "GET /v1/health HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        );
        let mut healthy = TcpStream::connect(format!("127.0.0.1:{port}")).unwrap();
        healthy
            .set_read_timeout(Some(std::time::Duration::from_secs(1)))
            .unwrap();
        healthy.write_all(req.as_bytes()).unwrap();
        let mut response = String::new();
        healthy.read_to_string(&mut response).unwrap();
        assert!(response.starts_with("HTTP/1.1 200"));
        drop(stalled);
    }
}
