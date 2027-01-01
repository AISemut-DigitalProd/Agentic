use std::path::Path;

use agentic_core::code::{CancelFlag, MAX_SOURCE_BYTES, code_failure};
use agentic_core::files::{generated_since, snapshot};
use serde_json::{Value, json};

use crate::sandbox::{
    DEFAULT_DOCKER_IMAGE, SandboxMode, SandboxOutput, SandboxSpec, WORK_MOUNT, run_sandboxed,
};

pub const SHARED_MOUNT: &str = "/shared";
const HELPERS_MOUNT: &str = "/shared/pyhelpers";
const PYTHON: &str = "python3";
const SOURCE_SIZE_ERROR: &str = "Python source must contain between 1 byte and 64 KiB.";

pub fn python_prelude() -> String {
    let roots = json!([WORK_MOUNT, SHARED_MOUNT, HELPERS_MOUNT]);
    format!("import sys\nsys.path.extend({roots})\n")
}

pub fn python_prelude_for(mode: SandboxMode, work_dir: &Path, shared_dir: &Path) -> String {
    let roots = if mode == SandboxMode::Seatbelt {
        let helpers = shared_dir.join("pyhelpers");
        json!([
            work_dir.to_string_lossy(),
            shared_dir.to_string_lossy(),
            helpers.to_string_lossy()
        ])
    } else {
        json!([WORK_MOUNT, SHARED_MOUNT, HELPERS_MOUNT])
    };
    format!("import sys\nsys.path.extend({roots})\n")
}

pub fn execute_python(
    mode: SandboxMode,
    work_dir: &Path,
    shared_dir: &Path,
    code: &str,
    timeout_secs: u64,
    cancel: &CancelFlag,
) -> Value {
    if code.trim().is_empty() || code.len() > MAX_SOURCE_BYTES {
        return code_failure(SOURCE_SIZE_ERROR);
    }
    let argv = vec![
        PYTHON.to_string(),
        "-I".into(),
        "-B".into(),
        "-c".into(),
        format!("{}{code}", python_prelude_for(mode, work_dir, shared_dir)),
    ];
    let spec = SandboxSpec::new(argv, work_dir.to_path_buf(), timeout_secs)
        .with_mount(shared_dir.to_path_buf(), SHARED_MOUNT)
        .with_docker_image(DEFAULT_DOCKER_IMAGE)
        .with_cancel(cancel);
    let before = snapshot(work_dir);
    let output = run_sandboxed(mode, &spec);
    python_result(&output, generated_since(&before, work_dir), work_dir)
}

fn python_result(output: &SandboxOutput, generated: Vec<Value>, work_dir: &Path) -> Value {
    json!({
        "status": if output.success() { "success" } else { "error" },
        "stdout": output.stdout,
        "stderr": output.stderr,
        "exit_code": output.exit_code,
        "timed_out": output.timed_out,
        "generated_files": generated,
        "workspace": work_dir.to_string_lossy()
    })
}
