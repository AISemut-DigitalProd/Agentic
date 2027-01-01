use std::path::PathBuf;
use std::time::Duration;

use agentic_linux::sandbox::{
    Availability, MODE_HELP, SandboxMode, SandboxSpec, bwrap_args, clamp_timeout, docker_args,
    resolve_mode, run_sandboxed, scope_args,
};

fn spec() -> SandboxSpec {
    SandboxSpec::new(
        vec!["python3".into(), "-c".into(), "print(1)".into()],
        PathBuf::from("/data/ws"),
        30,
    )
    .with_mount(PathBuf::from("/data/helpers"), "/shared")
    .with_env("PYTHONDONTWRITEBYTECODE", "1")
}

fn window(args: &[String], flag: &str, value: &str) -> bool {
    args.windows(2)
        .any(|pair| pair[0] == flag && pair[1] == value)
}

#[test]
fn timeouts_are_clamped_between_one_and_one_hundred_twenty_seconds() {
    assert_eq!(clamp_timeout(0), Duration::from_secs(1));
    assert_eq!(clamp_timeout(45), Duration::from_secs(45));
    assert_eq!(clamp_timeout(999), Duration::from_secs(120));
}

#[test]
fn docker_runs_without_network_with_memory_and_cpu_caps() {
    let args = docker_args(&spec(), "agentic-sandbox-1", Some("1000:1000"));
    assert!(window(&args, "--network", "none"));
    assert!(window(&args, "--memory", "512m"));
    assert!(window(&args, "--memory-swap", "512m"));
    assert!(window(&args, "--cpus", "1"));
    assert!(window(&args, "--user", "1000:1000"));
    assert!(window(&args, "-v", "/data/ws:/workspace"));
    assert!(window(&args, "-v", "/data/helpers:/shared:ro"));
    assert!(args.contains(&"--rm".to_string()));
    assert!(args.contains(&"--init".to_string()));
    assert!(args.contains(&"python:3.11-slim".to_string()));
    assert_eq!(
        &args[args.len() - 7..args.len() - 3],
        ["timeout", "-s", "KILL", "30"]
    );
}

#[test]
fn bwrap_unshares_everything_and_binds_only_the_workspace_writable() {
    let args = bwrap_args(&spec());
    assert!(args.contains(&"--unshare-all".to_string()));
    assert!(args.contains(&"--clearenv".to_string()));
    assert!(args.contains(&"--die-with-parent".to_string()));
    let binds: Vec<_> = args
        .windows(3)
        .filter(|triple| triple[0] == "--bind")
        .map(|triple| (triple[1].clone(), triple[2].clone()))
        .collect();
    assert_eq!(binds, [("/data/ws".to_string(), "/workspace".to_string())]);
    assert!(
        args.windows(3)
            .any(|triple| triple == ["--ro-bind", "/data/helpers", "/shared"])
    );
    assert_eq!(&args[args.len() - 4..], ["--", "python3", "-c", "print(1)"]);
}

#[test]
fn systemd_scope_caps_memory_and_one_cpu() {
    let args = scope_args();
    assert!(window(&args, "-p", "MemoryMax=512M"));
    assert!(window(&args, "-p", "CPUQuota=100%"));
}

#[test]
fn auto_mode_prefers_bwrap_then_docker_and_never_runs_unsandboxed() {
    let both = Availability {
        seatbelt: false,
        bwrap: true,
        docker: true,
    };
    let docker_only = Availability {
        seatbelt: false,
        bwrap: false,
        docker: true,
    };
    let none = Availability {
        seatbelt: false,
        bwrap: false,
        docker: false,
    };
    assert_eq!(resolve_mode("auto", both), Ok(SandboxMode::Bwrap));
    assert_eq!(resolve_mode("", docker_only), Ok(SandboxMode::Docker));
    assert_eq!(resolve_mode("auto", none), Err(MODE_HELP.to_string()));
    assert_eq!(resolve_mode("docker", none), Ok(SandboxMode::Docker));
    assert!(resolve_mode("host", both).is_err());
}

#[test]
fn missing_workspace_or_program_fails_before_spawning() {
    let missing = SandboxSpec::new(vec!["true".into()], PathBuf::from("/nonexistent/ws"), 5);
    let output = run_sandboxed(SandboxMode::Bwrap, &missing);
    assert_eq!(output.stderr, "Invalid workspace directory.");
    let empty = SandboxSpec::new(Vec::new(), std::env::temp_dir(), 5);
    assert_eq!(
        run_sandboxed(SandboxMode::Docker, &empty).stderr,
        "Nothing to run."
    );
}
