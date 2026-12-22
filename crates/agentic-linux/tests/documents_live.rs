use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use agentic_core::documents::ArchiveReader;
use agentic_linux::documents::UnzipArchive;

fn tool_available(binary: &str) -> bool {
    Command::new(binary)
        .arg("-v")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

fn build_zip(dir: &Path) -> std::path::PathBuf {
    fs::write(dir.join("hello.txt"), "hello archive").unwrap();
    let archive = dir.join("sample.zip");
    let status = Command::new("zip")
        .current_dir(dir)
        .args(["-q", "sample.zip", "hello.txt"])
        .status()
        .unwrap();
    assert!(status.success());
    archive
}

#[test]
fn unzip_adapter_lists_and_reads_entries() {
    if !tool_available("zip") || !tool_available("unzip") {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let archive = build_zip(dir.path());
    let reader = UnzipArchive;
    assert_eq!(reader.entry_names(&archive).unwrap(), vec!["hello.txt"]);
    assert_eq!(
        reader.read_entry(&archive, "hello.txt").unwrap(),
        "hello archive"
    );
}

#[test]
fn unzip_adapter_reports_unreadable_archives() {
    if !tool_available("unzip") {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("absent.zip");
    let error = UnzipArchive.entry_names(&missing).unwrap_err();
    assert!(error.contains("unzip failed"));
}
