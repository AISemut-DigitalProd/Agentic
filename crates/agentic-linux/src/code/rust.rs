use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use agentic_core::code::{CancelFlag, MAX_SOURCE_BYTES, RUST_MAX_TIMEOUT, helper_failure};
use serde_json::{Value, json};

use super::scratch::Scratch;
use super::toolchain::{Toolchain, find_toolchain};
use crate::sandbox::{SandboxMode, SandboxOutput, SandboxSpec, WORK_MOUNT, run_sandboxed};

pub const RUST_DOCKER_IMAGE: &str = "rust:1-slim";
const MAX_OUTPUT_BYTES: usize = 12 * 1024;
const TRUNCATED: &str = "\n[output truncated]";
const MANIFEST: &str =
    "[package]\nname = \"helper\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n";
const BUSY: &str = "Another helper is running.";
const SIZE_ERROR: &str = "Provide a program and at most 64 KiB each of source and input.";
const TIMED_OUT: &str = "Helper timed out.";
static SINGLE_HELPER: Mutex<()> = Mutex::new(());

pub fn execute_rust(
    mode: SandboxMode,
    code: &str,
    input: &str,
    timeout_secs: u64,
    cancel: &CancelFlag,
) -> Value {
    let Ok(_guard) = SINGLE_HELPER.try_lock() else {
        return helper_failure("setup", BUSY);
    };
    if code.trim().is_empty() || code.len() > MAX_SOURCE_BYTES || input.len() > MAX_SOURCE_BYTES {
        return helper_failure("setup", SIZE_ERROR);
    }
    compile_and_run(mode, code, input, timeout_secs, cancel)
        .unwrap_or_else(|error| helper_failure("setup", &error))
}

fn compile_and_run(
    mode: SandboxMode,
    code: &str,
    input: &str,
    timeout_secs: u64,
    cancel: &CancelFlag,
) -> Result<Value, String> {
    let toolchain = match mode {
        SandboxMode::Bwrap | SandboxMode::Seatbelt => Some(find_toolchain()?),
        SandboxMode::Docker => None,
    };
    let scratch = Scratch::new()?;
    write_project(&scratch.0, code)?;
    let deadline = Instant::now() + Duration::from_secs(timeout_secs.clamp(1, RUST_MAX_TIMEOUT));
    let build = stage_spec(mode, &scratch.0, build_argv(toolchain.as_ref()), deadline)?
        .with_cancel(cancel);
    let compiled = stage_result(
        "compile",
        &run_sandboxed(mode, &with_toolchain(build, toolchain.as_ref())),
    );
    if compiled["status"] != "success" || cancel.is_cancelled() {
        return Ok(compiled);
    }
    let binary = format!("{}/target/debug/helper", work_root(mode, &scratch.0));
    let run = stage_spec(mode, &scratch.0, vec![binary], deadline)?
        .with_stdin(input)
        .with_cancel(cancel);
    Ok(stage_result("run", &run_sandboxed(mode, &run)))
}

fn work_root(mode: SandboxMode, root: &Path) -> String {
    if mode == SandboxMode::Seatbelt {
        root.to_string_lossy().into_owned()
    } else {
        WORK_MOUNT.to_string()
    }
}

fn write_project(root: &Path, code: &str) -> Result<(), String> {
    fs::create_dir_all(root.join("src")).map_err(|error| error.to_string())?;
    fs::write(root.join("Cargo.toml"), MANIFEST).map_err(|error| error.to_string())?;
    fs::write(root.join("src/main.rs"), code).map_err(|error| error.to_string())
}

fn build_argv(toolchain: Option<&Toolchain>) -> Vec<String> {
    let cargo = toolchain
        .map(|toolchain| toolchain.cargo.to_string_lossy().into_owned())
        .unwrap_or_else(|| "cargo".to_string());
    vec![cargo, "build".into(), "--offline".into(), "--quiet".into()]
}

fn stage_spec(
    mode: SandboxMode,
    root: &Path,
    argv: Vec<String>,
    deadline: Instant,
) -> Result<SandboxSpec, String> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(TIMED_OUT.into());
    }
    let base = work_root(mode, root);
    let spec = SandboxSpec::new(argv, root.to_path_buf(), remaining.as_secs().max(1))
        .with_env("CARGO_HOME", &format!("{base}/.cargo-home"))
        .with_env("CARGO_TARGET_DIR", &format!("{base}/target"))
        .with_docker_image(RUST_DOCKER_IMAGE);
    Ok(spec)
}

fn with_toolchain(spec: SandboxSpec, toolchain: Option<&Toolchain>) -> SandboxSpec {
    let Some(toolchain) = toolchain else {
        return spec;
    };
    let sysroot = toolchain.sysroot.to_string_lossy().into_owned();
    spec.with_mount(toolchain.sysroot.clone(), &sysroot)
        .with_env("RUSTC", &toolchain.rustc.to_string_lossy())
}

fn stage_result(stage: &str, output: &SandboxOutput) -> Value {
    if output.timed_out {
        return json!({"status": "error", "stage": stage, "timed_out": true, "stderr": TIMED_OUT});
    }
    json!({
        "status": if output.success() { "success" } else { "error" },
        "stage": stage,
        "stdout": capped(&output.stdout),
        "stderr": capped(&output.stderr),
        "exit_code": output.exit_code,
        "timed_out": false
    })
}

fn capped(text: &str) -> String {
    if text.len() <= MAX_OUTPUT_BYTES {
        return text.to_string();
    }
    let mut end = MAX_OUTPUT_BYTES;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{TRUNCATED}", &text[..end])
}
