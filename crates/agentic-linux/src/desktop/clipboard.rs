use std::io::Write;
use std::process::{Command, Stdio};

const WAYLAND_DISPLAY: &str = "WAYLAND_DISPLAY";
const X11_SELECTION: [&str; 2] = ["-selection", "clipboard"];
const CLIPBOARD_UNAVAILABLE: &str = "clipboard tool unavailable (install wl-clipboard or xclip)";
const CLIPBOARD_REJECTED: &str = "clipboard rejected the text";

fn on_wayland() -> bool {
    std::env::var_os(WAYLAND_DISPLAY).is_some()
}

fn copy_command() -> Command {
    if on_wayland() {
        return Command::new("wl-copy");
    }
    let mut command = Command::new("xclip");
    command.args(X11_SELECTION);
    command
}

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

pub fn read_clipboard() -> Option<String> {
    let output = paste_command().stderr(Stdio::null()).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn write_clipboard(text: &str) -> Result<(), String> {
    let unavailable = |error: std::io::Error| format!("{CLIPBOARD_UNAVAILABLE}: {error}");
    let mut child = copy_command()
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(unavailable)?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(text.as_bytes()).map_err(unavailable)?;
    }
    let status = child.wait().map_err(unavailable)?;
    if status.success() {
        Ok(())
    } else {
        Err(CLIPBOARD_REJECTED.into())
    }
}
