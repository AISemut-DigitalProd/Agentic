use agentic_core::delegate::{CHILD_BUDGET, IterationBudget, PARENT_BUDGET};

#[test]
fn caps_match_the_plan() {
    assert_eq!(PARENT_BUDGET, 500);
    assert_eq!(CHILD_BUDGET, 50);
    assert_eq!(IterationBudget::parent().remaining(), 500);
}

#[test]
fn consume_stops_at_zero() {
    let budget = IterationBudget::new(2);
    assert!(budget.consume());
    assert!(budget.consume());
    assert!(!budget.consume());
    assert_eq!(budget.used(), 2);
    assert_eq!(budget.remaining(), 0);
}

#[test]
fn refund_never_exceeds_max() {
    let budget = IterationBudget::new(2);
    budget.refund();
    assert_eq!(budget.remaining(), 2);
    budget.consume();
    budget.refund();
    assert_eq!(budget.used(), 0);
}

#[test]
fn lease_reserves_from_parent_and_returns_unused() {
    let parent = IterationBudget::parent();
    let mut lease = parent.lease(CHILD_BUDGET);
    let child = lease.child();
    assert_eq!(child.max(), CHILD_BUDGET);
    assert_eq!(parent.remaining(), PARENT_BUDGET - CHILD_BUDGET);
    for _ in 0..8 {
        assert!(child.consume());
    }
    assert_eq!(lease.settle(), CHILD_BUDGET - 8);
    assert_eq!(parent.remaining(), PARENT_BUDGET - 8);
}

#[test]
fn settle_is_idempotent_and_drop_settles() {
    let parent = IterationBudget::new(100);
    {
        let mut lease = parent.lease(30);
        lease.child().consume();
        lease.settle();
        assert_eq!(lease.settle(), 0);
        assert_eq!(parent.remaining(), 99);
    }
    assert_eq!(parent.remaining(), 99);
    {
        let _lease = parent.lease(30);
        assert_eq!(parent.remaining(), 69);
    }
    assert_eq!(parent.remaining(), 99);
}

#[test]
fn lease_is_clamped_to_what_the_parent_has() {
    let parent = IterationBudget::new(10);
    let lease = parent.lease(CHILD_BUDGET);
    assert_eq!(lease.child().max(), 10);
    assert_eq!(parent.remaining(), 0);
    let starved = parent.lease(CHILD_BUDGET);
    assert!(!starved.child().consume());
}

#[test]
fn concurrent_consumers_never_overspend() {
    let budget = IterationBudget::new(100);
    let threads: Vec<_> = (0..8)
        .map(|_| {
            let budget = budget.clone();
            std::thread::spawn(move || (0..50).filter(|_| budget.consume()).count())
        })
        .collect();
    let granted: usize = threads.into_iter().map(|t| t.join().unwrap()).sum();
    assert_eq!(granted, 100);
}
