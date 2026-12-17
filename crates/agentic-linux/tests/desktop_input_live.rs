use std::fs;
use std::process::Command;
use std::time::Duration;

use agentic_core::settings::AppPaths;
use agentic_linux::desktop::{DesktopControl, key_keysym};

const EDITOR: &str = "gnome-text-editor";
const TYPED: &str = "aisemut desktop 123";
const EDITOR_STARTUP: Duration = Duration::from_secs(4);
const SAVE_WAIT: Duration = Duration::from_secs(2);

#[tokio::test]
#[ignore = "moves the real cursor and types into gnome-text-editor; run with --ignored"]
async fn cursor_moves_and_text_lands_in_the_editor() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("typed.txt");
    fs::write(&file, "").unwrap();
    let mut editor = Command::new(EDITOR).arg(&file).spawn().expect("editor");
    tokio::time::sleep(EDITOR_STARTUP).await;
    let control = DesktopControl::new(&AppPaths::from_env().data_dir);
    let area = control.session().await.expect("session").area;
    let (center_x, center_y) = (f64::from(area.width) / 2.0, f64::from(area.height) / 2.0);
    control.move_to(center_x, center_y).await.expect("move");
    let cursor = control.session().await.unwrap().cursor;
    assert_eq!(cursor, Some((center_x, center_y)));
    control.type_text(TYPED).await.expect("type");
    let save = key_keysym("s").unwrap();
    control
        .key(save, &["ctrl".to_string()])
        .await
        .expect("save");
    tokio::time::sleep(SAVE_WAIT).await;
    let saved = fs::read_to_string(&file).unwrap();
    control.reset().await;
    let _ = editor.kill();
    let _ = editor.wait();
    assert!(saved.contains(TYPED), "editor file holds {saved:?}");
}
