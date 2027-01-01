use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::time::timeout;

#[cfg(target_os = "linux")]
const WAYLAND_DISPLAY: &str = "WAYLAND_DISPLAY";
#[cfg(target_os = "linux")]
const X11_SELECTION: [&str; 2] = ["-selection", "clipboard"];
#[cfg(target_os = "linux")]
const CLIPBOARD_UNAVAILABLE: &str = "clipboard tool unavailable (install wl-clipboard or xclip)";
#[cfg(target_os = "macos")]
const CLIPBOARD_UNAVAILABLE: &str = "clipboard tool unavailable (pbcopy/pbpaste)";
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
const CLIPBOARD_UNAVAILABLE: &str = "clipboard tool unavailable";
const CLIPBOARD_REJECTED: &str = "clipboard rejected the text";
const CLIPBOARD_TIMED_OUT: &str = "clipboard command timed out";
const CLIPBOARD_TIMEOUT: Duration = Duration::from_secs(2);

#[cfg(target_os = "linux")]
fn on_wayland() -> bool {
    std::env::var_os(WAYLAND_DISPLAY).is_some()
}

#[cfg(target_os = "linux")]
fn copy_command() -> Command {
    if on_wayland() {
        return Command::new("wl-copy");
    }
    let mut command = Command::new("xclip");
    command.args(X11_SELECTION);
    command
}

#[cfg(target_os = "linux")]
fn paste_command() -> Command {
    if on_wayland() {
        let mut command = Command::new("wl-paste");
        command.arg("--no-newline");
        return command;
    }
    let mut command = Command::new("xclip");
    command.args(X11_SELECTION).arg("-o");
    command
}

#[cfg(target_os = "macos")]
fn copy_command() -> Command {
    Command::new("pbcopy")
}

#[cfg(target_os = "macos")]
fn paste_command() -> Command {
    Command::new("pbpaste")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn copy_command() -> Command {
    Command::new("pbcopy")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn paste_command() -> Command {
    Command::new("pbpaste")
}

fn unavailable(error: std::io::Error) -> String {
    format!("{CLIPBOARD_UNAVAILABLE}: {error}")
}

pub async fn read_clipboard() -> Result<Option<String>, String> {
    let mut command = paste_command();
    read_command(&mut command, CLIPBOARD_TIMEOUT).await
}

pub async fn write_clipboard(text: &str) -> Result<(), String> {
    let mut command = copy_command();
    write_command(&mut command, text, CLIPBOARD_TIMEOUT).await
}

async fn read_command(command: &mut Command, limit: Duration) -> Result<Option<String>, String> {
    command.stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(_) => return Ok(None),
    };
    let collected = timeout(limit, async {
        let mut bytes = Vec::new();
        if let Some(mut stdout) = child.stdout.take() {
            stdout.read_to_end(&mut bytes).await.map_err(unavailable)?;
        }
        let status = child.wait().await.map_err(unavailable)?;
        Ok::<_, String>((status, bytes))
    })
    .await;
    match collected {
        Ok(Ok((status, bytes))) => Ok(status
            .success()
            .then(|| String::from_utf8_lossy(&bytes).into_owned())),
        Ok(Err(_)) => Ok(None),
        Err(_) => {
            let _ = child.kill().await;
            Err(CLIPBOARD_TIMED_OUT.to_string())
        }
    }
}

async fn write_command(command: &mut Command, text: &str, limit: Duration) -> Result<(), String> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(unavailable)?;
    let exchange = timeout(limit, async {
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(text.as_bytes())
                .await
                .map_err(unavailable)?;
        }
        let status = child.wait().await.map_err(unavailable)?;
        if status.success() {
            Ok(())
        } else {
            Err(CLIPBOARD_REJECTED.to_string())
        }
    })
    .await;
    match exchange {
        Ok(result) => result,
        Err(_) => {
            let _ = child.kill().await;
            Err(CLIPBOARD_TIMED_OUT.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_TIMEOUT: Duration = Duration::from_millis(100);
    const HANG_COMMAND: [&str; 2] = ["-c", "exec sleep 5"];

    #[tokio::test]
    async fn clipboard_commands_fail_when_they_hang() {
        let mut read = Command::new("sh");
        read.args(HANG_COMMAND);
        assert_eq!(
            read_command(&mut read, TEST_TIMEOUT).await.unwrap_err(),
            CLIPBOARD_TIMED_OUT
        );
        let mut write = Command::new("sh");
        write.args(HANG_COMMAND);
        assert_eq!(
            write_command(&mut write, "text", TEST_TIMEOUT)
                .await
                .unwrap_err(),
            CLIPBOARD_TIMED_OUT
        );
    }
}
