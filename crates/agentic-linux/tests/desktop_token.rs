use std::fs;
use std::os::unix::fs::PermissionsExt;

use agentic_linux::desktop::{RESTORE_TOKEN_FILE, RestoreTokenStore};

const PRIVATE_MODE: u32 = 0o600;
const MODE_BITS: u32 = 0o777;

#[test]
fn saved_token_round_trips_and_stays_private() {
    let dir = tempfile::tempdir().unwrap();
    let store = RestoreTokenStore::in_dir(&dir.path().join("nested"));
    assert_eq!(store.load(), None);
    store.save("token-one").unwrap();
    assert_eq!(store.load().as_deref(), Some("token-one"));
    let mode = fs::metadata(store.path()).unwrap().permissions().mode() & MODE_BITS;
    assert_eq!(mode, PRIVATE_MODE);
    assert!(store.path().ends_with(RESTORE_TOKEN_FILE));
}

#[test]
fn saving_again_replaces_the_token_and_tightens_loose_permissions() {
    let dir = tempfile::tempdir().unwrap();
    let store = RestoreTokenStore::in_dir(dir.path());
    fs::write(store.path(), "old-token-with-a-longer-body").unwrap();
    fs::set_permissions(store.path(), fs::Permissions::from_mode(0o644)).unwrap();
    store.save("new").unwrap();
    assert_eq!(store.load().as_deref(), Some("new"));
    let mode = fs::metadata(store.path()).unwrap().permissions().mode() & MODE_BITS;
    assert_eq!(mode, PRIVATE_MODE);
}

#[test]
fn blank_or_cleared_tokens_load_as_none() {
    let dir = tempfile::tempdir().unwrap();
    let store = RestoreTokenStore::in_dir(dir.path());
    fs::write(store.path(), "  \n").unwrap();
    assert_eq!(store.load(), None);
    store.save("kept").unwrap();
    store.clear();
    assert_eq!(store.load(), None);
}
