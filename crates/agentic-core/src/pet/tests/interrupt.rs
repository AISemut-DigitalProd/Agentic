use crate::pet::{InterruptContext, should_interrupt};

const NOW: u64 = 5_000;
const FOCUS_END: u64 = NOW + 60;

fn calm() -> InterruptContext {
    InterruptContext {
        hidden: false,
        sleeping: false,
        focus_until: None,
        now_secs: NOW,
        agent_coding: false,
    }
}

#[test]
fn calm_context_may_interrupt() {
    assert!(should_interrupt(&calm()));
}

#[test]
fn hidden_blocks_interrupt() {
    let context = InterruptContext {
        hidden: true,
        ..calm()
    };
    assert!(!should_interrupt(&context));
}

#[test]
fn sleeping_blocks_interrupt() {
    let context = InterruptContext {
        sleeping: true,
        ..calm()
    };
    assert!(!should_interrupt(&context));
}

#[test]
fn agent_coding_blocks_interrupt() {
    let context = InterruptContext {
        agent_coding: true,
        ..calm()
    };
    assert!(!should_interrupt(&context));
}

#[test]
fn active_focus_blocks_interrupt() {
    let context = InterruptContext {
        focus_until: Some(FOCUS_END),
        ..calm()
    };
    assert!(!should_interrupt(&context));
}

#[test]
fn expired_focus_allows_interrupt() {
    for until in [NOW, NOW - 1] {
        let context = InterruptContext {
            focus_until: Some(until),
            ..calm()
        };
        assert!(should_interrupt(&context));
    }
}

#[test]
fn every_blocker_together_blocks_interrupt() {
    let context = InterruptContext {
        hidden: true,
        sleeping: true,
        focus_until: Some(FOCUS_END),
        now_secs: NOW,
        agent_coding: true,
    };
    assert!(!should_interrupt(&context));
}
