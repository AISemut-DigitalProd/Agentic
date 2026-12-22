use serde_json::Value;

const SNAPSHOT_FIELD: &str = "snapshot";
const MARKS_FIELD: &str = "marks";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub number: u32,
    pub role: String,
    pub label: String,
    pub x: i64,
    pub y: i64,
    pub disabled: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MarkSnapshot {
    pub id: u64,
    pub marks: Vec<Mark>,
}

impl MarkSnapshot {
    pub fn parse(raw: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(raw).ok()?;
        Self::from_value(&value)
    }

    pub fn from_value(value: &Value) -> Option<Self> {
        let id = value.get(SNAPSHOT_FIELD)?.as_u64()?;
        let marks = value
            .get(MARKS_FIELD)?
            .as_array()?
            .iter()
            .filter_map(parse_mark)
            .collect();
        Some(Self { id, marks })
    }
}

fn parse_mark(value: &Value) -> Option<Mark> {
    Some(Mark {
        number: u32::try_from(value.get("n")?.as_u64()?).ok()?,
        role: text_field(value, "role"),
        label: text_field(value, "label"),
        x: value.get("x").and_then(Value::as_i64).unwrap_or_default(),
        y: value.get("y").and_then(Value::as_i64).unwrap_or_default(),
        disabled: value
            .get("disabled")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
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

    const RAW: &str = r#"{"snapshot":7,"marks":[{"n":1,"role":"button","label":"Bayar","x":10,"y":20,"disabled":true},{"n":2,"role":"link","label":"Home","x":1,"y":2}]}"#;

    #[test]
    fn parses_id_and_marks() {
        let snapshot = MarkSnapshot::parse(RAW).unwrap();
        assert_eq!(snapshot.id, 7);
        assert_eq!(snapshot.marks.len(), 2);
        assert!(snapshot.marks[0].disabled);
        assert_eq!(snapshot.marks[1].label, "Home");
    }

    #[test]
    fn missing_fields_give_none() {
        assert!(MarkSnapshot::parse("{}").is_none());
        assert!(MarkSnapshot::parse("not json").is_none());
        assert!(MarkSnapshot::parse(r#"{"snapshot":1}"#).is_none());
    }

    #[test]
    fn skips_marks_without_number() {
        let snapshot =
            MarkSnapshot::parse(r#"{"snapshot":1,"marks":[{"role":"button"}]}"#).unwrap();
        assert!(snapshot.marks.is_empty());
    }
}
