use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use agentic_core::background_process::{
    BackgroundProcess, OutputBuffer, ProcessLauncher, ProcessState,
};
use agentic_core::settings::AppPaths;

use super::prelude::{INLINE_FLAG, SHELL_PROGRAM};
use crate::sandbox::{
    APP_DIR_EXPOSED, Availability, BWRAP, MAX_TIMEOUT_SECS, MODE_HELP, SandboxSpec, bwrap_args,
    exposes_app_dirs, kill_group, limited_command, limiter,
};

const READ_CHUNK: usize = 4096;

type SharedBuffer = Arc<Mutex<OutputBuffer>>;

#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxProcessLauncher;

impl LinuxProcessLauncher {
    pub fn new() -> Self {
        Self
    }
}

impl ProcessLauncher for LinuxProcessLauncher {
    fn launch(
        &self,
        command: &str,
        work_dir: PathBuf,
    ) -> Result<Box<dyn BackgroundProcess>, String> {
        if !Availability::probe().bwrap {
            return Err(MODE_HELP.to_string());
        }
        let argv = vec![
            SHELL_PROGRAM.to_string(),
            INLINE_FLAG.to_string(),
            command.to_string(),
        ];
        let spec = SandboxSpec::new(argv, work_dir, MAX_TIMEOUT_SECS);
        if exposes_app_dirs(&spec, &AppPaths::from_env()) {
            return Err(APP_DIR_EXPOSED.to_string());
        }
        let mut child = limited_command(limiter(), BWRAP, &bwrap_args(&spec))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .spawn()
            .map_err(|error| error.to_string())?;
        let output = SharedBuffer::default();
        if let Some(stdout) = child.stdout.take() {
            pump(stdout, output.clone());
        }
        if let Some(stderr) = child.stderr.take() {
            pump(stderr, output.clone());
        }
        Ok(Box::new(LinuxBackgroundProcess {
            child,
            output,
            exit: None,
        }))
    }
}

fn pump(mut pipe: impl Read + Send + 'static, output: SharedBuffer) {
    thread::spawn(move || {
        let mut chunk = [0; READ_CHUNK];
        while let Ok(count) = pipe.read(&mut chunk) {
            if count == 0 {
                break;
            }
            output
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(&chunk[..count]);
        }
    });
}

struct LinuxBackgroundProcess {
    child: Child,
    output: SharedBuffer,
    exit: Option<Option<i32>>,
}

impl BackgroundProcess for LinuxBackgroundProcess {
    fn read_new_output(&mut self) -> String {
        self.output
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    fn state(&mut self) -> ProcessState {
        if self.exit.is_none()
            && let Ok(Some(status)) = self.child.try_wait()
        {
            self.exit = Some(status.code());
        }
        match self.exit {
            Some(code) => ProcessState::Exited(code),
            None => ProcessState::Running,
        }
    }

    fn kill(&mut self) {
        if self.state() == ProcessState::Running {
            kill_group(&mut self.child);
            self.exit = Some(None);
        }
    }
}

impl Drop for LinuxBackgroundProcess {
    fn drop(&mut self) {
        self.kill();
    }
}
