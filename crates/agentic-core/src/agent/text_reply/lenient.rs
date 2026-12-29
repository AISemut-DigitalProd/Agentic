use serde_json::{Deserializer, Value, json};

use crate::tools::ACTION_KEY;

const DONE_ACTION: &str = "done";
const SUMMARY_KEY: &str = "summary";
const KEY_VALUE_SEPARATOR: char = ':';

pub fn recover_final_answer(content: &str) -> Option<Value> {
    let action = string_field(content, ACTION_KEY)?;
    if action != DONE_ACTION {
        return None;
    }
    let summary = string_field(content, SUMMARY_KEY)?;
    Some(json!({ ACTION_KEY: DONE_ACTION, SUMMARY_KEY: summary }))
}

fn string_field(content: &str, key: &str) -> Option<String> {
    let quoted_key = format!("\"{key}\"");
    let after_key = &content[content.find(&quoted_key)? + quoted_key.len()..];
    let value = after_key
        .trim_start()
        .strip_prefix(KEY_VALUE_SEPARATOR)?
        .trim_start();
    Deserializer::from_str(value)
        .into_iter::<String>()
        .next()?
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_done_reply_keeps_its_summary() {
        let content = "{\n  \"action\": \"done\",\n  \"summary\": \"**Ownership** `println!(\\\"{}\\\")`\"\",\n  \"summary\": \"dup\"\n}";
        let action = recover_final_answer(content).unwrap();
        assert_eq!(action[SUMMARY_KEY], "**Ownership** `println!(\"{}\")`");
    }

    #[test]
    fn other_actions_are_not_recovered() {
        assert_eq!(
            recover_final_answer(r#"{"action": "click", "summary": "x""#),
            None
        );
    }
}
