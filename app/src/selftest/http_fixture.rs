use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};

const LOOPBACK: &str = "127.0.0.1:0";
const NOT_FOUND_TITLE: &str = "Missing";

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
    let title = match path {
        "/one" => "Page One",
        "/two" => "Page Two",
        _ => NOT_FOUND_TITLE,
    };
    let body = format!(
        "<!doctype html><html><head><title>{title}</title></head><body><h1>{title}</h1></body></html>"
    );
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
