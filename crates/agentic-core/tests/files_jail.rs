#[path = "support/file_support.rs"]
mod file_support;

use std::fs;
use std::os::unix::fs::symlink;

use file_support::FileSandbox;

#[test]
fn parent_traversal_is_rejected_in_workspace() {
    let sandbox = FileSandbox::new();
    let error = sandbox
        .tools
        .read_file("../secret.txt", None, None)
        .unwrap_err();
    assert_eq!(error, "Access denied: path must stay inside the workspace.");
    let error = sandbox.tools.write_file("a/../../x.txt", "x").unwrap_err();
    assert_eq!(error, "Access denied: path must stay inside the workspace.");
}

#[test]
fn absolute_path_outside_workspace_is_rejected() {
    let sandbox = FileSandbox::new();
    let outside = sandbox.outside().join("secret.txt");
    let error = sandbox
        .tools
        .read_file(outside.to_str().unwrap(), None, None)
        .unwrap_err();
    assert_eq!(
        error,
        "Access denied: path is outside the AISemut_Agentic workspace."
    );
}

#[test]
fn symlink_out_of_workspace_is_rejected() {
    let sandbox = FileSandbox::new();
    let outside = sandbox.outside();
    sandbox.tools.write_file("keep.txt", "ok").unwrap();
    symlink(&outside, sandbox.tools.workspace.join("escape")).unwrap();
    let error = sandbox
        .tools
        .read_file("escape/secret.txt", None, None)
        .unwrap_err();
    assert_eq!(
        error,
        "Access denied: symbolic links are unsupported in the workspace."
    );
}

#[test]
fn write_read_patch_round_trip_with_line_numbers() {
    let sandbox = FileSandbox::new();
    let saved = sandbox
        .tools
        .write_file("notes/a.txt", "satu\ndua\ntiga")
        .unwrap();
    assert!(saved.starts_with("Tersimpan "), "{saved}");
    assert!(saved.ends_with("(13 bytes)"), "{saved}");
    let patched = sandbox
        .tools
        .patch_file("notes/a.txt", "dua", "DUA")
        .unwrap();
    assert_eq!(patched, "Patched notes/a.txt (13 -> 13 bytes)");
    let read = sandbox
        .tools
        .read_file("notes/a.txt", Some(2), Some(3))
        .unwrap();
    assert_eq!(read, "2: DUA\n3: tiga\n");
    let missing = sandbox
        .tools
        .patch_file("notes/a.txt", "empat", "x")
        .unwrap_err();
    assert_eq!(missing, "Target text not found in notes/a.txt.");
}

#[test]
fn artifacts_prefix_writes_into_artifacts_dir() {
    let sandbox = FileSandbox::new();
    sandbox
        .tools
        .write_file("artifacts/out.html", "<p>hi</p>")
        .unwrap();
    let written = fs::read_to_string(sandbox.tools.artifacts.join("out.html")).unwrap();
    assert_eq!(written, "<p>hi</p>");
}

#[test]
fn list_and_search_workspace() {
    let sandbox = FileSandbox::new();
    sandbox
        .tools
        .write_file("src/main.py", "print('Halo')\nx = 1")
        .unwrap();
    sandbox.tools.write_file("readme.md", "halo dunia").unwrap();
    let listing = sandbox.tools.list_dir(".").unwrap();
    assert!(listing.contains("[dir] src"), "{listing}");
    assert!(listing.contains("[file] readme.md (10 B)"), "{listing}");
    let hits = sandbox.tools.search_files("HALO", ".").unwrap();
    assert!(hits.contains("readme.md:1: halo dunia"), "{hits}");
    assert!(hits.contains("src/main.py:1: print('Halo')"), "{hits}");
    let none = sandbox.tools.search_files("zzz", ".").unwrap();
    assert_eq!(none, "Tidak ditemukan 'zzz' di workspace.");
}

#[test]
fn allowed_roots_keep_only_existing_user_folders() {
    let sandbox = FileSandbox::new();
    let home = sandbox.home();
    assert_eq!(
        sandbox.tools.roots,
        vec![home.clone(), home.join("Documents"), home.join("Downloads")]
    );
}

#[test]
fn allowed_roots_reject_parent_and_outside_paths() {
    let sandbox = FileSandbox::new();
    let outside = sandbox.outside();
    let parent = sandbox
        .tools
        .resolve_allowed("Documents/../..")
        .unwrap_err();
    assert_eq!(parent, "Access denied: '..' is not allowed.");
    let absolute = sandbox
        .tools
        .resolve_allowed(outside.to_str().unwrap())
        .unwrap_err();
    assert_eq!(
        absolute,
        "Access denied: path must stay inside Home, Desktop, Documents or Downloads."
    );
}

#[test]
fn allowed_roots_reject_symlink_escape() {
    let sandbox = FileSandbox::new();
    let outside = sandbox.outside();
    symlink(&outside, sandbox.home().join("Documents/link")).unwrap();
    let error = sandbox
        .tools
        .resolve_allowed("Documents/link/secret.txt")
        .unwrap_err();
    assert_eq!(error, "Access denied: symbolic links are not allowed.");
}

#[test]
fn find_files_matches_names_and_skips_symlinks() {
    let sandbox = FileSandbox::new();
    let home = sandbox.home();
    fs::write(home.join("Documents/Laporan-2026.pdf"), "x").unwrap();
    fs::write(sandbox.outside().join("laporan-rahasia.txt"), "x").unwrap();
    symlink(sandbox.outside(), home.join("Downloads/out")).unwrap();
    let hits = sandbox.tools.find_files("laporan", None, 10).unwrap();
    let paths: Vec<_> = hits.iter().map(|hit| hit.path.clone()).collect();
    assert_eq!(paths, vec![home.join("Documents/Laporan-2026.pdf")]);
    let scoped = sandbox
        .tools
        .find_files("laporan", Some("Downloads"), 10)
        .unwrap();
    assert!(scoped.is_empty());
}
