use std::sync::{Mutex, MutexGuard};

use super::element::UiElement;

pub const STALE_MARKS: &str =
    "These marks are from an older desktop snapshot. Call desktop_marks again to refresh them.";
pub const UNKNOWN_MARK: &str = "No such mark number in the latest desktop snapshot";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub number: usize,
    pub element: UiElement,
}

#[derive(Default)]
struct State {
    snapshot: u64,
    live: bool,
    marks: Vec<Mark>,
}

#[derive(Default)]
pub struct MarkStore {
    state: Mutex<State>,
}

impl MarkStore {
    pub fn publish(&self, elements: Vec<UiElement>) -> (u64, Vec<Mark>) {
        let marks: Vec<Mark> = elements
            .into_iter()
            .enumerate()
            .map(|(index, element)| Mark {
                number: index + 1,
                element,
            })
            .collect();
        let mut state = self.lock();
        state.snapshot += 1;
        state.live = true;
        state.marks = marks.clone();
        (state.snapshot, marks)
    }

    pub fn invalidate(&self) {
        self.lock().live = false;
    }

    pub fn resolve(&self, number: usize, snapshot: Option<u64>) -> Result<(i32, i32), String> {
        let state = self.lock();
        if !state.live || snapshot.is_some_and(|given| given != state.snapshot) {
            return Err(STALE_MARKS.to_string());
        }
        state
            .marks
            .iter()
            .find(|mark| mark.number == number)
            .map(|mark| mark.element.center())
            .ok_or_else(|| format!("{UNKNOWN_MARK}: {number}"))
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(name: &str, left: i32) -> UiElement {
        UiElement {
            role: "button".to_string(),
            name: name.to_string(),
            left,
            top: 20,
            right: left + 10,
            bottom: 40,
        }
    }

    #[test]
    fn numbers_start_at_one_and_resolve_to_box_center() {
        let store = MarkStore::default();
        let (snapshot, marks) = store.publish(vec![element("a", 0), element("b", 100)]);
        assert_eq!(marks[1].number, 2);
        assert_eq!(store.resolve(2, Some(snapshot)), Ok((105, 30)));
        assert_eq!(store.resolve(1, None), Ok((5, 30)));
    }

    #[test]
    fn older_snapshot_ids_are_stale() {
        let store = MarkStore::default();
        let (first, _) = store.publish(vec![element("a", 0)]);
        store.publish(vec![element("b", 0)]);
        assert_eq!(store.resolve(1, Some(first)), Err(STALE_MARKS.to_string()));
    }

    #[test]
    fn invalidated_store_rejects_every_click() {
        let store = MarkStore::default();
        store.publish(vec![element("a", 0)]);
        store.invalidate();
        assert_eq!(store.resolve(1, None), Err(STALE_MARKS.to_string()));
    }

    #[test]
    fn unknown_number_is_reported() {
        let store = MarkStore::default();
        store.publish(vec![element("a", 0)]);
        assert!(
            store
                .resolve(9, None)
                .unwrap_err()
                .starts_with(UNKNOWN_MARK)
        );
    }
}
