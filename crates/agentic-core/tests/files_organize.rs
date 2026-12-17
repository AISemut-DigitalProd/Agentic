#[path = "support/file_support.rs"]
mod file_support;

use std::fs;
use std::os::unix::fs::symlink;

use file_support::FileSandbox;

fn seeded() -> FileSandbox {
    let sandbox = FileSandbox::new();
    let home = sandbox.home();
    fs::write(home.join("Downloads/old.txt"), "old").unwrap();
    fs::write(home.join("Documents/keep.txt"), "keep").unwrap();
    sandbox
}

#[test]
fn move_rename_copy_and_mkdir_stay_inside_roots() {
    let sandbox = seeded();
    let home = sandbox.home();
    let tools = &sandbox.tools;
    let moved = tools
        .organize_files("move", "Downloads/old.txt", "Documents/old.txt", false)
        .unwrap();
    assert!(moved.starts_with("Moved "), "{moved}");
    assert!(!home.join("Downloads/old.txt").exists());
    tools
        .organize_files("copy", "Documents/keep.txt", "Downloads/keep.txt", false)
        .unwrap();
    tools
        .organize_files(
            "RENAME",
            "Downloads/keep.txt",
            "Downloads/renamed.txt",
            false,
        )
        .unwrap();
    assert_eq!(
        fs::read_to_string(home.join("Downloads/renamed.txt")).unwrap(),
        "keep"
    );
    assert!(home.join("Documents/keep.txt").exists());
    let created = tools
        .organize_files("mkdir", "", "Downloads/new-folder", false)
        .unwrap();
    assert!(created.starts_with("Created folder "), "{created}");
    assert!(home.join("Downloads/new-folder").is_dir());
}

#[test]
fn existing_destination_needs_overwrite_and_folders_are_never_replaced() {
    let sandbox = seeded();
    let tools = &sandbox.tools;
    let refused = tools
        .organize_files("copy", "Documents/keep.txt", "Downloads/old.txt", false)
        .unwrap_err();
    assert!(refused.starts_with("Destination exists (pass overwrite:true)"));
    tools
        .organize_files("copy", "Documents/keep.txt", "Downloads/old.txt", true)
        .unwrap();
    let folder = tools
        .organize_files("copy", "Documents/keep.txt", "Downloads", true)
        .unwrap_err();
    assert_eq!(folder, "Refusing to overwrite a folder; choose a new name.");
}

#[test]
fn delete_traversal_and_symlinks_are_rejected() {
    let sandbox = seeded();
    let tools = &sandbox.tools;
    let delete = tools
        .organize_files("delete", "Documents/keep.txt", "Documents/x", false)
        .unwrap_err();
    assert_eq!(
        delete,
        "Unknown organize action 'delete' (move|copy|rename|mkdir)."
    );
    let traversal = tools
        .organize_files("move", "../outside/secret.txt", "Documents/s.txt", false)
        .unwrap_err();
    assert_eq!(traversal, "Access denied: '..' is not allowed.");
    symlink(sandbox.outside(), sandbox.home().join("Documents/linked")).unwrap();
    let linked = tools
        .organize_files("mkdir", "", "Documents/linked/new", false)
        .unwrap_err();
    assert_eq!(linked, "Access denied: symbolic links are not allowed.");
    let same = tools
        .organize_files("move", "Documents/keep.txt", "Documents/keep.txt", false)
        .unwrap_err();
    assert_eq!(same, "Source and destination are the same.");
}
