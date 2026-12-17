use agentic_core::agent::{
    NO_VISION_MESSAGE, OCR_EMPTY, OCR_FALLBACK_HEADER, ObservationStore, RECALL_CHARS,
    image_description_observation, recall_observation, screenshot_observation,
    screenshot_ocr_observation, visual_observation, visual_ocr_observation,
};

const PATH: &str = "/data/agent-evidence/step-1.png";

#[test]
fn screenshot_without_vision_is_text_only() {
    let observation = screenshot_observation(PATH, None);
    assert!(observation.attachments.is_empty());
    assert!(observation.verified);
    assert_eq!(
        observation.text,
        format!(
            "Screenshot saved to {PATH} (no vision model configured; inspect via DOM/OCR or configure a vision model to validate visually)."
        )
    );
}

#[test]
fn screenshot_with_vision_attaches_png() {
    let observation = screenshot_observation(PATH, Some("QUJD".into()));
    assert!(
        observation
            .text
            .starts_with(&format!("Screenshot PNG tersimpan di {PATH}."))
    );
    let url = &observation.attachments[0]["image_url"]["url"];
    assert_eq!(url, "data:image/png;base64,QUJD");
    assert_eq!(observation.attachments[0]["type"], "image_url");
}

#[test]
fn inspect_visual_question_variant() {
    let plain = visual_observation("/v.jpg", "QUJD", "  ");
    assert!(plain.text.contains("gunakan koordinat viewport {x,y}"));
    let asked = visual_observation("/v.jpg", "QUJD", "Apakah tombol terlihat?");
    assert!(
        asked
            .text
            .contains("Pertanyaan validasi: Apakah tombol terlihat?.")
    );
    assert_eq!(
        asked.attachments[0]["image_url"]["url"],
        "data:image/jpeg;base64,QUJD"
    );
    assert!(NO_VISION_MESSAGE.starts_with("inspect_visual is unavailable"));
}

#[test]
fn recall_unknown_observation() {
    let store = ObservationStore::default();
    assert_eq!(
        recall_observation(&store, "obs#9"),
        "[obs#9] Observasi 'obs#9' tidak ditemukan."
    );
}

#[test]
fn recall_truncates_to_6000() {
    let mut store = ObservationStore::default();
    let id = store.insert("x".repeat(RECALL_CHARS + 500));
    assert_eq!(id, "obs#1");
    let recalled = recall_observation(&store, &id);
    assert_eq!(recalled.len(), "[obs#1] ".len() + RECALL_CHARS);
    store.clear();
    assert!(store.get("obs#1").is_none());
}

#[test]
fn screenshot_ocr_fallback_carries_text_with_coordinates() {
    let observation = screenshot_ocr_observation(PATH, Ok("(80,21) Hello".into()));
    assert!(observation.attachments.is_empty());
    assert!(observation.verified);
    assert!(observation.text.contains("text read by OCR instead"));
    assert!(
        observation
            .text
            .ends_with(&format!("{OCR_FALLBACK_HEADER}\n(80,21) Hello"))
    );
}

#[test]
fn visual_ocr_fallback_keeps_the_question_and_reports_failures() {
    let asked = visual_ocr_observation(PATH, " where is Submit? ", Ok(" ".into()));
    assert!(
        asked
            .text
            .contains("Pertanyaan validasi: where is Submit?.")
    );
    assert!(asked.text.ends_with(OCR_EMPTY));
    let failed = visual_ocr_observation(PATH, "", Err("tesseract missing".into()));
    assert!(
        failed
            .text
            .ends_with("OCR fallback failed: tesseract missing")
    );
    assert!(!failed.text.contains("Pertanyaan"));
}

#[test]
fn describe_image_reports_the_map_question_and_failures() {
    let seen = image_description_observation(PATH, " what is red? ", Ok("- red circle".into()));
    assert!(seen.verified);
    assert!(seen.text.contains("coordinates are image pixels"));
    assert!(seen.text.contains("Pertanyaan: what is red?."));
    assert!(seen.text.ends_with("- red circle"));
    let empty = image_description_observation(PATH, "", Ok(" ".into()));
    assert!(empty.text.ends_with(OCR_EMPTY));
    let failed = image_description_observation(PATH, "", Err("not found".into()));
    assert!(failed.text.ends_with("describe_image failed: not found"));
}
