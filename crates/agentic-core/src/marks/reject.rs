use serde_json::Value;

use super::action::{MARK_KEY, MARK_SELECTOR_PREFIX, SNAPSHOT_KEY, mark_number};
use super::store::{MarkCheck, MarkStore};
use crate::ui_text::{STALE_MARK_MESSAGE, UNKNOWN_MARK_MESSAGE, render};

const SELECTOR_KEY: &str = "selector";

pub fn reject_mark_action(store: &MarkStore, action: &Value) -> Option<String> {
    let map = action.as_object()?;
    let selector = map.get(SELECTOR_KEY)?.as_str()?;
    if !selector.starts_with(MARK_SELECTOR_PREFIX) {
        return None;
    }
    let number = mark_number(map)?;
    let snapshot = map.get(SNAPSHOT_KEY).and_then(Value::as_u64);
    let template = match store.check(number, snapshot) {
        MarkCheck::Valid => return None,
        MarkCheck::Stale => STALE_MARK_MESSAGE,
        MarkCheck::Unknown => UNKNOWN_MARK_MESSAGE,
    };
    Some(render(template, &[(MARK_KEY, &number.to_string())]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marks::{Mark, MarkSnapshot, mark_action};
    use serde_json::json;

    fn store_with(id: u64, number: u32) -> MarkStore {
        let mut store = MarkStore::default();
        store.update(MarkSnapshot {
            id,
            marks: vec![Mark {
                number,
                role: "button".into(),
                label: "Bayar".into(),
                x: 1,
                y: 2,
                disabled: false,
            }],
        });
        store
    }

    fn call(args: Value) -> Value {
        let mapped = mark_action("click_mark", args.as_object().unwrap()).unwrap();
        Value::Object(mapped)
    }

    #[test]
    fn valid_mark_passes() {
        let store = store_with(3, 5);
        assert!(reject_mark_action(&store, &call(json!({"mark": 5, "snapshot": 3}))).is_none());
    }

    #[test]
    fn old_snapshot_asks_for_new_snapshot() {
        let store = store_with(4, 5);
        let message = reject_mark_action(&store, &call(json!({"mark": 5, "snapshot": 3}))).unwrap();
        assert!(message.contains("ambil snapshot ulang"));
        assert!(message.contains('5'));
    }

    #[test]
    fn unknown_number_is_rejected() {
        let store = store_with(4, 5);
        let message = reject_mark_action(&store, &call(json!({"mark": 9, "snapshot": 4}))).unwrap();
        assert!(message.contains("ambil snapshot ulang"));
    }

    #[test]
    fn plain_click_is_ignored() {
        let store = MarkStore::default();
        let action = json!({"action": "click", "selector": "#ok"});
        assert!(reject_mark_action(&store, &action).is_none());
    }
}
