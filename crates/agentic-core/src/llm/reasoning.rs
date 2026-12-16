use super::model_spec::ModelSpec;

const TAG_SEPARATORS: [char; 3] = [',', ';', ' '];
const EFFORT_KEYS: [&str; 2] = ["effort", "reasoning"];

pub fn reasoning_effort(
    spec: &ModelSpec,
    global_override: Option<&'static str>,
) -> Option<&'static str> {
    if global_override.is_some() {
        return global_override;
    }
    let value = spec
        .tags
        .split(TAG_SEPARATORS)
        .filter_map(|tag| tag.split_once('='))
        .find(|(key, _)| is_effort_key(key))
        .map(|(_, value)| value)?;
    normalize_effort(value)
}

fn is_effort_key(key: &str) -> bool {
    EFFORT_KEYS
        .iter()
        .any(|k| key.trim().eq_ignore_ascii_case(k))
}

pub fn normalize_effort(value: &str) -> Option<&'static str> {
    match value.trim().to_ascii_lowercase().as_str() {
        "low" => Some("low"),
        "medium" | "med" => Some("medium"),
        "high" => Some("high"),
        "xhigh" => Some("xhigh"),
        "max" => Some("max"),
        _ => None,
    }
}
