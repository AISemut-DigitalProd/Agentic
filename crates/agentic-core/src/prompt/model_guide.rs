pub const FULL_GUIDE: &str = include_str!("../../assets/prompts/model_guide_full.md");
pub const COMPACT_GUIDE: &str = include_str!("../../assets/prompts/model_guide_compact.md");

const COMPACT_MODEL_MARKERS: &[&str] = &[
    ":free", "-free", "-mini", "-nano", "lite", "flash-8b", "small", "tiny", "-1b", "-3b", "-7b",
    "-8b", "-9b", "-14b",
];

pub fn model_guide(model_id: &str) -> &'static str {
    let id = model_id.to_lowercase();
    if COMPACT_MODEL_MARKERS
        .iter()
        .any(|marker| id.contains(marker))
    {
        return COMPACT_GUIDE;
    }
    FULL_GUIDE
}
