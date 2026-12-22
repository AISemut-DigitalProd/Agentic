use serde_json::Value;

use crate::marks::{Mark, MarkSnapshot};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScreenSnapshot {
    pub url: String,
    pub dialog: Option<String>,
    pub text_lines: Vec<String>,
    pub marks: Vec<Mark>,
}

impl ScreenSnapshot {
    pub fn parse(raw: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(raw).ok()?;
        Some(Self::from_value(&value))
    }

    pub fn from_value(value: &Value) -> Self {
        Self {
            url: text_field(value, "url"),
            dialog: Some(text_field(value, "dialog")).filter(|title| !title.is_empty()),
            text_lines: text_field(value, "text")
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_string)
                .collect(),
            marks: MarkSnapshot::from_value(value)
                .map(|snapshot| snapshot.marks)
                .unwrap_or_default(),
        }
    }
}

fn text_field(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_page_fields() {
        let raw = r#"{"url":"https://a.id","dialog":"Masuk","text":"Halo\n\n Dunia ","snapshot":2,"marks":[{"n":1,"role":"button","label":"OK"}]}"#;
        let snapshot = ScreenSnapshot::parse(raw).unwrap();
        assert_eq!(snapshot.url, "https://a.id");
        assert_eq!(snapshot.dialog.as_deref(), Some("Masuk"));
        assert_eq!(snapshot.text_lines, vec!["Halo", "Dunia"]);
        assert_eq!(snapshot.marks.len(), 1);
    }

    #[test]
    fn empty_dialog_is_none_and_bad_json_fails() {
        let snapshot = ScreenSnapshot::parse(r#"{"url":"u","dialog":""}"#).unwrap();
        assert!(snapshot.dialog.is_none());
        assert!(ScreenSnapshot::parse("nope").is_none());
    }
}
