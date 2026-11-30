//! `kh ui`: a local HTTP server for the viewer. GET only, one request at a time, no dependencies.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::time::Duration;

pub struct Response {
    pub status: &'static str,
    pub content_type: &'static str,
    pub body: String,
}

/// Binds to 127.0.0.1 only and serves until the process stops. `export` runs on each data request.
pub fn serve(port: u16, open_browser: bool, export: impl Fn() -> Result<String, String>) -> io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let port = listener.local_addr()?.port();
    let url = format!("http://127.0.0.1:{port}");
    eprintln!("kh ui: serving the viewer at {url}. Press Ctrl+C to stop.");
    if open_browser {
        open(&url);
    }
    for stream in listener.incoming().flatten() {
        // A broken connection affects only that request.
        let _ = handle(stream, port, &export);
    }
    Ok(())
}

fn handle(mut stream: TcpStream, port: u16, export: &impl Fn() -> Result<String, String>) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    // shortcut: requests over 16 KiB are cut off and fail to parse; enough for a browser GET
    let mut reader = BufReader::new((&stream).take(16 * 1024));
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut host = String::new();
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.eq_ignore_ascii_case("host")
        {
            host = value.trim().to_string();
        }
    }
    let mut parts = request_line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let response = respond(method, target, &host, port, export);
    write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{}",
        response.status,
        response.content_type,
        response.body.len(),
        response.body
    )
}

pub fn respond(
    method: &str,
    target: &str,
    host: &str,
    port: u16,
    export: &impl Fn() -> Result<String, String>,
) -> Response {
    let text = |status, body: &str| Response { status, content_type: "text/plain; charset=utf-8", body: body.to_string() };
    // A page on another site can point its own domain at 127.0.0.1 (DNS rebinding). Its requests then
    // carry that domain in Host, so only our own host names are served.
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return text("403 Forbidden", "kh ui answers only requests for 127.0.0.1 or localhost");
    }
    if method != "GET" {
        return text("405 Method Not Allowed", "kh ui answers only GET requests");
    }
    match target.split('?').next().unwrap_or("") {
        "/" => Response { status: "200 OK", content_type: "text/html; charset=utf-8", body: crate::output::VIEWER.to_string() },
        "/khipu-data.json" => match export() {
            Ok(body) => Response { status: "200 OK", content_type: "application/json", body },
            Err(error) => Response { status: "500 Internal Server Error", content_type: "application/json", body: error },
        },
        _ => text("404 Not Found", "not found"),
    }
}

/// Best effort: the URL is printed too, so a missing opener is not an error.
fn open(url: &str) {
    let opener = if cfg!(target_os = "macos") {
        Command::new("open").arg(url).spawn()
    } else if cfg!(windows) {
        Command::new("cmd").args(["/C", "start", "", url]).spawn()
    } else {
        Command::new("xdg-open").arg(url).spawn()
    };
    if opener.is_err() {
        eprintln!("kh ui: cannot open a browser; open {url} yourself");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PORT: u16 = 4747;

    fn get(target: &str, host: &str) -> Response {
        respond("GET", target, host, PORT, &|| Ok("{\"valid\":true}".to_string()))
    }

    #[test]
    fn serves_the_viewer_and_the_data() {
        let page = get("/", "127.0.0.1:4747");
        assert_eq!(page.status, "200 OK");
        assert!(page.body.contains("\"__KHIPU_DATA__\""), "the page must fetch its data");
        let data = get("/khipu-data.json?t=1", "localhost:4747");
        assert_eq!((data.status, data.body.as_str()), ("200 OK", "{\"valid\":true}"));
    }

    #[test]
    fn rejects_other_hosts_methods_and_paths() {
        assert_eq!(get("/khipu-data.json", "evil.example:4747").status, "403 Forbidden");
        assert_eq!(get("/khipu-data.json", "127.0.0.1:9999").status, "403 Forbidden");
        assert_eq!(get("/", "").status, "403 Forbidden");
        let post = respond("POST", "/", "127.0.0.1:4747", PORT, &|| Ok(String::new()));
        assert_eq!(post.status, "405 Method Not Allowed");
        assert_eq!(get("/../Cargo.toml", "127.0.0.1:4747").status, "404 Not Found");
    }

    #[test]
    fn export_errors_become_server_errors() {
        let failed = respond("GET", "/khipu-data.json", "127.0.0.1:4747", PORT, &|| Err("{\"error\":1}".to_string()));
        assert_eq!(failed.status, "500 Internal Server Error");
    }
}
