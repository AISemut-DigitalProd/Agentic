use std::fs;
use std::path::PathBuf;
use std::process::Command;

use agentic_core::sandbox::{
    LaunchEnv, Origin, SandboxConfig, WrapSpec, bwrap_available, launch_argv, wrap_argv,
};
use serde_json::json;

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn spec(network: bool, hidden: Vec<PathBuf>) -> WrapSpec {
    WrapSpec {
        cwd: PathBuf::from("/work"),
        writable: Vec::new(),
        home: Some(PathBuf::from("/home/user")),
        hidden,
        network,
    }
}

fn launch_env(bwrap_available: bool) -> LaunchEnv {
    LaunchEnv {
        bwrap_available,
        home: Some(PathBuf::from("/home/user")),
        hidden: Vec::new(),
    }
}

fn contains_pair(args: &[String], first: &str, second: &str) -> bool {
    args.windows(2)
        .any(|pair| pair[0] == first && pair[1] == second)
}

#[test]
fn wrapped_argv_makes_cwd_writable_and_ends_with_command() {
    let args = wrap_argv(&words(&["npx", "server"]), &spec(true, Vec::new()));
    assert_eq!(args[0], "bwrap");
    assert!(args.windows(3).any(|w| w == ["--bind", "/work", "/work"]));
    assert!(contains_pair(&args, "--tmpfs", "/home/user"));
    assert!(contains_pair(&args, "--chdir", "/work"));
    assert!(args.contains(&"--die-with-parent".to_string()));
    assert!(args.contains(&"--unshare-pid".to_string()));
    assert!(args.contains(&"--unshare-ipc".to_string()));
    assert_eq!(&args[args.len() - 3..], ["--", "npx", "server"]);
}

#[test]
fn network_is_unshared_only_when_disabled() {
    let shared = wrap_argv(&words(&["true"]), &spec(true, Vec::new()));
    let isolated = wrap_argv(&words(&["true"]), &spec(false, Vec::new()));
    assert!(!shared.contains(&"--unshare-net".to_string()));
    assert!(isolated.contains(&"--unshare-net".to_string()));
}

#[test]
fn existing_app_dir_is_hidden_after_other_mounts() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing");
    let args = wrap_argv(
        &words(&["true"]),
        &spec(true, vec![dir.path().to_path_buf(), missing.clone()]),
    );
    let hide = args
        .iter()
        .position(|arg| arg == dir.path().to_str().unwrap())
        .unwrap();
    assert_eq!(args[hide - 1], "--tmpfs");
    assert!(hide > args.iter().position(|arg| arg == "--bind").unwrap());
    assert!(!args.contains(&missing.to_string_lossy().into_owned()));
}

#[test]
fn default_follows_origin() {
    let argv = words(&["server"]);
    let cwd = PathBuf::from("/work");
    let config = SandboxConfig::default();
    let global = launch_argv(
        argv.clone(),
        Origin::Global,
        config,
        &cwd,
        &launch_env(true),
    );
    let project = launch_argv(
        argv.clone(),
        Origin::Project,
        config,
        &cwd,
        &launch_env(true),
    );
    assert_eq!(global.unwrap(), argv);
    assert_eq!(project.unwrap()[0], "bwrap");
}

#[test]
fn explicit_flag_overrides_origin_default() {
    let argv = words(&["server"]);
    let cwd = PathBuf::from("/work");
    let on = SandboxConfig::parse(&json!({ "sandbox": true }));
    let off = SandboxConfig::parse(&json!({ "sandbox": false }));
    let global_on = launch_argv(argv.clone(), Origin::Global, on, &cwd, &launch_env(true));
    let project_off = launch_argv(argv.clone(), Origin::Project, off, &cwd, &launch_env(false));
    assert_eq!(global_on.unwrap()[0], "bwrap");
    assert_eq!(project_off.unwrap(), argv);
}

#[test]
fn missing_bwrap_refuses_instead_of_running_unsandboxed() {
    let argv = words(&["server"]);
    let cwd = PathBuf::from("/work");
    let explicit = SandboxConfig::parse(&json!({ "sandbox": true }));
    let project = launch_argv(
        argv.clone(),
        Origin::Project,
        SandboxConfig::default(),
        &cwd,
        &launch_env(false),
    );
    let global = launch_argv(argv, Origin::Global, explicit, &cwd, &launch_env(false));
    assert!(project.unwrap_err().contains("bubblewrap"));
    assert!(global.unwrap_err().contains("bubblewrap"));
}

#[test]
fn network_option_is_parsed() {
    let config = SandboxConfig::parse(&json!({ "sandbox": true, "sandbox_network": false }));
    assert_eq!(config.requested, Some(true));
    assert!(!config.network);
}

#[test]
fn sandbox_hides_app_data_dir_but_keeps_cwd_writable() {
    if !bwrap_available() {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let secret_dir = root.path().join("app-data");
    let work_dir = root.path().join("work");
    fs::create_dir_all(&secret_dir).unwrap();
    fs::create_dir_all(&work_dir).unwrap();
    fs::write(secret_dir.join("secrets.json"), "key").unwrap();
    let wrap = WrapSpec {
        cwd: work_dir.clone(),
        writable: Vec::new(),
        home: None,
        hidden: vec![secret_dir.clone()],
        network: false,
    };
    let script = format!(
        "cat {}/secrets.json && exit 3; echo ok > written.txt",
        secret_dir.display()
    );
    let args = wrap_argv(&words(&["sh", "-c", &script]), &wrap);
    let status = Command::new(&args[0]).args(&args[1..]).status().unwrap();
    assert!(status.success());
    assert_eq!(
        fs::read_to_string(work_dir.join("written.txt")).unwrap(),
        "ok\n"
    );
}
