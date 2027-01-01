use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;

const IO_TIMEOUT: Duration = Duration::from_secs(15);
const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;

pub struct LocalWs {
    stream: TcpStream,
}

impl LocalWs {
    pub fn connect(ws_url: &str) -> Result<Self, String> {
        let rest = ws_url
            .strip_prefix("ws://")
            .ok_or("Only localhost ws:// CDP URLs are supported.")?;
        let (host_port, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let mut stream = TcpStream::connect(host_port)
            .map_err(|e| format!("CDP WebSocket connect failed ({host_port}): {e}"))?;
        let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
        let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
        let _ = stream.set_nodelay(true);
        let key = ws_key();
        let req = format!(
            "GET {path} HTTP/1.1\r\nHost: {host_port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        stream.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
        read_handshake(&mut stream)?;
        Ok(Self { stream })
    }

    pub fn send_text(&mut self, text: &str) -> Result<(), String> {
        let payload = text.as_bytes();
        let mask = mask_bytes();
        let mut frame = Vec::with_capacity(payload.len() + 14);
        frame.push(0x81);
        let len = payload.len();
        if len < 126 {
            frame.push(0x80 | (len as u8));
        } else if len <= 65535 {
            frame.push(0x80 | 126);
            frame.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            frame.push(0x80 | 127);
            frame.extend_from_slice(&(len as u64).to_be_bytes());
        }
        frame.extend_from_slice(&mask);
        for (i, b) in payload.iter().enumerate() {
            frame.push(b ^ mask[i & 3]);
        }
        self.stream.write_all(&frame).map_err(|e| e.to_string())
    }

    pub fn read_text(&mut self) -> Result<String, String> {
        let mut msg = Vec::new();
        loop {
            let (fin, opcode, data) = self.read_frame()?;
            match opcode {
                0x8 => return Err("CDP WebSocket closed.".into()),
                0x9 => {
                    let _ = self.send_pong(&data);
                    continue;
                }
                0xA => continue,
                0x1 | 0x2 | 0x0 => {
                    msg.extend_from_slice(&data);
                    if fin {
                        return String::from_utf8(msg).map_err(|e| e.to_string());
                    }
                }
                _ => continue,
            }
        }
    }

    fn send_pong(&mut self, data: &[u8]) -> Result<(), String> {
        let mask = mask_bytes();
        let len = data.len().min(125);
        let mut frame = Vec::with_capacity(len + 6);
        frame.push(0x8A);
        frame.push(0x80 | (len as u8));
        frame.extend_from_slice(&mask);
        for (i, b) in data[..len].iter().enumerate() {
            frame.push(b ^ mask[i & 3]);
        }
        self.stream.write_all(&frame).map_err(|e| e.to_string())
    }

    fn read_frame(&mut self) -> Result<(bool, u8, Vec<u8>), String> {
        let mut hdr = [0u8; 2];
        self.stream.read_exact(&mut hdr).map_err(|e| e.to_string())?;
        let fin = (hdr[0] & 0x80) != 0;
        let opcode = hdr[0] & 0x0F;
        let masked = (hdr[1] & 0x80) != 0;
        let mut len = (hdr[1] & 0x7F) as usize;
        if len == 126 {
            let mut b = [0u8; 2];
            self.stream.read_exact(&mut b).map_err(|e| e.to_string())?;
            len = u16::from_be_bytes(b) as usize;
        } else if len == 127 {
            let mut b = [0u8; 8];
            self.stream.read_exact(&mut b).map_err(|e| e.to_string())?;
            len = u64::from_be_bytes(b) as usize;
        }
        if len > MAX_FRAME_BYTES {
            return Err("CDP WebSocket frame exceeds size limit.".into());
        }
        let mut mask = [0u8; 4];
        if masked {
            self.stream.read_exact(&mut mask).map_err(|e| e.to_string())?;
        }
        let mut data = vec![0u8; len];
        self.stream.read_exact(&mut data).map_err(|e| e.to_string())?;
        if masked {
            for (i, b) in data.iter_mut().enumerate() {
                *b ^= mask[i & 3];
            }
        }
        Ok((fin, opcode, data))
    }
}

fn read_handshake(stream: &mut TcpStream) -> Result<(), String> {
    let mut buf = Vec::with_capacity(512);
    let mut b = [0u8; 1];
    while buf.len() < 8192 {
        stream.read_exact(&mut b).map_err(|e| e.to_string())?;
        buf.push(b[0]);
        if buf.ends_with(b"\r\n\r\n") {
            let text = String::from_utf8_lossy(&buf);
            if text.starts_with("HTTP/1.1 101") {
                return Ok(());
            }
            return Err(format!("CDP WebSocket handshake rejected: {}", text.lines().next().unwrap_or("")));
        }
    }
    Err("CDP WebSocket handshake timed out.".into())
}

fn ws_key() -> String {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    base64::engine::general_purpose::STANDARD.encode(n.to_le_bytes())
}

fn mask_bytes() -> [u8; 4] {
    let n = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0x5a5a_a5a5);
    n.to_le_bytes()
}
