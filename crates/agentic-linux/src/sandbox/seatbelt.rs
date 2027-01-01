use std::path::Path;
use std::process::Command;

use super::spec::SandboxSpec;

pub const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

pub fn seatbelt_available() -> bool {
    #[cfg(target_os = "macos")]
    {
        Path::new(SANDBOX_EXEC).is_file()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

pub fn seatbelt_profile(spec: &SandboxSpec) -> String {
    let work = canonical_str(&spec.work_dir);
    let mut lines = vec![
        "(version 1)".to_string(),
        "(deny default)".to_string(),
        "(allow process-exec)".to_string(),
        "(allow process-fork)".to_string(),
        "(allow signal (target self))".to_string(),
        "(allow sysctl-read)".to_string(),
        "(allow mach-lookup)".to_string(),
        "(allow file-read-metadata)".to_string(),
        "(allow file-read-data (literal \"/\"))".to_string(),
        "(allow file-map-executable)".to_string(),
        "(allow file-read* (subpath \"/usr\"))".to_string(),
        "(allow file-read* (subpath \"/bin\"))".to_string(),
        "(allow file-read* (subpath \"/sbin\"))".to_string(),
        "(allow file-read* (subpath \"/System\"))".to_string(),
        "(allow file-read* (subpath \"/Library\"))".to_string(),
        "(allow file-read* (subpath \"/opt/homebrew\"))".to_string(),
        "(allow file-read* (subpath \"/Applications/Xcode.app\"))".to_string(),
        "(allow file-read* (subpath \"/private/etc\"))".to_string(),
        "(allow file-read* (subpath \"/private/var/select\"))".to_string(),
        "(allow file-read* (subpath \"/dev\"))".to_string(),
        "(allow file-write* (literal \"/dev/null\"))".to_string(),
        "(allow file-write* (literal \"/dev/zero\"))".to_string(),
        "(allow file-read* file-write* (subpath \"/private/tmp\"))".to_string(),
        "(allow file-read* file-write* (subpath \"/tmp\"))".to_string(),
        format!("(allow file-read* file-write* (subpath \"{}\"))", escape(&work)),
    ];
    for mount in &spec.read_only {
        if mount.host.exists() {
            let host = canonical_str(&mount.host);
            lines.push(format!("(allow file-read* (subpath \"{}\"))", escape(&host)));
        }
    }
    lines.join("\n")
}

pub fn seatbelt_command(spec: &SandboxSpec) -> Command {
    let profile = seatbelt_profile(spec);
    let mut command = Command::new(SANDBOX_EXEC);
    command.args(["-p", &profile]);
    command.args(&spec.argv);
    command.current_dir(&spec.work_dir);
    command.env_clear();
    command.env("PATH", "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin");
    command.env("HOME", &spec.work_dir);
    command.env("TMPDIR", "/tmp");
    command.env("LANG", "en_US.UTF-8");
    for (key, value) in &spec.env {
        command.env(key, value);
    }
    command
}

fn canonical_str(path: &Path) -> String {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .into_owned()
}

fn escape(raw: &str) -> String {
    raw.replace('\\', "\\\\").replace('"', "\\\"")
}
