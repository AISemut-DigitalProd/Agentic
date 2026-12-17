#[path = "support/file_support.rs"]
mod file_support;

use std::fs;
use std::os::unix::fs::symlink;

use file_support::FileSandbox;

#[test]
fn session_ids_are_sanitized_into_their_own_folder() {
    let sandbox = FileSandbox::new();
    let dir = sandbox.tools.session_dir("../run 1").unwrap();
    assert_eq!(dir.file_name().unwrap(), "---run-1");
    assert!(dir.starts_with(sandbox.tools.sessions.canonicalize().unwrap()));
    assert!(!dir.starts_with(sandbox.home()));
    let fallback = sandbox.tools.session_dir("///").unwrap();
    assert_eq!(fallback.file_name().unwrap(), "default");
}

#[test]
fn preview_numbers_lines_and_reports_remaining() {
    let sandbox = FileSandbox::new();
    let dir = sandbox.tools.session_dir("s1").unwrap();
    fs::write(dir.join("data.csv"), "a\nb\nc\nd").unwrap();
    let preview = sandbox
        .tools
        .read_file_preview("s1", "data.csv", 2)
        .unwrap();
    assert_eq!(preview, "1: a\n2: b\n… (2 more lines)\n");
}

#[test]
fn preview_rejects_traversal_binary_and_symlink() {
    let sandbox = FileSandbox::new();
    let dir = sandbox.tools.session_dir("s1").unwrap();
    fs::write(dir.join("blob.bin"), [0u8, 1, 2]).unwrap();
    symlink(sandbox.outside(), dir.join("out")).unwrap();
    let traversal = sandbox
        .tools
        .read_file_preview("s1", "../x", 5)
        .unwrap_err();
    assert_eq!(
        traversal,
        "Access denied: path must stay inside the workspace."
    );
    let binary = sandbox
        .tools
        .read_file_preview("s1", "blob.bin", 5)
        .unwrap_err();
    assert_eq!(binary, "blob.bin looks like a binary file.");
    let link = sandbox
        .tools
        .read_file_preview("s1", "out/secret.txt", 5)
        .unwrap_err();
    assert_eq!(
        link,
        "Access denied: symbolic links are unsupported in the workspace."
    );
}

#[test]
fn workspace_listing_reports_paths_and_sizes() {
    let sandbox = FileSandbox::new();
    let dir = sandbox.tools.session_dir("s1").unwrap();
    fs::create_dir_all(dir.join("out/__pycache__")).unwrap();
    fs::write(dir.join("out/chart.png"), "12345").unwrap();
    fs::write(dir.join("out/__pycache__/x.pyc"), "1").unwrap();
    let files = sandbox.tools.list_workspace_files("s1");
    assert_eq!(files.len(), 1);
    assert_eq!(files[0]["path"], "out/chart.png");
    assert_eq!(files[0]["bytes"], 5);
}
