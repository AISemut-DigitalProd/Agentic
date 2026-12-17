use std::process::{Command, Stdio};
use std::sync::OnceLock;

use super::spec::{CPU_LIMIT, MEMORY_LIMIT_MB};

const SYSTEMD_RUN: &str = "systemd-run";
const PRLIMIT: &str = "prlimit";
const BYTES_PER_MB: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limiter {
    SystemdScope,
    AddressSpace,
}

pub fn limiter() -> Limiter {
    static LIMITER: OnceLock<Limiter> = OnceLock::new();
    *LIMITER.get_or_init(|| {
        if systemd_scope_works() {
            Limiter::SystemdScope
        } else {
            Limiter::AddressSpace
        }
    })
}

pub fn limited_command(limiter: Limiter, program: &str, args: &[String]) -> Command {
    let mut command = match limiter {
        Limiter::SystemdScope => {
            let mut command = Command::new(SYSTEMD_RUN);
            command.args(scope_args());
            command
        }
        Limiter::AddressSpace => {
            let mut command = Command::new(PRLIMIT);
            command.arg(format!("--as={}", MEMORY_LIMIT_MB * BYTES_PER_MB));
            command.arg("--");
            command
        }
    };
    command.arg(program).args(args);
    command
}

pub fn scope_args() -> Vec<String> {
    vec![
        "--user".to_string(),
        "--scope".to_string(),
        "--quiet".to_string(),
        "--collect".to_string(),
        "-p".to_string(),
        format!("MemoryMax={MEMORY_LIMIT_MB}M"),
        "-p".to_string(),
        "MemorySwapMax=0".to_string(),
        "-p".to_string(),
        format!("CPUQuota={}%", CPU_LIMIT * 100),
    ]
}

fn systemd_scope_works() -> bool {
    Command::new(SYSTEMD_RUN)
        .args(scope_args())
        .arg("true")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}
