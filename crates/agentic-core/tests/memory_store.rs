use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_core::memory::{MEMORY_CHAR_BUDGET, MemoryStore, MemoryTarget};
use tempfile::TempDir;

const PRIVATE_MODE: u32 = 0o600;
const PERMISSION_BITS: u32 = 0o777;

fn store() -> (TempDir, MemoryStore) {
    let dir = TempDir::new().unwrap();
    let store = MemoryStore::at(dir.path().join("data"));
    (dir, store)
}

#[test]
fn add_read_dedupe_replace_remove_roundtrip() {
    let (_dir, store) = store();
    let target = MemoryTarget::Memory;
    assert_eq!(
        store.add(target, "User suka bahasa Indonesia").unwrap(),
        "Saved to MEMORY.md: User suka bahasa Indonesia"
    );
    store.add(target, "Workspace di ~/Coding").unwrap();
    assert_eq!(
        store.add(target, "user SUKA bahasa indonesia").unwrap(),
        "Already stored in MEMORY.md: user SUKA bahasa indonesia"
    );
    assert_eq!(store.list(target).len(), 2);
    store
        .replace(
            target,
            "bahasa Indonesia",
            "User suka bahasa Indonesia ringkas",
        )
        .unwrap();
    assert!(store.list(target)[0].contains("ringkas"));
    assert_eq!(
        store.remove(target, "workspace").unwrap(),
        "Deleted 1 entries from MEMORY.md."
    );
    assert_eq!(store.list(target), ["User suka bahasa Indonesia ringkas"]);
}

#[test]
fn file_uses_bullet_format_and_private_mode() {
    let (_dir, store) = store();
    store
        .add(MemoryTarget::User, "Nama: Faisal\nzona WIB")
        .unwrap();
    let path = store.path(MemoryTarget::User);
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "# USER.md\n\n- Nama: Faisal zona WIB\n"
    );
    let mode = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & PERMISSION_BITS, PRIVATE_MODE);
}

#[test]
fn budgets_reject_overflow() {
    let (_dir, store) = store();
    let user_overflow = "x".repeat(2_000);
    let error = store.add(MemoryTarget::User, &user_overflow).unwrap_err();
    assert_eq!(
        error,
        "Memory limit USER.md (2000 characters) reached — delete/replace old entries first."
    );
    let memory_fits = "y".repeat(MEMORY_CHAR_BUDGET / 2);
    assert!(store.add(MemoryTarget::Memory, &memory_fits).is_ok());
    let memory_overflow = "z".repeat(MEMORY_CHAR_BUDGET / 2);
    assert!(store.add(MemoryTarget::Memory, &memory_overflow).is_err());
    assert_eq!(store.list(MemoryTarget::Memory).len(), 1);
}

#[test]
fn edits_report_missing_matches() {
    let (_dir, store) = store();
    let target = MemoryTarget::Memory;
    assert_eq!(
        store.add(target, "  ").unwrap_err(),
        "Memory text is empty."
    );
    assert_eq!(
        store.replace(target, "nothing", "baru").unwrap_err(),
        "No entry matching 'nothing' in MEMORY.md."
    );
    assert_eq!(
        store.remove(target, "").unwrap_err(),
        "Parameter 'old_text' / 'text' is required."
    );
}

#[test]
fn prompt_block_lists_profile_then_memory() {
    let (_dir, store) = store();
    assert_eq!(store.prompt_block(), "");
    store.add(MemoryTarget::Memory, "Pakai dark mode").unwrap();
    store.add(MemoryTarget::User, "Nama: Faisal").unwrap();
    assert_eq!(
        store.prompt_block(),
        "=== USER PROFILE (USER.md) ===\n- Nama: Faisal\n\n=== CURATED MEMORY (MEMORY.md) ===\n- Pakai dark mode\n"
    );
}

#[test]
fn target_parse_defaults_to_memory() {
    assert_eq!(MemoryTarget::parse("USER"), MemoryTarget::User);
    assert_eq!(MemoryTarget::parse("other"), MemoryTarget::Memory);
}
