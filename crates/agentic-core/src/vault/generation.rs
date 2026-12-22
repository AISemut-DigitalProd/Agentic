use std::sync::atomic::{AtomicU64, Ordering};

static GENERATION: AtomicU64 = AtomicU64::new(0);

pub fn current() -> u64 {
    GENERATION.load(Ordering::SeqCst)
}

pub(super) fn bump() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
}
