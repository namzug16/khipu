//! Starts `kh ui` on a free port and checks that each data request reads the files again.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::{env, fs};

fn get(port: u16, path: &str, host: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(stream, "GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

/// Stops the server also when an assert fails.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

#[test]
fn ui_serves_fresh_data_after_an_edit() {
    let workspace = env::temp_dir().join(format!("khipu-ui-test-{}", std::process::id()));
    fs::create_dir_all(&workspace).unwrap();
    fs::write(workspace.join("app.mmd"), "flowchart TD\n    app_home[Home]\n").unwrap();

    let mut server = Server(Command::new(env!("CARGO_BIN_EXE_kh"))
        .args(["--dir", workspace.to_str().unwrap(), "ui", "--port", "0", "--no-open"])
        .stderr(Stdio::piped())
        .spawn()
        .unwrap());
    let mut first_line = String::new();
    BufReader::new(server.0.stderr.take().unwrap()).read_line(&mut first_line).unwrap();
    let port: u16 = first_line.split("127.0.0.1:").nth(1).unwrap().split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap();
    let host = format!("127.0.0.1:{port}");

    assert!(get(port, "/", &host).contains(r#"<script id="khipu-data""#));
    assert!(get(port, "/khipu-data.json", &host).contains("\"Home\""));
    fs::write(workspace.join("app.mmd"), "flowchart TD\n    app_home[Start page]\n").unwrap();
    assert!(get(port, "/khipu-data.json", &host).contains("\"Start page\""));
    assert!(get(port, "/khipu-data.json", "rebound.example").starts_with("HTTP/1.1 403"));

    drop(server);
    fs::remove_dir_all(&workspace).unwrap();
}
