use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use agentic_core::code::CancelFlag;
use agentic_core::script_rpc::ScriptProcess;
use agentic_core::settings::AppPaths;

use super::prelude::{
    INLINE_FLAG, PYTHON_FLAGS, PYTHON_PROGRAM, SHELL_PROGRAM, python_program, shell_program,
};
use crate::sandbox::{
    APP_DIR_EXPOSED, Availability, BWRAP, MODE_HELP, SandboxSpec, bwrap_args, exposes_app_dirs,
    kill_group, limited_command, limiter, seatbelt_command, spawn_reader,
};

const POLL_INTERVAL: Duration = Duration::from_millis(20);
const TIMEOUT_NOTICE: &str = "Script timed out after";
const CANCEL_NOTICE: &str = "Script was cancelled.";
const STDIN_CLOSED: &str = "script input is closed";

pub struct LinuxScriptProcess {
    work_dir: PathBuf,
    timeout_secs: u64,
    cancel: CancelFlag,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    lines: Option<Receiver<String>>,
    stderr: Option<JoinHandle<String>>,
    deadline: Instant,
    timed_out: bool,
    cancelled: bool,
}

impl LinuxScriptProcess {
    pub fn new(work_dir: PathBuf, timeout_secs: u64, cancel: CancelFlag) -> Self {
        Self {
            work_dir,
            timeout_secs,
            cancel,
            child: None,
            stdin: None,
            lines: None,
            stderr: None,
            deadline: Instant::now(),
            timed_out: false,
            cancelled: false,
        }
    }

    fn stop(&mut self) {
        self.stdin = None;
        if let Some(mut child) = self.child.take() {
            kill_group(&mut child);
        }
    }
}

fn argv(language: &str, source: &str) -> Result<Vec<String>, String> {
    match language {
        "python" => {
            let mut words = vec![PYTHON_PROGRAM.to_string()];
            words.extend(PYTHON_FLAGS.map(String::from));
            words.extend([INLINE_FLAG.to_string(), python_program(source)]);
            Ok(words)
        }
        "sh" => Ok(vec![
            SHELL_PROGRAM.to_string(),
            INLINE_FLAG.to_string(),
            shell_program(source),
        ]),
        other => Err(format!("unsupported script language '{other}'")),
    }
}

fn probe_local_sandbox() -> Availability {
    static AVAILABLE: OnceLock<Availability> = OnceLock::new();
    *AVAILABLE.get_or_init(Availability::probe)
}

fn spawn_line_reader(child: &mut Child) -> Option<Receiver<String>> {
    let stdout = child.stdout.take()?;
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    Some(receiver)
}

impl ScriptProcess for LinuxScriptProcess {
    fn spawn(&mut self, language: &str, source: &str) -> Result<(), String> {
        let avail = probe_local_sandbox();
        if !avail.seatbelt && !avail.bwrap {
            return Err(MODE_HELP.to_string());
        }
        let words = argv(language, source)?;
        let spec = SandboxSpec::new(words, self.work_dir.clone(), self.timeout_secs);
        if exposes_app_dirs(&spec, &AppPaths::from_env()) {
            return Err(APP_DIR_EXPOSED.to_string());
        }
        let mut command = if avail.seatbelt {
            seatbelt_command(&spec)
        } else {
            limited_command(limiter(), BWRAP, &bwrap_args(&spec))
        };
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|error| error.to_string())?;
        self.stdin = child.stdin.take();
        self.lines = spawn_line_reader(&mut child);
        self.stderr = child.stderr.take().map(spawn_reader);
        self.child = Some(child);
        self.deadline = Instant::now() + Duration::from_secs(self.timeout_secs);
        Ok(())
    }

    fn send_line(&mut self, line: &str) -> Result<(), String> {
        let stdin = self.stdin.as_mut().ok_or(STDIN_CLOSED)?;
        writeln!(stdin, "{line}")
            .and_then(|()| stdin.flush())
            .map_err(|error| error.to_string())
    }

    fn recv_line(&mut self) -> Option<String> {
        loop {
            if self.cancel.is_cancelled() {
                self.cancelled = true;
                self.stop();
                return None;
            }
            let remaining = self.deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                self.timed_out = true;
                self.stop();
                return None;
            }
            let lines = self.lines.as_ref()?;
            match lines.recv_timeout(remaining.min(POLL_INTERVAL)) {
                Ok(line) => return Some(line),
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    fn finish(&mut self) -> String {
        self.stop();
        let mut output = self
            .stderr
            .take()
            .and_then(|reader| reader.join().ok())
            .unwrap_or_default();
        if self.timed_out {
            output.push_str(&format!(
                "\n{TIMEOUT_NOTICE} {} seconds.",
                self.timeout_secs
            ));
        }
        if self.cancelled {
            output.push('\n');
            output.push_str(CANCEL_NOTICE);
        }
        output
    }
}
