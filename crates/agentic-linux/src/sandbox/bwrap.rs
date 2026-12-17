use std::path::Path;

use super::spec::{SandboxSpec, WORK_MOUNT};

pub const BWRAP: &str = "bwrap";
const SANDBOX_PATH: &str = "/usr/local/bin:/usr/bin:/bin";
const SYSTEM_LINKS: [(&str, &str); 4] = [
    ("usr/lib", "/lib"),
    ("usr/lib64", "/lib64"),
    ("usr/bin", "/bin"),
    ("usr/sbin", "/sbin"),
];
const OPTIONAL_SYSTEM_FILES: [&str; 3] = ["/etc/ld.so.cache", "/etc/alternatives", "/etc/ssl"];
const ISOLATION_FLAGS: [&str; 4] = [
    "--unshare-all",
    "--die-with-parent",
    "--new-session",
    "--clearenv",
];

pub fn bwrap_args(spec: &SandboxSpec) -> Vec<String> {
    let mut args = Args::default();
    args.push_all(&["--ro-bind", "/usr", "/usr"]);
    for (target, link) in SYSTEM_LINKS {
        args.push_all(&["--symlink", target, link]);
    }
    for file in OPTIONAL_SYSTEM_FILES {
        args.push_all(&["--ro-bind-try", file, file]);
    }
    args.push_all(&["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
    args.push_all(&ISOLATION_FLAGS);
    args.bind("--bind", &spec.work_dir, WORK_MOUNT);
    for mount in &spec.read_only {
        args.bind("--ro-bind", &mount.host, &mount.guest);
    }
    args.push_all(&["--chdir", WORK_MOUNT]);
    args.push_all(&["--setenv", "PATH", SANDBOX_PATH]);
    args.push_all(&["--setenv", "HOME", WORK_MOUNT]);
    args.push_all(&["--setenv", "TMPDIR", "/tmp"]);
    for (key, value) in &spec.env {
        args.push_all(&["--setenv", key, value]);
    }
    args.push("--");
    for word in &spec.argv {
        args.push(word);
    }
    args.0
}

#[derive(Default)]
struct Args(Vec<String>);

impl Args {
    fn push(&mut self, word: &str) {
        self.0.push(word.to_string());
    }

    fn push_all(&mut self, words: &[&str]) {
        for word in words {
            self.push(word);
        }
    }

    fn bind(&mut self, flag: &str, host: &Path, guest: &str) {
        self.push(flag);
        self.0.push(host.to_string_lossy().into_owned());
        self.push(guest);
    }
}
