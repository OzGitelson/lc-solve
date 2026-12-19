#![cfg_attr(windows, windows_subsystem = "windows")]
use serde_json::Value;
use std::{io::Read, process::Command, time::Duration};
use tiny_http::{Header, Method, Request, Response, Server};

fn matches_header(req: &Request, name: &'static str, value: &str) -> bool {
    req.headers()
        .iter()
        .any(|h| h.field.equiv(name) && h.value.as_str() == value)
}

fn submit(req: &mut Request) -> Result<String, String> {
    let mut body = String::new();
    req.as_reader()
        .take(16384)
        .read_to_string(&mut body)
        .map_err(|_| "Could not read form")?;
    let data: Value = serde_json::from_str(&body).map_err(|_| "Invalid form")?;
    let field = |name: &str| data[name].as_str().unwrap_or("");
    lc_solve::solve(field("link"), field("language"), field("key"))
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let server = Server::http("127.0.0.1:0")?;
    let host = server.server_addr().to_string();
    let origin = format!("http://{host}");
    let mut bytes = [0; 24];
    getrandom::getrandom(&mut bytes).map_err(|_| "Could not create session")?;
    let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let page = include_str!("../app.html").replace("SESSION_TOKEN", &token);
    #[cfg(target_os = "macos")]
    let mut open = Command::new("open");
    #[cfg(windows)]
    let mut open = {
        let mut c = Command::new("rundll32.exe");
        c.arg("url.dll,FileProtocolHandler");
        c
    };
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut open = Command::new("xdg-open");
    println!("Open {origin}");
    open.arg(&origin).spawn()?;
    while let Some(mut req) = server.recv_timeout(Duration::from_secs(1800))? {
        let (status, mime, text) = if !matches_header(&req, "Host", &host) {
            (403, "text/plain", "Forbidden".into())
        } else if req.method() == &Method::Get && req.url() == "/" {
            (200, "text/html", page.clone())
        } else if req.method() == &Method::Post
            && matches_header(&req, "Origin", &origin)
            && matches_header(&req, "X-Session", &token)
        {
            match req.url() {
                "/quit" => {
                    let _ = req.respond(Response::empty(204));
                    break;
                }
                "/solve" => match submit(&mut req) {
                    Ok(s) => (200, "text/plain", s),
                    Err(e) => (400, "text/plain", e),
                },
                _ => (404, "text/plain", "Unknown action".into()),
            }
        } else {
            (403, "text/plain", "Forbidden".into())
        };
        let response=Response::from_string(text).with_status_code(status)
 .with_header(Header::from_bytes("Content-Type",format!("{mime}; charset=utf-8")).unwrap())
 .with_header("Cache-Control: no-store".parse::<Header>().unwrap())
 .with_header("Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'".parse::<Header>().unwrap());
        let _ = req.respond(response);
    }
    Ok(())
}
