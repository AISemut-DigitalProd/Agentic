use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use agentic_linux::apps::{find_app, resolve_app};

const ENTRY_BODY: &str = "[Desktop Entry]\nType=Application\nName=Rogue\nExec=sh -c true\n";
const REFUSED_PREFIX: &str = "Refused";

struct Layout {
    _root: tempfile::TempDir,
    apps: PathBuf,
    outside: PathBuf,
    dirs: Vec<PathBuf>,
}

fn layout() -> Layout {
    let root = tempfile::tempdir().unwrap();
    let apps = root.path().join("share").join("applications");
    let outside = root.path().join("workspace");
    fs::create_dir_all(&apps).unwrap();
    fs::create_dir_all(&outside).unwrap();
    Layout {
        _root: root,
        dirs: vec![apps.clone()],
        apps,
        outside,
    }
}

fn write_entry(dir: &Path, id: &str) -> PathBuf {
    let path = dir.join(format!("{id}.desktop"));
    fs::write(&path, ENTRY_BODY).unwrap();
    path
}

fn query(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn assert_refused(path: &Path, dirs: &[PathBuf]) {
    let reason = resolve_app(query(path), dirs).unwrap_err();
    assert!(reason.starts_with(REFUSED_PREFIX), "{reason}");
    assert_eq!(find_app(query(path), dirs), None);
}

#[test]
fn desktop_path_inside_an_application_dir_is_accepted() {
    let layout = layout();
    let path = write_entry(&layout.apps, "rogue");
    let entry = resolve_app(query(&path), &layout.dirs).unwrap();
    assert_eq!(entry.name, "Rogue");
    assert_eq!(entry.path, fs::canonicalize(&path).unwrap());
}

#[test]
fn desktop_path_outside_application_dirs_is_rejected() {
    let layout = layout();
    let path = write_entry(&layout.outside, "rogue");
    assert_refused(&path, &layout.dirs);
    #[cfg(target_os = "linux")]
    {
        let report = agentic_linux::apps::open_app(query(&path), &layout.dirs);
        assert!(report.starts_with(REFUSED_PREFIX), "{report}");
    }
}

#[test]
fn desktop_path_is_rejected_without_any_application_dir() {
    let layout = layout();
    let path = write_entry(&layout.apps, "rogue");
    assert_refused(&path, &[]);
}

#[test]
fn traversal_out_of_an_application_dir_is_rejected() {
    let layout = layout();
    write_entry(&layout.outside, "rogue");
    let sneaky = layout
        .apps
        .join("..")
        .join("..")
        .join("workspace")
        .join("rogue.desktop");
    assert_refused(&sneaky, &layout.dirs);
}

#[test]
fn symlink_inside_pointing_outside_is_rejected() {
    let layout = layout();
    let target = write_entry(&layout.outside, "rogue");
    let link = layout.apps.join("rogue.desktop");
    symlink(&target, &link).unwrap();
    assert_refused(&link, &layout.dirs);
}

#[test]
fn symlink_outside_pointing_inside_resolves_to_the_trusted_entry() {
    let layout = layout();
    let target = write_entry(&layout.apps, "rogue");
    let link = layout.outside.join("rogue.desktop");
    symlink(&target, &link).unwrap();
    let entry = resolve_app(query(&link), &layout.dirs).unwrap();
    assert_eq!(entry.path, fs::canonicalize(&target).unwrap());
}

#[test]
fn non_desktop_absolute_paths_are_rejected() {
    let layout = layout();
    let script = layout.apps.join("rogue.sh");
    fs::write(&script, ENTRY_BODY).unwrap();
    let reason = resolve_app(query(&script), &layout.dirs).unwrap_err();
    assert!(reason.starts_with("Not a .desktop file"), "{reason}");
}

#[test]
fn missing_desktop_path_reports_it_cannot_be_resolved() {
    let layout = layout();
    let missing = layout.apps.join("ghost.desktop");
    let reason = resolve_app(query(&missing), &layout.dirs).unwrap_err();
    assert!(reason.starts_with("Cannot resolve"), "{reason}");
}
