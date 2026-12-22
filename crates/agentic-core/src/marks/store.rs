use super::snapshot::MarkSnapshot;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkCheck {
    Valid,
    Stale,
    Unknown,
}

#[derive(Debug, Default)]
pub struct MarkStore {
    latest: Option<MarkSnapshot>,
}

impl MarkStore {
    pub fn update(&mut self, snapshot: MarkSnapshot) {
        self.latest = Some(snapshot);
    }

    pub fn latest_id(&self) -> Option<u64> {
        self.latest.as_ref().map(|snapshot| snapshot.id)
    }

    pub fn check(&self, mark: u32, snapshot_id: Option<u64>) -> MarkCheck {
        let Some(latest) = &self.latest else {
            return MarkCheck::Stale;
        };
        if snapshot_id.is_some_and(|id| id != latest.id) {
            return MarkCheck::Stale;
        }
        if latest
            .marks
            .iter()
            .any(|candidate| candidate.number == mark)
        {
            return MarkCheck::Valid;
        }
        MarkCheck::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marks::Mark;

    fn snapshot(id: u64, numbers: &[u32]) -> MarkSnapshot {
        MarkSnapshot {
            id,
            marks: numbers
                .iter()
                .map(|&number| Mark {
                    number,
                    role: "button".into(),
                    label: "x".into(),
                    x: 0,
                    y: 0,
                    disabled: false,
                })
                .collect(),
        }
    }

    #[test]
    fn empty_store_is_stale() {
        assert_eq!(MarkStore::default().check(1, None), MarkCheck::Stale);
    }

    #[test]
    fn matching_snapshot_is_valid() {
        let mut store = MarkStore::default();
        store.update(snapshot(4, &[1, 2]));
        assert_eq!(store.check(2, Some(4)), MarkCheck::Valid);
        assert_eq!(store.check(2, None), MarkCheck::Valid);
    }

    #[test]
    fn changed_snapshot_is_stale() {
        let mut store = MarkStore::default();
        store.update(snapshot(4, &[1]));
        store.update(snapshot(5, &[1]));
        assert_eq!(store.check(1, Some(4)), MarkCheck::Stale);
        assert_eq!(store.latest_id(), Some(5));
    }

    #[test]
    fn unknown_number_is_reported() {
        let mut store = MarkStore::default();
        store.update(snapshot(1, &[1]));
        assert_eq!(store.check(9, Some(1)), MarkCheck::Unknown);
    }
}
