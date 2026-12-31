mod background;
mod prelude;
mod process;

use std::path::PathBuf;

use agentic_core::code::CancelFlag;
use agentic_core::script_rpc::{ScriptLauncher, ScriptProcess};

pub use background::LinuxProcessLauncher;
pub use prelude::{python_program, shell_program};
pub use process::LinuxScriptProcess;

#[derive(Debug, Default, Clone, Copy)]
pub struct LinuxScriptLauncher;

impl LinuxScriptLauncher {
    pub fn new() -> Self {
        Self
    }
}

impl ScriptLauncher for LinuxScriptLauncher {
    fn launch(
        &self,
        work_dir: PathBuf,
        timeout_secs: u64,
        cancel: &CancelFlag,
    ) -> Box<dyn ScriptProcess + Send> {
        Box::new(LinuxScriptProcess::new(
            work_dir,
            timeout_secs,
            cancel.clone(),
        ))
    }
}
