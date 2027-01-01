use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

pub const NOTIFY_PROGRAM: &str = "notify-send";
pub const NOTIFY_TIMEOUT: Duration = Duration::from_secs(5);
pub const NOTIFY_APP_NAME: &str = "MochiAgent";
pub const NOTIFY_TIMED_OUT: &str = "Desktop notification timed out.";
const POLL_INTERVAL: Duration = Duration::from_millis(50);
#[cfg(not(target_os = "macos"))]
const APP_NAME_FLAG: &str = "--app-name";
#[cfg(not(target_os = "macos"))]
const END_OF_FLAGS: &str = "--";

#[derive(Debug, Clone)]
pub struct DesktopNotifier {
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    program: String,
    timeout: Duration,
}

impl DesktopNotifier {
    pub fn system() -> Self {
        Self::with_program(NOTIFY_PROGRAM, NOTIFY_TIMEOUT)
    }

    pub fn with_program(program: &str, timeout: Duration) -> Self {
        Self {
            program: program.to_string(),
            timeout,
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn send(&self, title: &str, body: &str) -> Result<(), String> {
        let mut child = Command::new(&self.program)
            .args([APP_NAME_FLAG, NOTIFY_APP_NAME, END_OF_FLAGS, title, body])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("{}: {error}", self.program))?;
        wait_within(&mut child, self.timeout)
    }

    #[cfg(target_os = "macos")]
    pub fn send(&self, title: &str, body: &str) -> Result<(), String> {
        let escaped_title = title.replace('\\', "\\\\").replace('"', "\\\"");
        let escaped_body = body.replace('\\', "\\\\").replace('"', "\\\"");
        let script = format!("display notification \"{escaped_body}\" with title \"{escaped_title}\"");
        let mut child = Command::new("osascript")
            .args(["-e", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("osascript: {error}"))?;
        wait_within(&mut child, self.timeout)
    }
}

fn wait_within(child: &mut Child, timeout: Duration) -> Result<(), String> {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("notification exited with {status}")),
            Ok(None) => {}
            Err(error) => return Err(error.to_string()),
        }
        if started.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(NOTIFY_TIMED_OUT.to_string());
        }
        sleep(POLL_INTERVAL);
    }
}
