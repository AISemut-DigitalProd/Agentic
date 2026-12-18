use super::model_spec::ModelSpec;

const TAG_SEPARATORS: [char; 3] = [',', ';', ' '];
const EFFORT_KEYS: [&str; 2] = ["effort", "reasoning"];
const NO_EFFORT_TAG: &str = "noeffort";

pub fn reasoning_effort(
    spec: &ModelSpec,
    global_override: Option<&'static str>,
) -> Option<&'static str> {
    if has_no_effort_tag(spec) {
        return None;
    }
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

fn has_no_effort_tag(spec: &ModelSpec) -> bool {
    spec.tags
        .split(TAG_SEPARATORS)
        .any(|tag| tag.trim().eq_ignore_ascii_case(NO_EFFORT_TAG))
}

pub fn normalize_global_effort(value: &str) -> Option<&'static str> {
    match normalize_effort(value) {
        Some("xhigh") => Some("max"),
        effort => effort,
    }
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
