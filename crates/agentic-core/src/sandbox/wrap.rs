use std::path::{Path, PathBuf};

pub const BWRAP: &str = "bwrap";
const HOME_READ_ONLY: [&str; 9] = [
    ".npm",
    ".cache",
    ".local/bin",
    ".local/share/uv",
    ".cargo/bin",
    ".nvm",
    ".volta",
    ".bun",
    ".config/uv",
];
const BASE_FLAGS: [&str; 10] = [
    "--ro-bind",
    "/",
    "/",
    "--dev",
    "/dev",
    "--proc",
    "/proc",
    "--tmpfs",
    "/tmp",
    "--die-with-parent",
];

pub struct WrapSpec {
    pub cwd: PathBuf,
    pub writable: Vec<PathBuf>,
    pub home: Option<PathBuf>,
    pub hidden: Vec<PathBuf>,
    pub network: bool,
}

pub fn wrap_argv(argv: &[String], spec: &WrapSpec) -> Vec<String> {
    let mut args: Vec<String> = vec![BWRAP.into()];
    args.extend(BASE_FLAGS.map(String::from));
    args.extend(["--unshare-pid".into(), "--unshare-ipc".into()]);
    if !spec.network {
        args.push("--unshare-net".into());
    }
    if let Some(home) = &spec.home {
        push_home(&mut args, home);
    }
    for dir in std::iter::once(&spec.cwd).chain(&spec.writable) {
        push_path(&mut args, "--bind", dir, dir);
    }
    for dir in spec.hidden.iter().filter(|dir| dir.exists()) {
        args.extend(["--tmpfs".into(), display(dir)]);
    }
    args.extend(["--chdir".into(), display(&spec.cwd), "--".into()]);
    args.extend_from_slice(argv);
    args
}

fn push_home(args: &mut Vec<String>, home: &Path) {
    args.extend(["--tmpfs".into(), display(home)]);
    for relative in HOME_READ_ONLY {
        let path = home.join(relative);
        push_path(args, "--ro-bind-try", &path, &path);
    }
}

fn push_path(args: &mut Vec<String>, flag: &str, host: &Path, guest: &Path) {
    args.extend([flag.into(), display(host), display(guest)]);
}

fn display(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
