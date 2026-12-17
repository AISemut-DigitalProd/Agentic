mod attrs;
mod detect;
mod strip;
mod whitespace;

pub use detect::{
    VECTOR_CLIS, cli_search_dirs, detect_vector_clis, detect_vector_clis_in, doctor_report,
};

pub const MAX_SVG_BYTES: usize = 2 * 1024 * 1024;
pub const SVG_TOO_LARGE: &str = "SVG input is larger than 2 MiB.";
pub const NOT_SVG: &str = "input is not an SVG document: missing <svg>...</svg>.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptimizedSvg {
    pub svg: String,
    pub original_bytes: usize,
    pub optimized_bytes: usize,
}

pub fn optimize_svg(raw_svg: &str) -> Result<OptimizedSvg, String> {
    if raw_svg.len() > MAX_SVG_BYTES {
        return Err(SVG_TOO_LARGE.into());
    }
    let lower = raw_svg.to_ascii_lowercase();
    if !lower.contains("<svg") || !lower.contains("</svg>") {
        return Err(NOT_SVG.into());
    }
    let passes: [fn(&str) -> String; 6] = [
        strip::strip_directives,
        strip::strip_comments,
        strip::strip_metadata,
        strip::strip_empty_titles,
        attrs::strip_editor_attrs,
        whitespace::collapse_whitespace,
    ];
    let svg = passes
        .iter()
        .fold(raw_svg.to_string(), |current, pass| pass(&current));
    Ok(OptimizedSvg {
        original_bytes: raw_svg.len(),
        optimized_bytes: svg.len(),
        svg,
    })
}
