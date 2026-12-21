use std::time::Instant;

use super::observation_event::Observation;

pub const OCR_FALLBACK_HEADER: &str =
    "OCR (tesseract) of the viewport, {x,y} centers usable with click_xy:";
pub const OCR_EMPTY: &str = "(no readable text)";

pub fn ocr_section(ocr: Result<String, String>) -> String {
    match ocr {
        Ok(text) if text.trim().is_empty() => format!("{OCR_FALLBACK_HEADER}\n{OCR_EMPTY}"),
        Ok(text) => format!("{OCR_FALLBACK_HEADER}\n{text}"),
        Err(error) => format!("OCR fallback failed: {error}"),
    }
}

pub fn screenshot_ocr_observation(path: &str, ocr: Result<String, String>) -> Observation {
    let text = format!(
        "Screenshot saved to {path} (no vision model configured; text read by OCR instead).\n{}",
        ocr_section(ocr)
    );
    Observation::new(text, Instant::now()).verified(true)
}

pub fn visual_ocr_observation(
    path: &str,
    question: &str,
    ocr: Result<String, String>,
) -> Observation {
    let question = question.trim();
    let asked = if question.is_empty() {
        String::new()
    } else {
        format!(
            " Validation question: {question}. Answer from this OCR text and visual map; colors and shapes are approximate without a vision model."
        )
    };
    let text = format!(
        "inspect_visual: no vision model configured, so the viewport snapshot {path} was read with OCR.{asked}\n{}",
        ocr_section(ocr)
    );
    Observation::new(text, Instant::now()).verified(true)
}

pub fn image_description_observation(
    path: &str,
    question: &str,
    seen: Result<String, String>,
) -> Observation {
    let question = question.trim();
    let asked = if question.is_empty() {
        String::new()
    } else {
        format!(" Question: {question}.")
    };
    let body = match seen {
        Ok(text) if text.trim().is_empty() => OCR_EMPTY.to_string(),
        Ok(text) => text,
        Err(error) => format!("describe_image failed: {error}"),
    };
    let text = format!(
        "describe_image {path} (OCR text and visual map, coordinates are image pixels).{asked}\n{body}"
    );
    Observation::new(text, Instant::now()).verified(true)
}
