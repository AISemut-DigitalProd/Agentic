use super::grid::{GRID_COLUMNS, GRID_ROWS, layout_rows};
use super::pixels::Pixels;
use super::regions::{Region, find_regions};
use super::samples::sample;
use crate::ocr::OcrLine;

pub const VISUAL_MAP_HEADER: &str =
    "Visual map (approximate colors and shapes, {x,y} centers usable with click_xy):";
pub const NO_SHAPES: &str = "(no distinct shapes)";
const MAX_REGIONS: usize = 15;
const TEXT_COLORS: [&str; 2] = ["black", "dark gray"];

pub fn describe_scene(pixels: &Pixels, lines: &[OcrLine], factor: f64) -> String {
    let samples = sample(pixels);
    let mut regions: Vec<Region> = find_regions(&samples)
        .into_iter()
        .filter(|region| !is_text_glyph(region, lines))
        .collect();
    regions.sort_by_key(|region| std::cmp::Reverse(region.samples));
    regions.truncate(MAX_REGIONS);
    regions.sort_by_key(|region| (region.top, region.left));
    let listing: Vec<String> = regions
        .iter()
        .map(|region| describe_region(region, lines, factor))
        .collect();
    let shapes = if listing.is_empty() {
        NO_SHAPES.to_string()
    } else {
        listing.join("\n")
    };
    format!(
        "{VISUAL_MAP_HEADER}\n{shapes}\nLayout grid {GRID_COLUMNS}x{GRID_ROWS} (dominant color per cell, rows top to bottom):\n{}",
        layout_rows(&samples).join("\n")
    )
}

fn describe_region(region: &Region, lines: &[OcrLine], factor: f64) -> String {
    let scale = |value: u32| scaled(value, factor);
    let text: Vec<&str> = lines
        .iter()
        .filter(|line| region.contains(line.center()))
        .map(|line| line.text.as_str())
        .collect();
    let label = if text.is_empty() {
        String::new()
    } else {
        format!(", text \"{}\"", text.join(" / "))
    };
    format!(
        "- {} {} center ({},{}), {}x{} px{label}",
        region.color,
        region.shape,
        scale(region.center.0),
        scale(region.center.1),
        scale(region.right - region.left),
        scale(region.bottom - region.top),
    )
}

fn is_text_glyph(region: &Region, lines: &[OcrLine]) -> bool {
    TEXT_COLORS.contains(&region.color.as_str())
        && lines.iter().any(|line| {
            let pad = line.bottom - line.top;
            region.left as i32 >= line.left - pad
                && region.right as i32 <= line.right + pad
                && region.top as i32 >= line.top - pad
                && region.bottom as i32 <= line.bottom + pad
        })
}

fn scaled(value: u32, factor: f64) -> i64 {
    if !factor.is_finite() || factor <= 0.0 {
        return i64::from(value);
    }
    (f64::from(value) / factor).round() as i64
}
