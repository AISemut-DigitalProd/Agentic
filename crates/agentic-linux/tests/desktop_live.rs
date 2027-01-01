#![cfg(target_os = "linux")]

use agentic_core::settings::AppPaths;
use agentic_linux::desktop::DesktopControl;

#[tokio::test]
#[ignore = "opens the GNOME remote desktop portal; run with --ignored on a live session"]
async fn remote_desktop_session_opens_and_keeps_a_restore_token() {
    let control = DesktopControl::new(&AppPaths::from_env().data_dir);
    let session = control.session().await.expect("remote desktop session");
    println!(
        "stream {} area {:?} restored {}",
        session.stream_node(),
        session.area,
        session.restored
    );
    assert!(session.area.width > 0 && session.area.height > 0);
    drop(session);
    assert!(control.tokens().load().is_some());
    control.reset().await;
}
