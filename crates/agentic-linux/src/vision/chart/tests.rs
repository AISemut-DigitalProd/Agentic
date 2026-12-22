use super::{CHART_HEADER, ESTIMATE_MARK, describe_chart};
use crate::ocr::OcrLine;
use crate::vision::pixels::Pixels;

const WIDTH: u32 = 200;
const HEIGHT: u32 = 150;
const AXIS_X: u32 = 20;
const BASELINE_Y: u32 = 130;
const AXIS_TOP: u32 = 10;
const BLACK: [u8; 3] = [0, 0, 0];
const BAR_COLOR: [u8; 3] = [200, 40, 40];
const BAR_WIDTH: u32 = 20;
const BAR_GAP: u32 = 20;
const MAX_ERROR_PERCENT: f64 = 10.0;
const TICK_HALF_HEIGHT: i32 = 5;
const LABEL_TOP: i32 = 135;

fn chart_image(heights: &[u32]) -> Pixels {
    let mut rgb = vec![255u8; (WIDTH * HEIGHT * 3) as usize];
    let mut paint = |x: u32, y: u32, color: [u8; 3]| {
        let offset = ((y * WIDTH + x) * 3) as usize;
        rgb[offset..offset + 3].copy_from_slice(&color);
    };
    for y in AXIS_TOP..=BASELINE_Y {
        paint(AXIS_X, y, BLACK);
    }
    for x in AXIS_X..WIDTH - 10 {
        paint(x, BASELINE_Y, BLACK);
    }
    for (index, height) in heights.iter().enumerate() {
        let left = AXIS_X + BAR_GAP + index as u32 * (BAR_WIDTH + BAR_GAP);
        for x in left..left + BAR_WIDTH {
            for y in BASELINE_Y - height..BASELINE_Y {
                paint(x, y, BAR_COLOR);
            }
        }
    }
    Pixels::from_rgb(WIDTH, HEIGHT, rgb).expect("valid synthetic image")
}

fn tick(text: &str, y: u32) -> OcrLine {
    OcrLine {
        text: text.to_string(),
        left: 2,
        top: y as i32 - TICK_HALF_HEIGHT,
        right: 15,
        bottom: y as i32 + TICK_HALF_HEIGHT,
    }
}

fn label(text: &str, index: u32) -> OcrLine {
    let left = (AXIS_X + BAR_GAP + index * (BAR_WIDTH + BAR_GAP)) as i32;
    OcrLine {
        text: text.to_string(),
        left,
        top: LABEL_TOP,
        right: left + BAR_WIDTH as i32,
        bottom: LABEL_TOP + 2 * TICK_HALF_HEIGHT,
    }
}

fn estimated_values(report: &str) -> Vec<f64> {
    report
        .lines()
        .skip(1)
        .map(|line| {
            let value = line.split('~').nth(1).expect("estimate present");
            value
                .split_whitespace()
                .next()
                .and_then(|number| number.parse().ok())
                .expect("numeric estimate")
        })
        .collect()
}

fn error_percent(estimate: f64, truth: f64) -> f64 {
    (estimate - truth).abs() / truth * 100.0
}

#[test]
fn estimates_bar_values_within_ten_percent() {
    let heights = [50, 80, 25];
    let lines = vec![
        tick("0", BASELINE_Y),
        tick("100", BASELINE_Y - 100),
        label("Jan", 0),
        label("Feb", 1),
        label("Mar", 2),
    ];
    let report = describe_chart(&chart_image(&heights), &lines).expect("chart found");
    assert!(report.starts_with(CHART_HEADER));
    assert!(report.contains("Jan: ") && report.contains("Mar: "));
    let rows: Vec<&str> = report.lines().skip(1).collect();
    assert_eq!(rows.len(), heights.len());
    assert!(rows.iter().all(|row| row.contains(ESTIMATE_MARK)));
    for (estimate, height) in estimated_values(&report).iter().zip(heights) {
        assert!(error_percent(*estimate, f64::from(height)) < MAX_ERROR_PERCENT);
    }
}

#[test]
fn uses_a_scaled_axis_with_nonzero_step() {
    let heights = [40, 100];
    let lines = vec![tick("0", BASELINE_Y), tick("500", BASELINE_Y - 100)];
    let report = describe_chart(&chart_image(&heights), &lines).expect("chart found");
    let truths = [200.0, 500.0];
    for (estimate, truth) in estimated_values(&report).iter().zip(truths) {
        assert!(error_percent(*estimate, truth) < MAX_ERROR_PERCENT);
    }
}

#[test]
fn falls_back_to_relative_heights_without_ticks() {
    let report = describe_chart(&chart_image(&[100, 50]), &[]).expect("chart found");
    assert!(report.contains("#1: ~100% tertinggi"));
    assert!(report.contains("#2: ~50% tertinggi"));
}

#[test]
fn blank_image_is_not_a_chart() {
    let blank = Pixels::from_rgb(WIDTH, HEIGHT, vec![255; (WIDTH * HEIGHT * 3) as usize])
        .expect("valid blank image");
    assert_eq!(describe_chart(&blank, &[]), None);
}
