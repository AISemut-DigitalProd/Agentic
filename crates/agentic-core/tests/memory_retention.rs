use agentic_core::memory::{MemoryStore, MemoryTarget, RETENTION_DISABLED};
use tempfile::tempdir;

const DAY: u64 = 86_400;
const START: u64 = 1_000 * DAY;

#[test]
fn entries_older_than_the_retention_window_are_purged() {
    let dir = tempdir().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::Memory, "old fact").unwrap();
    assert_eq!(store.purge_older_than(7, START).unwrap(), 0);
    store.add(MemoryTarget::Memory, "new fact").unwrap();
    store.add(MemoryTarget::User, "likes tea").unwrap();
    assert_eq!(store.purge_older_than(7, START + 5 * DAY).unwrap(), 0);
    assert_eq!(store.purge_older_than(7, START + 8 * DAY).unwrap(), 1);
    assert_eq!(store.list(MemoryTarget::Memory), ["new fact"]);
    assert_eq!(store.list(MemoryTarget::User), ["likes tea"]);
}

#[test]
fn disabled_retention_keeps_everything() {
    let dir = tempdir().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::Memory, "fact").unwrap();
    store.purge_older_than(1, START).unwrap();
    assert_eq!(
        store
            .purge_older_than(RETENTION_DISABLED, START + 9 * DAY)
            .unwrap(),
        0
    );
    assert_eq!(store.list(MemoryTarget::Memory), ["fact"]);
}
