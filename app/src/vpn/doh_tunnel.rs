use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(300);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(12);
const READ_HEADER_LIMIT: usize = 16_384;

pub struct DohTunnel {
    port: u16,
    stop: Arc<AtomicBool>,
}

impl DohTunnel {
    pub fn start(doh_endpoint: String) -> Result<Self, String> {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let cache: Arc<Mutex<HashMap<String, (IpAddr, Instant)>>> = Arc::default();
        thread::spawn(move || accept_loop(listener, flag, doh_endpoint, cache));
        Ok(Self { port, stop })
    }

    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for DohTunnel {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn accept_loop(
    listener: TcpListener,
    stop: Arc<AtomicBool>,
    doh_endpoint: String,
    cache: Arc<Mutex<HashMap<String, (IpAddr, Instant)>>>,
) {
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let endpoint = doh_endpoint.clone();
                let dns_cache = Arc::clone(&cache);
                thread::spawn(move || handle_client(stream, &endpoint, &dns_cache));
            }
            Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(25));
            }
            Err(_) => break,
        }
    }
}

fn handle_client(
    mut client: TcpStream,
    doh_endpoint: &str,
    cache: &Mutex<HashMap<String, (IpAddr, Instant)>>,
) {
    let _ = client.set_nonblocking(false);
    let _ = client.set_read_timeout(Some(CONNECT_TIMEOUT));
    let _ = client.set_nodelay(true);
    let Some((method, target)) = read_request_line(&mut client) else {
        return;
    };
    if !method.eq_ignore_ascii_case("CONNECT") {
        let _ = client.write_all(b"HTTP/1.1 405 Method Not Allowed\r\n\r\n");
        return;
    }
    let Some((host, port)) = split_host_port(&target, 443) else {
        let _ = client.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
        return;
    };
    let Some(ip) = resolve_doh(host, doh_endpoint, cache) else {
        let _ = client.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n");
        return;
    };
    let Ok(remote) = TcpStream::connect_timeout(&SocketAddr::new(ip, port), CONNECT_TIMEOUT) else {
        let _ = client.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n");
        return;
    };
    let _ = remote.set_nodelay(true);
    let _ = client.set_read_timeout(None);
    if client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n").is_err() {
        return;
    }
    relay_with_anti_dpi(client, remote);
}

fn relay_with_anti_dpi(mut client: TcpStream, mut remote: TcpStream) {
    let mut first = [0u8; 4096];
    let n = match client.read(&mut first) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    if n > 5 && first[0] == 0x16 && first[1] == 0x03 {
        if remote.write_all(&first[..2]).is_err() {
            return;
        }
        let _ = remote.flush();
        if remote.write_all(&first[2..n]).is_err() {
            return;
        }
    } else if remote.write_all(&first[..n]).is_err() {
        return;
    }
    let Ok(mut c_read) = client.try_clone() else { return };
    let Ok(mut r_write) = remote.try_clone() else { return };
    let up = thread::spawn(move || { let _ = std::io::copy(&mut c_read, &mut r_write); });
    let _ = std::io::copy(&mut remote, &mut client);
    let _ = up.join();
}

fn read_request_line(stream: &mut TcpStream) -> Option<(String, String)> {
    let mut buf = Vec::with_capacity(512);
    let mut byte = [0u8; 1];
    while buf.len() < READ_HEADER_LIMIT {
        if stream.read(&mut byte).ok()? == 0 {
            break;
        }
        buf.push(byte[0]);
        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let line = text.lines().next()?;
    let mut parts = line.split_whitespace();
    Some((parts.next()?.to_string(), parts.next()?.to_string()))
}

fn split_host_port(target: &str, default_port: u16) -> Option<(&str, u16)> {
    if let Some((h, p)) = target.rsplit_once(':')
        && let Ok(port) = p.parse::<u16>()
    {
        return Some((h.trim_matches(['[', ']']), port));
    }
    Some((target.trim_matches(['[', ']']), default_port))
}

fn resolve_doh(
    host: &str,
    endpoint: &str,
    cache: &Mutex<HashMap<String, (IpAddr, Instant)>>,
) -> Option<IpAddr> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Some(ip);
    }
    let key = format!("{endpoint}|{host}");
    if let Ok(guard) = cache.lock()
        && let Some((ip, at)) = guard.get(&key)
        && at.elapsed() < CACHE_TTL
    {
        return Some(*ip);
    }
    let ip = query_doh_json(host, endpoint).or_else(|| {
        (host, 443)
            .to_socket_addrs()
            .ok()?
            .next()
            .map(|a| a.ip())
    })?;
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, (ip, Instant::now()));
    }
    Some(ip)
}

fn query_doh_json(host: &str, endpoint: &str) -> Option<IpAddr> {
    let url = format!("{endpoint}?name={host}&type=A");
    let out = std::process::Command::new("/usr/bin/curl")
        .args(["-sS", "--max-time", "5", "-H", "accept: application/dns-json", &url])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    json["Answer"]
        .as_array()?
        .iter()
        .filter(|a| a["type"].as_u64() == Some(1))
        .find_map(|a| a["data"].as_str()?.parse::<IpAddr>().ok())
}
