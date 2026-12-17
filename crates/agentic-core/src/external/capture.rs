use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const MAX_CAPTURE: usize = 64 * 1024;
const CHUNK_BYTES: usize = 8192;
const TRUNCATED_NOTE: &str = "\n[output truncated to 64 KiB]";
const SIGNAL_STATUS: &str = "signal";

pub struct Captured {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

impl Captured {
    pub fn status_label(&self) -> String {
        self.code
            .map(|code| code.to_string())
            .unwrap_or_else(|| SIGNAL_STATUS.to_string())
    }

    pub fn merged(&self) -> String {
        match (self.stdout.trim(), self.stderr.trim()) {
            ("", "") => String::new(),
            ("", stderr) => stderr.to_string(),
            (stdout, "") => stdout.to_string(),
            (stdout, stderr) => format!("{stdout}\n[stderr] {stderr}"),
        }
    }
}

pub fn run_captured(
    mut command: Command,
    timeout: Duration,
    poll: Duration,
) -> Result<Captured, String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())?;
    let stdout = child
        .stdout
        .take()
        .map(|pipe| thread::spawn(move || read_capped(pipe)));
    let stderr = child
        .stderr
        .take()
        .map(|pipe| thread::spawn(move || read_capped(pipe)));
    let (code, timed_out) = wait_with_timeout(&mut child, timeout, poll);
    let join = |reader: Option<thread::JoinHandle<String>>| {
        reader
            .and_then(|reader| reader.join().ok())
            .unwrap_or_default()
    };
    Ok(Captured {
        code,
        stdout: join(stdout),
        stderr: join(stderr),
        timed_out,
    })
}

pub fn cap_output(mut text: String) -> String {
    if text.len() <= MAX_CAPTURE {
        return text;
    }
    let mut end = MAX_CAPTURE;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text.push_str(TRUNCATED_NOTE);
    text
}

fn wait_with_timeout(child: &mut Child, timeout: Duration, poll: Duration) -> (Option<i32>, bool) {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return (status.code(), false),
            Ok(None) if started.elapsed() < timeout => thread::sleep(poll),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return (None, true);
            }
        }
    }
}

fn read_capped(mut pipe: impl Read) -> String {
    let mut captured = Vec::with_capacity(CHUNK_BYTES);
    let mut chunk = [0u8; CHUNK_BYTES];
    while let Ok(read) = pipe.read(&mut chunk) {
        if read == 0 {
            break;
        }
        let room = MAX_CAPTURE.saturating_sub(captured.len());
        captured.extend_from_slice(&chunk[..read.min(room)]);
    }
    String::from_utf8_lossy(&captured).into_owned()
}
