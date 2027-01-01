use agentic_core::threads::{AgentThread, ThreadStore};
use tempfile::tempdir;

fn thread(id: &str, updated_at: u64) -> AgentThread {
    AgentThread {
        id: id.to_string(),
        title: format!("title {id}"),
        updated_at,
        ..AgentThread::default()
    }
}

fn ids(store: &ThreadStore) -> Vec<String> {
    store.summaries().into_iter().map(|item| item.id).collect()
}

#[test]
fn save_then_load_round_trips_a_thread() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    let original = AgentThread {
        logs: vec!["log".to_string()],
        messages: vec![serde_json::json!({"role": "user"})],
        tokens: agentic_core::threads::ThreadTokens {
            input: 120,
            output: 45,
            cache: 80,
        },
        ..thread("alpha", 5)
    };
    store.save(&original).unwrap();
    assert_eq!(store.load("alpha"), Some(original));
}

#[test]
fn summaries_come_back_most_recently_updated_first() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    for (id, updated_at) in [("a", 10), ("b", 30), ("c", 20)] {
        store.save(&thread(id, updated_at)).unwrap();
    }
    assert_eq!(ids(&store), ["b", "c", "a"]);
}

#[test]
fn updating_a_thread_moves_it_to_the_front() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    for (id, updated_at) in [("a", 10), ("b", 30), ("c", 20)] {
        store.save(&thread(id, updated_at)).unwrap();
    }
    store.save(&thread("a", 40)).unwrap();
    assert_eq!(ids(&store), ["a", "b", "c"]);
    assert_eq!(store.summaries().len(), 3);
}

#[test]
fn unsafe_ids_are_rejected_and_never_loaded() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    assert!(store.save(&thread("../escape", 1)).is_err());
    assert!(store.save(&thread("", 1)).is_err());
    assert_eq!(store.load("../escape"), None);
    assert!(store.summaries().is_empty());
}

#[test]
fn summaries_skip_unreadable_files_and_a_missing_directory() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    store.save(&thread("good", 1)).unwrap();
    std::fs::write(dir.path().join("bad.json"), "garbage").unwrap();
    assert_eq!(ids(&store), ["good"]);
    let missing = ThreadStore::at(dir.path().join("absent"));
    assert!(missing.summaries().is_empty());
}

#[test]
fn delete_removes_only_the_named_thread() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    store.save(&thread("keep", 1)).unwrap();
    store.save(&thread("drop", 2)).unwrap();
    store.delete("drop").unwrap();
    assert_eq!(ids(&store), ["keep"]);
    assert_eq!(store.load("drop"), None);
}

#[test]
fn delete_refuses_unsafe_ids_and_reports_a_missing_thread() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    assert!(store.delete("../escape").is_err());
    assert!(store.delete("absent").is_err());
}

#[test]
fn summaries_title_a_resumed_run_by_its_new_instruction() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    let prompt = "You are continuing an earlier run from a chosen step. Steps already done:\n1. navigate {} -> ok\nNew instruction from the user: Ringkas halaman berita hari ini";
    let resumed = AgentThread {
        title: "You are continuing an earlier run from a chosen…".to_string(),
        messages: vec![serde_json::json!({"role": "user", "content": prompt})],
        ..thread("resumed", 1)
    };
    store.save(&resumed).unwrap();
    let title = store.summaries().remove(0).title;
    assert!(title.starts_with("Ringkas halaman berita"), "{title}");
}

#[test]
fn summaries_name_a_resumed_run_with_the_default_instruction_and_keep_other_titles() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    let prompt = "You are continuing an earlier run from a chosen step. Steps already done:\nNew instruction from the user: Continue the task from this step.";
    let message = serde_json::json!({"role": "user", "content": prompt});
    let legacy = AgentThread {
        title: "You are continuing an earlier run from a chosen…".to_string(),
        messages: vec![message.clone()],
        ..thread("legacy", 2)
    };
    let renamed = AgentThread {
        title: "Buka example.com".to_string(),
        messages: vec![message],
        ..thread("renamed", 1)
    };
    store.save(&legacy).unwrap();
    store.save(&renamed).unwrap();
    let titles: Vec<String> = store
        .summaries()
        .into_iter()
        .map(|item| item.title)
        .collect();
    assert_eq!(titles, ["Lanjutan run sebelumnya", "Buka example.com"]);
}

#[test]
fn summaries_reflect_resaves_and_deletes_of_settled_threads() {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    store.save(&thread("a", 1)).unwrap();
    store.save(&thread("b", 2)).unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(120);
    for id in ["a", "b"] {
        std::fs::File::options()
            .write(true)
            .open(dir.path().join(format!("{id}.json")))
            .unwrap()
            .set_modified(old)
            .unwrap();
    }
    assert_eq!(ids(&store), ["b", "a"]);
    assert_eq!(ids(&store), ["b", "a"]);
    store.save(&thread("a", 9)).unwrap();
    assert_eq!(ids(&store), ["a", "b"]);
    store.delete("a").unwrap();
    assert_eq!(ids(&store), ["b"]);
}
