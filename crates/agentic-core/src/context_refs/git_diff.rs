use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::ports::{DiffFuture, DiffPort};

pub const GIT_PROGRAM: &str = "git";
pub const MAX_DIFF_BYTES: usize = 256 * 1024;
pub const DIFF_TIMEOUT: Duration = Duration::from_secs(10);
const POLL_INTERVAL: Duration = Duration::from_millis(20);
const TRUNCATION_NOTE: &str = "\n... diff truncated";
const DIFF_TIMEOUT_ERROR: &str = "git diff timed out";
const DIFF_FAILED_ERROR: &str = "git diff failed (not a git repository?)";
const DIFF_BASE_ARGS: [&str; 3] = ["diff", "--no-color", "--no-ext-diff"];
const STAGED_ARG: &str = "--staged";

#[derive(Debug, Clone)]
pub struct GitDiffPort {
    dir: PathBuf,
}

impl GitDiffPort {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }
}

impl DiffPort for GitDiffPort {
    fn diff(&self, staged: bool) -> DiffFuture<'_> {
        let dir = self.dir.clone();
        Box::pin(async move {
            tokio::task::spawn_blocking(move || git_diff(&dir, staged))
                .await
                .map_err(|error| error.to_string())?
        })
    }
}

fn git_diff(dir: &Path, staged: bool) -> Result<String, String> {
    let mut args: Vec<&str> = DIFF_BASE_ARGS.to_vec();
    if staged {
        args.push(STAGED_ARG);
    }
    run_capped(GIT_PROGRAM, &args, dir, DIFF_TIMEOUT, MAX_DIFF_BYTES)
}

pub fn run_capped(
    program: &str,
    args: &[&str],
    dir: &Path,
    timeout: Duration,
    max_bytes: usize,
) -> Result<String, String> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    let stdout = child.stdout.take().ok_or(DIFF_FAILED_ERROR)?;
    let reader = thread::spawn(move || read_capped(stdout, max_bytes));
    let status_ok = wait_within(&mut child, timeout)?;
    let (bytes, truncated) = reader.join().map_err(|_| DIFF_FAILED_ERROR.to_string())?;
    if !status_ok && !truncated {
        return Err(DIFF_FAILED_ERROR.to_string());
    }
    let mut text = String::from_utf8_lossy(&bytes).into_owned();
    if truncated {
        text.push_str(TRUNCATION_NOTE);
    }
    Ok(text)
}

fn read_capped(mut source: impl Read, max_bytes: usize) -> (Vec<u8>, bool) {
    let mut buffer = Vec::new();
    let limit = u64::try_from(max_bytes + 1).unwrap_or(u64::MAX);
    source.by_ref().take(limit).read_to_end(&mut buffer).ok();
    let truncated = buffer.len() > max_bytes;
    buffer.truncate(max_bytes);
    (buffer, truncated)
}

fn wait_within(child: &mut Child, timeout: Duration) -> Result<bool, String> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            return Ok(status.success());
        }
        if Instant::now() >= deadline {
            child.kill().ok();
            child.wait().ok();
            return Err(DIFF_TIMEOUT_ERROR.to_string());
        }
        thread::sleep(POLL_INTERVAL);
    }
}
