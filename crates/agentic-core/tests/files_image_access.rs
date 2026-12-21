#[path = "support/file_support.rs"]
mod file_support;
#[path = "support/recording_ui.rs"]
mod recording_ui;
#[path = "support/replies.rs"]
mod replies;
#[path = "support/stub_ports.rs"]
mod stub_ports;
#[path = "support/stub_runtime.rs"]
mod stub_runtime;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::Instant;

use agentic_core::agent::DENIED_LOG;
use agentic_core::files::FileTools;
use agentic_core::settings::AppPaths;
use file_support::FileSandbox;
use recording_ui::RecordingUi;
use replies::{reply_with_call, text_reply};
use serde_json::json;
use stub_ports::{Runtime, tool_contents};
use stub_runtime::run_configured;

const TICKS: usize = 12;
const IMAGE_BYTES: &[u8] = b"png";
const EXECUTED: &str = "page \"describe_image\"";
const VIEW_IMAGE_TOOL: &str = "files.view_image";
const DONE: &str = "done";

fn write_image(path: &Path) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, IMAGE_BYTES).unwrap();
}

fn describe(sandbox: &FileSandbox, path: &Path) -> Runtime {
    describe_with_ui(sandbox, path).0
}

fn describe_with_ui(sandbox: &FileSandbox, path: &Path) -> (Runtime, RecordingUi) {
    let tools = sandbox.tools.clone();
    let call = reply_with_call("describe_image", json!({"path": path.to_str().unwrap()}));
    let (rt, ui, _) = run_configured(vec![call, text_reply(DONE)], TICKS, |rt| {
        rt.with_files(tools)
    });
    (rt, ui)
}

#[test]
fn workspace_image_runs_without_approval() {
    let sandbox = FileSandbox::new();
    let image = sandbox.tools.workspace.join("chart.png");
    write_image(&image);
    assert!(
        sandbox
            .tools
            .resolve_image(image.to_str().unwrap())
            .unwrap()
            .trusted
    );
    let rt = describe(&sandbox, &image);
    assert!(rt.state.pending_approval.is_none());
    assert_eq!(tool_contents(&rt)[0], EXECUTED);
}

#[test]
fn pictures_image_runs_without_approval() {
    let sandbox = FileSandbox::new();
    let image = sandbox.home().join("Pictures/cat.png");
    write_image(&image);
    let target = sandbox.tools.resolve_image("Pictures/cat.png").unwrap();
    assert!(target.trusted);
    assert_eq!(target.path, image.canonicalize().unwrap());
    let rt = describe(&sandbox, &image);
    assert!(rt.state.pending_approval.is_none());
}

#[test]
fn xdg_pictures_dir_is_trusted() {
    let sandbox = FileSandbox::new();
    let home = sandbox.home();
    fs::create_dir_all(home.join(".config")).unwrap();
    fs::write(
        home.join(".config/user-dirs.dirs"),
        "XDG_PICTURES_DIR=\"$HOME/Gambar\"\n",
    )
    .unwrap();
    let tools = FileTools::new(&AppPaths::at(&sandbox.dir.path().join("app")), &home);
    assert_eq!(tools.pictures, home.join("Gambar"));
    write_image(&home.join("Gambar/a.png"));
    assert!(tools.resolve_image("Gambar/a.png").unwrap().trusted);
}

#[test]
fn outside_image_waits_for_approval_and_runs_when_allowed() {
    let sandbox = FileSandbox::new();
    let image = sandbox.home().join("Documents/scan.png");
    write_image(&image);
    let mut rt = describe(&sandbox, &image);
    let pending = rt.state.pending_approval.clone().unwrap();
    assert_eq!(pending.request.tool, VIEW_IMAGE_TOOL);
    assert!(tool_contents(&rt).is_empty());
    rt.allow_pending(false, Instant::now());
    assert_eq!(tool_contents(&rt)[0], EXECUTED);
}

#[test]
fn outside_image_is_not_read_when_denied() {
    let sandbox = FileSandbox::new();
    let image = sandbox.outside().join("private.png");
    write_image(&image);
    let (mut rt, ui) = describe_with_ui(&sandbox, &image);
    assert!(rt.state.pending_approval.is_some());
    rt.deny_pending(Instant::now());
    assert!(ui.lines().contains(&DENIED_LOG.to_string()));
    let contents = tool_contents(&rt);
    assert!(contents[0].starts_with("User declined this action (describe_image)"));
    assert!(!contents.contains(&EXECUTED.to_string()));
}

#[test]
fn symlink_and_parent_escapes_need_approval() {
    let sandbox = FileSandbox::new();
    let secret = sandbox.outside().join("secret.png");
    write_image(&secret);
    let pictures = sandbox.home().join("Pictures");
    fs::create_dir_all(&pictures).unwrap();
    symlink(&secret, pictures.join("link.png")).unwrap();
    let linked = sandbox.tools.resolve_image("Pictures/link.png").unwrap();
    assert!(!linked.trusted);
    assert_eq!(linked.path, secret.canonicalize().unwrap());
    let dotted = sandbox
        .tools
        .resolve_image("Pictures/../../outside/secret.png")
        .unwrap();
    assert!(!dotted.trusted);
    let rt = describe(&sandbox, &pictures.join("link.png"));
    assert!(rt.state.pending_approval.is_some());
}
