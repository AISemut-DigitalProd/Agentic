use std::process::{Command, Stdio};
use std::sync::OnceLock;

use super::wrap::BWRAP;

const PROBE_ARGS: [&str; 7] = [
    "--ro-bind",
    "/",
    "/",
    "--unshare-all",
    "--die-with-parent",
    "--",
    "true",
];

pub fn bwrap_available() -> bool {
    static AVAILABLE: OnceLock<bool> = OnceLock::new();
    *AVAILABLE.get_or_init(|| {
        Command::new(BWRAP)
            .args(PROBE_ARGS)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    })
}
