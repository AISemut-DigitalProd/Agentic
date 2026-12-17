use super::spec::{CPU_LIMIT, MEMORY_LIMIT_MB, SandboxSpec, WORK_MOUNT};

pub const DOCKER: &str = "docker";
pub const DEFAULT_DOCKER_IMAGE: &str = "python:3.11-slim";
const HARDENING: [&str; 13] = [
    "--rm",
    "--init",
    "--read-only",
    "--pids-limit",
    "64",
    "--cap-drop",
    "ALL",
    "--security-opt",
    "no-new-privileges",
    "--tmpfs",
    "/tmp:rw,nosuid,size=64m",
    "--network",
    "none",
];

pub fn docker_args(spec: &SandboxSpec, name: &str, user: Option<&str>) -> Vec<String> {
    let mut args: Vec<String> = ["run", "--name", name, "-i"]
        .iter()
        .chain(HARDENING.iter())
        .map(|word| word.to_string())
        .collect();
    args.extend([
        "--memory".to_string(),
        format!("{MEMORY_LIMIT_MB}m"),
        "--memory-swap".to_string(),
        format!("{MEMORY_LIMIT_MB}m"),
        "--cpus".to_string(),
        CPU_LIMIT.to_string(),
    ]);
    if let Some(user) = user {
        args.extend(["--user".to_string(), user.to_string()]);
    }
    args.extend([
        "-v".to_string(),
        format!("{}:{WORK_MOUNT}", spec.work_dir.display()),
    ]);
    for mount in &spec.read_only {
        args.extend([
            "-v".to_string(),
            format!("{}:{}:ro", mount.host.display(), mount.guest),
        ]);
    }
    args.extend(["-w".to_string(), WORK_MOUNT.to_string()]);
    args.extend(["-e".to_string(), format!("HOME={WORK_MOUNT}")]);
    for (key, value) in &spec.env {
        args.extend(["-e".to_string(), format!("{key}={value}")]);
    }
    args.push(image(spec).to_string());
    args.extend([
        "timeout".to_string(),
        "-s".to_string(),
        "KILL".to_string(),
        spec.timeout.as_secs().to_string(),
    ]);
    args.extend(spec.argv.iter().cloned());
    args
}

fn image(spec: &SandboxSpec) -> &str {
    if spec.docker_image.trim().is_empty() {
        DEFAULT_DOCKER_IMAGE
    } else {
        spec.docker_image.trim()
    }
}
