use std::thread;
use std::time::Duration;

use agentic_linux::apps::{application_dirs, focus_app, open_app, open_path};

const STARTUP: Duration = Duration::from_secs(3);

#[test]
#[ignore = "launches Text Editor and opens a folder on the live desktop; run with --ignored"]
fn open_app_launches_and_focus_reaches_the_running_app() {
    let dirs = application_dirs();
    let opened = open_app("Text Editor", &dirs);
    println!("{opened}");
    assert!(opened.starts_with("Opened app Text Editor"), "{opened}");
    thread::sleep(STARTUP);
    let focused = focus_app("text editor", &dirs);
    println!("{focused}");
    assert!(
        focused.contains("bring Text Editor to the front"),
        "{focused}"
    );
    let folder = tempfile::tempdir().unwrap();
    let shown = open_path(folder.path());
    println!("{shown}");
    assert!(shown.starts_with("Opened "), "{shown}");
}
