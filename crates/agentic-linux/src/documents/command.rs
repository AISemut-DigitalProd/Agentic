use std::path::Path;
use std::process::{Command, Stdio};

pub const POPPLER_MISSING_HINT: &str = "sudo apt install poppler-utils";
pub const UNZIP_MISSING_HINT: &str = "sudo apt install unzip";

pub fn missing_binary_message(binary: &str, hint: &str) -> String {
    format!("Reading this document needs {binary}. Ask the user to install it: {hint}")
}

pub fn run_capture(binary: &str, hint: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new(binary)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| missing_binary_message(binary, hint))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!("{binary} failed: {detail}"));
    }
    Ok(output.stdout)
}

pub fn path_text(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("Path is not valid UTF-8: {}", path.display()))
}
