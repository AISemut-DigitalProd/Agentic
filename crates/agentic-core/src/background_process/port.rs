use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Running,
    Exited(Option<i32>),
}

pub trait BackgroundProcess: Send {
    fn read_new_output(&mut self) -> String;
    fn state(&mut self) -> ProcessState;
    fn kill(&mut self);
}

pub trait ProcessLauncher: Send + Sync {
    fn launch(
        &self,
        command: &str,
        work_dir: PathBuf,
    ) -> Result<Box<dyn BackgroundProcess>, String>;
}
