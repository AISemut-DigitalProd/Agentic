#[path = "support/session_runs.rs"]
mod session_runs;

use agentic_core::checkpoint::{DEFAULT_SCROLL_WINDOW, RunStore, SessionView};
use session_runs::{continued_lineage, empty_store, run_id, save_run, system, user};

fn long_conversation(store: &RunStore, count: usize) -> String {
    let mut messages = vec![system()];
    messages.extend((1..=count).map(|index| user(&format!("pesan nomor {index}"))));
    run_id(&save_run(store, "obrolan panjang", messages, false, 5))
}

fn positions(view: &SessionView) -> Vec<usize> {
    view.messages
        .iter()
        .map(|message| message.position)
        .collect()
}

#[test]
fn read_shows_head_and_tail_without_system_messages() {
    let (_dir, store) = empty_store();
    let id = long_conversation(&store, 40);
    let view = store.read_session(&id).unwrap();
    assert_eq!(view.total, 40);
    assert_eq!(view.omitted, 10);
    assert_eq!(view.task, "obrolan panjang");
    assert_eq!(view.status, "unfinished");
    let shown = positions(&view);
    assert_eq!(shown.len(), 30);
    assert_eq!(shown[..2], [1, 2]);
    assert_eq!(shown[19..21], [20, 31]);
    assert_eq!(shown.last(), Some(&40));
    assert_eq!(view.messages[0].text, "pesan nomor 1");
}

#[test]
fn read_caps_long_messages_and_rejects_bad_ids() {
    let (_dir, store) = empty_store();
    let path = save_run(&store, "panjang", vec![user(&"y".repeat(3000))], true, 1);
    let id = run_id(&path);
    let message = &store.read_session(&id).unwrap().messages[0];
    assert!(message.truncated);
    assert_eq!(message.text.chars().count(), 2000);
    assert!(store.read_session("../run-1").is_none());
    assert!(store.read_session("run-404").is_none());
    assert!(store.read_session("notes").is_none());
}

#[test]
fn scroll_returns_window_around_message() {
    let (_dir, store) = empty_store();
    let id = long_conversation(&store, 40);
    let view = store.scroll_session(&id, 20, 2).unwrap();
    assert_eq!(positions(&view), [18, 19, 20, 21, 22]);
    assert_eq!(view.omitted, 35);
    let default = store.scroll_session(&id, 1, DEFAULT_SCROLL_WINDOW).unwrap();
    assert_eq!(positions(&default), (1..=6).collect::<Vec<_>>());
    let clamped = store.scroll_session(&id, 40, 0).unwrap();
    assert_eq!(positions(&clamped), [39, 40]);
    let past_end = store.scroll_session(&id, 99, 1).unwrap();
    assert_eq!(positions(&past_end), [39, 40]);
}

#[test]
fn browse_lists_newest_session_per_lineage() {
    let (_dir, store) = empty_store();
    assert!(store.browse_sessions(5).unwrap().is_empty());
    let (first, second) = continued_lineage(&store);
    save_run(&store, "tugas lain", vec![user("tugas lain")], false, 30);
    let sessions = store.browse_sessions(5).unwrap();
    let tasks: Vec<&str> = sessions
        .iter()
        .map(|summary| summary.task.as_str())
        .collect();
    assert_eq!(tasks, ["tugas lain", "cari hotel murah di Ubud"]);
    assert_eq!(sessions[1].id, second);
    assert_eq!(sessions[1].lineage, first);
    assert_eq!(sessions[1].lineage_runs, 2);
    assert_eq!(sessions[0].lineage_runs, 1);
    assert_eq!(store.browse_sessions(1).unwrap().len(), 1);
}
