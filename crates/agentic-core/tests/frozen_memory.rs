use agentic_core::memory::{FrozenMemory, MemoryStore, MemoryTarget};
use tempfile::TempDir;

const FIRST_NOTE: &str = "prefers short answers";
const LATER_NOTE: &str = "uses fish shell";

#[test]
fn snapshot_ignores_writes_made_after_capture() {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::Memory, FIRST_NOTE).unwrap();

    let frozen = FrozenMemory::capture(&store);
    store.add(MemoryTarget::Memory, LATER_NOTE).unwrap();

    assert!(frozen.block().contains(FIRST_NOTE));
    assert!(!frozen.block().contains(LATER_NOTE));
    assert!(FrozenMemory::capture(&store).block().contains(LATER_NOTE));
}

#[test]
fn snapshot_is_byte_stable_across_reads() {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::User, FIRST_NOTE).unwrap();

    let frozen = FrozenMemory::capture(&store);
    let first = frozen.block().to_string();
    store.add(MemoryTarget::User, LATER_NOTE).unwrap();

    assert_eq!(frozen.block(), first);
}
