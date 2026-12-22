use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const PARENT_BUDGET: usize = 500;
pub const CHILD_BUDGET: usize = 50;

#[derive(Debug, Clone)]
pub struct IterationBudget {
    max: usize,
    remaining: Arc<AtomicUsize>,
}

impl IterationBudget {
    pub fn new(max: usize) -> Self {
        Self {
            max,
            remaining: Arc::new(AtomicUsize::new(max)),
        }
    }

    pub fn parent() -> Self {
        Self::new(PARENT_BUDGET)
    }

    pub fn max(&self) -> usize {
        self.max
    }

    pub fn remaining(&self) -> usize {
        self.remaining.load(Ordering::SeqCst)
    }

    pub fn used(&self) -> usize {
        self.max - self.remaining()
    }

    pub fn consume(&self) -> bool {
        self.remaining
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .is_ok()
    }

    pub fn refund(&self) {
        let max = self.max;
        let _ = self
            .remaining
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                (left < max).then_some(left + 1)
            });
    }

    pub fn lease(&self, requested: usize) -> BudgetLease {
        let granted = self
            .remaining
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                Some(left - requested.min(left))
            })
            .map(|before| requested.min(before))
            .unwrap_or_default();
        BudgetLease {
            parent: self.clone(),
            child: IterationBudget::new(granted),
            settled: false,
        }
    }
}

#[derive(Debug)]
pub struct BudgetLease {
    parent: IterationBudget,
    child: IterationBudget,
    settled: bool,
}

impl BudgetLease {
    pub fn child(&self) -> IterationBudget {
        self.child.clone()
    }

    pub fn settle(&mut self) -> usize {
        if self.settled {
            return 0;
        }
        self.settled = true;
        let unused = self.child.remaining();
        let max = self.parent.max;
        let _ = self
            .parent
            .remaining
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                Some((left + unused).min(max))
            });
        unused
    }
}

impl Drop for BudgetLease {
    fn drop(&mut self) {
        self.settle();
    }
}
