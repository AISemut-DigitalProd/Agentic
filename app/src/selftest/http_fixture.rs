use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::OnceLock;

const LOOPBACK: &str = "127.0.0.1:0";
const NOT_FOUND_TITLE: &str = "Missing";
const HTML_TYPE: &str = "text/html";
const SCRIPT_TYPE: &str = "text/javascript";
const ACTIONS_HTML_PATH: &str = "/actions.html";
const ACTIONS_SCRIPT_PATH: &str = "/actions.js";
const ACTIONS_HTML: &str = include_str!("../../ui/selftest/actions.html");
const ACTIONS_SCRIPT: &str = include_str!("../../ui/selftest/actions.js");

static SHARED_BASE: OnceLock<Result<String, String>> = OnceLock::new();

pub fn shared_base() -> Result<String, String> {
    SHARED_BASE.get_or_init(serve_pages).clone()
}

pub fn actions_fixture_url() -> Result<String, String> {
    Ok(format!("{}{ACTIONS_HTML_PATH}", shared_base()?))
}

pub fn serve_pages() -> Result<String, String> {
    let listener = TcpListener::bind(LOOPBACK).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = respond(stream);
        }
    });
    Ok(format!("http://127.0.0.1:{port}"))
}

fn respond(mut stream: TcpStream) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut header = String::new();
    while reader.read_line(&mut header)? > 2 {
        header.clear();
    }
    let path = request_line.split_whitespace().nth(1).unwrap_or("/");
    let (content_type, body) = page_for(path);
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn page_for(path: &str) -> (&'static str, String) {
    match path {
        ACTIONS_HTML_PATH => (HTML_TYPE, ACTIONS_HTML.to_string()),
        ACTIONS_SCRIPT_PATH => (SCRIPT_TYPE, ACTIONS_SCRIPT.to_string()),
        _ => (HTML_TYPE, titled_page(path)),
    }
}

fn titled_page(path: &str) -> String {
    let title = match path {
        "/one" => "Page One",
        "/two" => "Page Two",
        _ => NOT_FOUND_TITLE,
    };
    format!(
        "<!doctype html><html><head><title>{title}</title></head><body><h1>{title}</h1></body></html>"
    )
}
