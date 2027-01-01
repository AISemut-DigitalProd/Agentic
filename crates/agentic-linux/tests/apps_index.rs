use std::fs;
use std::path::{Path, PathBuf};

use agentic_linux::apps::{DesktopEntry, find_app};

fn write_entry(dir: &Path, id: &str, body: &str) -> PathBuf {
    let path = dir.join(format!("{id}.desktop"));
    fs::write(&path, format!("[Desktop Entry]\nType=Application\n{body}")).unwrap();
    path
}

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write_entry(
        dir.path(),
        "org.gnome.TextEditor",
        "Name=Text Editor\nExec=gnome-text-editor %U\nDBusActivatable=true\n",
    );
    write_entry(
        dir.path(),
        "firefox",
        "Name=Firefox Web Browser\nExec=/usr/bin/firefox %u\n",
    );
    fs::write(
        dir.path().join("link.desktop"),
        "[Desktop Entry]\nType=Link\nName=Docs\nURL=https://example.com\n",
    )
    .unwrap();
    dir
}

#[test]
fn apps_are_found_by_id_name_program_or_partial_name() {
    let dir = fixture();
    let dirs = vec![dir.path().to_path_buf()];
    let by_name = find_app("text editor", &dirs).unwrap();
    assert_eq!(by_name.id, "org.gnome.TextEditor");
    assert!(by_name.dbus_activatable);
    assert_eq!(find_app("gnome-text-editor", &dirs).unwrap().id, by_name.id);
    assert_eq!(find_app("TextEditor.app", &dirs).unwrap().id, by_name.id);
    assert_eq!(find_app("firefox", &dirs).unwrap().program(), "firefox");
    assert_eq!(find_app("web browser", &dirs).unwrap().id, "firefox");
}

#[test]
fn links_missing_apps_and_blank_queries_are_not_found() {
    let dir = fixture();
    let dirs = vec![dir.path().to_path_buf()];
    assert_eq!(find_app("docs", &dirs), None);
    assert_eq!(find_app("photoshop", &dirs), None);
    assert_eq!(find_app("  ", &dirs), None);
}

#[test]
fn absolute_desktop_paths_inside_application_dirs_are_read_directly() {
    let dir = fixture();
    let path = dir.path().join("firefox.desktop");
    let entry = find_app(path.to_str().unwrap(), &[dir.path().to_path_buf()]).unwrap();
    assert_eq!(entry.name, "Firefox Web Browser");
}

#[test]
fn object_paths_follow_the_application_id() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_entry(
        dir.path(),
        "org.example.my-app",
        "Name=My App\nExec=my-app\n",
    );
    let entry = DesktopEntry::read(&path).unwrap();
    assert_eq!(entry.object_path(), "/org/example/my_app");
}

#[test]
#[cfg(target_os = "linux")]
fn focus_explains_gnome_limits_and_unknown_apps() {
    use agentic_linux::apps::focus_app;
    let dir = fixture();
    let dirs = vec![dir.path().to_path_buf()];
    let refused = focus_app("firefox", &dirs);
    assert!(
        refused.contains("cannot be activated over D-Bus"),
        "{refused}"
    );
    assert_eq!(
        focus_app("photoshop", &dirs),
        "desktop_focus: no running app matches 'photoshop'"
    );
}
