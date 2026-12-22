use serde::{Deserialize, Serialize};

const PLANNING_MARKERS: [&str; 6] = [
    "plan ",
    "rencana",
    "strategy",
    "strategi",
    "roadmap",
    "step by step",
];
const HARD_MARKERS: [&str; 8] = [
    "debug",
    "refactor",
    "implement",
    "architecture",
    "prove",
    "optimize",
    "migrate",
    "write code",
];
const JSON_MARKERS: [&str; 4] = ["json", "extract", "ekstrak", "parse into"];
const SUMMARIZE_MARKERS: [&str; 5] = ["summarize", "summary", "ringkas", "tl;dr", "rangkum"];
const CLASSIFY_MARKERS: [&str; 5] = [
    "classify",
    "categorize",
    "sentiment",
    "klasifikasi",
    "label",
];
const CHECK_MARKERS: [&str; 6] = [
    "yes or no",
    "ya atau tidak",
    "is this valid",
    "verify",
    "check if",
    "apakah",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    Summarize,
    Classify,
    JsonExtract,
    SmallCheck,
    Planning,
    HardStep,
}

impl TaskKind {
    pub const LIGHT: [TaskKind; 4] = [
        TaskKind::Summarize,
        TaskKind::Classify,
        TaskKind::JsonExtract,
        TaskKind::SmallCheck,
    ];

    pub fn is_light(self) -> bool {
        Self::LIGHT.contains(&self)
    }
}

fn mentions(text: &str, markers: &[&str]) -> bool {
    markers.iter().any(|marker| text.contains(marker))
}

pub fn classify_task(prompt: &str) -> TaskKind {
    let lowered = format!("{} ", prompt.to_lowercase());
    let ordered = [
        (&PLANNING_MARKERS[..], TaskKind::Planning),
        (&HARD_MARKERS[..], TaskKind::HardStep),
        (&JSON_MARKERS[..], TaskKind::JsonExtract),
        (&SUMMARIZE_MARKERS[..], TaskKind::Summarize),
        (&CLASSIFY_MARKERS[..], TaskKind::Classify),
        (&CHECK_MARKERS[..], TaskKind::SmallCheck),
    ];
    ordered
        .iter()
        .find(|(markers, _)| mentions(&lowered, markers))
        .map_or(TaskKind::HardStep, |(_, kind)| *kind)
}
