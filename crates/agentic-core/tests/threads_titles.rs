use agentic_core::threads::{AgentThread, ThreadStore, first_exchange};
use agentic_core::title::TitleSource;
use tempfile::{TempDir, tempdir};

fn saved(title: &str, source: Option<TitleSource>) -> (TempDir, ThreadStore) {
    let dir = tempdir().unwrap();
    let store = ThreadStore::at(dir.path().to_path_buf());
    let thread = AgentThread {
        id: "t1".to_string(),
        title: title.to_string(),
        title_source: source,
        ..AgentThread::default()
    };
    store.save(&thread).unwrap();
    (dir, store)
}

fn stored_title(store: &ThreadStore) -> (String, Option<TitleSource>) {
    let thread = store.load("t1").unwrap();
    (thread.title, thread.title_source)
}

#[test]
fn llm_title_upgrades_a_derived_one() {
    let (_dir, store) = saved("raw prompt", Some(TitleSource::Derived));
    assert!(
        store
            .offer_title("t1", "Nice title", TitleSource::Llm)
            .unwrap()
    );
    assert_eq!(
        stored_title(&store),
        ("Nice title".into(), Some(TitleSource::Llm))
    );
}

#[test]
fn llm_title_never_overwrites_a_user_rename() {
    let (_dir, store) = saved("raw prompt", Some(TitleSource::Derived));
    assert!(store.rename("t1", "Mine").unwrap());
    assert!(
        !store
            .offer_title("t1", "Generated", TitleSource::Llm)
            .unwrap()
    );
    assert_eq!(
        stored_title(&store),
        ("Mine".into(), Some(TitleSource::User))
    );
}

#[test]
fn user_rename_beats_an_llm_title() {
    let (_dir, store) = saved("Generated", Some(TitleSource::Llm));
    assert!(store.rename("t1", "Mine").unwrap());
    assert_eq!(stored_title(&store).1, Some(TitleSource::User));
}

#[test]
fn legacy_threads_without_a_source_count_as_derived() {
    let (_dir, store) = saved("old title", None);
    assert!(store.offer_title("t1", "Better", TitleSource::Llm).unwrap());
}

#[test]
fn autosave_keeps_the_better_stored_title() {
    let (_dir, store) = saved("Generated", Some(TitleSource::Llm));
    let snapshot = AgentThread {
        id: "t1".into(),
        title: "raw prompt".into(),
        title_source: Some(TitleSource::Derived),
        updated_at: 9,
        messages: vec![serde_json::json!({"role": "user", "content": "raw prompt"})],
        ..AgentThread::default()
    };
    store.save_keeping_better_title(&snapshot).unwrap();
    let loaded = store.load("t1").unwrap();
    assert_eq!(loaded.title, "Generated");
    assert_eq!(loaded.updated_at, 9);
}

#[test]
fn unknown_thread_cannot_be_renamed() {
    let (_dir, store) = saved("x", None);
    assert!(store.rename("missing", "y").is_err());
}

#[test]
fn first_exchange_picks_first_user_and_last_assistant() {
    let messages = vec![
        serde_json::json!({"role": "user", "content": "hello"}),
        serde_json::json!({"role": "assistant", "content": "one"}),
        serde_json::json!({"role": "user", "content": "again"}),
        serde_json::json!({"role": "assistant", "content": "two"}),
    ];
    assert_eq!(
        first_exchange(&messages),
        Some(("hello".into(), "two".into()))
    );
    assert_eq!(first_exchange(&[]), None);
}

#[test]
fn resaving_an_unchanged_thread_keeps_its_last_update_time() {
    let (_dir, store) = saved("viewed only", Some(TitleSource::Derived));
    let mut snapshot = store.load("t1").unwrap();
    snapshot.updated_at = 999;
    store.save_keeping_better_title(&snapshot).unwrap();
    assert_eq!(store.load("t1").unwrap().updated_at, 0);
    snapshot.messages = vec![serde_json::json!({"role": "user", "content": "baru"})];
    store.save_keeping_better_title(&snapshot).unwrap();
    assert_eq!(store.load("t1").unwrap().updated_at, 999);
}
