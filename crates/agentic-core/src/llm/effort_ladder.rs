const EFFORT_MAX: &str = "max";
const EFFORT_XHIGH: &str = "xhigh";
const EFFORT_HIGH: &str = "high";
const EFFORT_MEDIUM: &str = "medium";
const EFFORT_LOW: &str = "low";
const MAX_EFFORT_REASONING_CHARS: usize = 20_000;
const HIGH_EFFORT_REASONING_CHARS: usize = 35_000;
const MEDIUM_EFFORT_REASONING_CHARS: usize = 60_000;

pub fn effort_ladder(current: Option<&'static str>) -> Vec<Option<&'static str>> {
    match current {
        Some(EFFORT_MAX) | Some(EFFORT_XHIGH) => {
            vec![current, Some(EFFORT_HIGH), Some(EFFORT_MEDIUM), None]
        }
        Some(EFFORT_HIGH) => vec![current, Some(EFFORT_MEDIUM), None],
        Some(EFFORT_MEDIUM) | Some(EFFORT_LOW) => vec![current, None],
        _ => vec![None],
    }
}

pub fn reasoning_char_limit(effort: Option<&str>) -> Option<usize> {
    match effort {
        Some(EFFORT_MAX) | Some(EFFORT_XHIGH) => Some(MAX_EFFORT_REASONING_CHARS),
        Some(EFFORT_HIGH) => Some(HIGH_EFFORT_REASONING_CHARS),
        Some(EFFORT_MEDIUM) => Some(MEDIUM_EFFORT_REASONING_CHARS),
        _ => None,
    }
}
