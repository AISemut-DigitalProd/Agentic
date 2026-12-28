use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_core::files::write_atomically;

const SCRIPT_MODE: u32 = 0o755;
const PERMISSION_MASK: u32 = 0o777;

#[test]
fn atomic_write_replaces_content_keeps_mode_and_leaves_no_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("run.sh");
    fs::write(&target, "old").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(SCRIPT_MODE)).unwrap();
    write_atomically(&target, b"new").unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "new");
    let mode = fs::metadata(&target).unwrap().permissions().mode();
    assert_eq!(mode & PERMISSION_MASK, SCRIPT_MODE);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn atomic_write_creates_a_new_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("notes.txt");
    write_atomically(&target, b"hello").unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "hello");
}
