use agentic_core::prompt::{PromptContext, build_runtime_note, format_local_date_time};

const NEW_YEAR_EVE_UTC: u64 = 1_798_675_200;
const JAKARTA_OFFSET_SECS: i64 = 7 * 3_600;
const NEWFOUNDLAND_OFFSET_SECS: i64 = -(3 * 3_600 + 30 * 60);

fn note_with_time(current_time: &str) -> String {
    build_runtime_note(&PromptContext {
        base_prompt: "",
        current_url: "",
        current_time,
        current_step: 1,
        soft_step_limit: 0,
        cycle: 1,
        milestones: &[],
        handoff_block: "",
        extra_context: "",
        near_token_limit: false,
    })
}

#[test]
fn local_time_applies_the_utc_offset() {
    assert_eq!(
        format_local_date_time(NEW_YEAR_EVE_UTC, JAKARTA_OFFSET_SECS),
        "2026-12-31 07:00 (UTC+07:00)"
    );
}

#[test]
fn negative_offsets_can_cross_back_a_day() {
    assert_eq!(
        format_local_date_time(NEW_YEAR_EVE_UTC, NEWFOUNDLAND_OFFSET_SECS),
        "2026-12-30 20:30 (UTC-03:30)"
    );
}

#[test]
fn runtime_note_states_the_current_date_and_time() {
    let note = note_with_time("2026-12-31 07:00 (UTC+07:00)");
    assert!(note.contains("- Current local date/time: 2026-12-31 07:00 (UTC+07:00)"));
}

#[test]
fn runtime_note_omits_an_unknown_time() {
    assert!(!note_with_time("").contains("Current local date/time"));
}
