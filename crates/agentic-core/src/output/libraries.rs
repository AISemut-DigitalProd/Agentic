use std::sync::OnceLock;

use regex::Regex;

pub const ECHARTS_JS: &str = include_str!("../../assets/vendor/echarts.min.js");
pub const CHARTJS_JS: &str = include_str!("../../assets/vendor/chart.umd.js");

struct ChartLibrary {
    source_pattern: &'static str,
    usage_markers: &'static [&'static str],
    global_probe: &'static str,
    code: &'static str,
}

const LIBRARIES: [ChartLibrary; 2] = [
    ChartLibrary {
        source_pattern: r"echarts",
        usage_markers: &["echarts.init("],
        global_probe: "ECHARTS_INLINED",
        code: ECHARTS_JS,
    },
    ChartLibrary {
        source_pattern: r"chart(?:\.js|\.umd|\.min|js)",
        usage_markers: &["new Chart(", "new chart("],
        global_probe: "CHARTJS_INLINED",
        code: CHARTJS_JS,
    },
];

const SCRIPT_TAG_PATTERN: &str =
    r#"(?is)<script\b[^>]*\bsrc\s*=\s*["']([^"']*)["'][^>]*>\s*</script\s*>"#;
const EXTERNAL_SCRIPT_PATTERN: &str =
    r#"(?is)<script\b[^>]*\bsrc\s*=\s*["']\s*(?:https?:)?//[^"']*["']"#;

fn script_tag_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| Regex::new(SCRIPT_TAG_PATTERN).expect("script tag pattern is valid"))
}

fn external_script_regex() -> &'static Regex {
    static REGEX: OnceLock<Regex> = OnceLock::new();
    REGEX.get_or_init(|| {
        Regex::new(EXTERNAL_SCRIPT_PATTERN).expect("external script pattern is valid")
    })
}

fn inline_tag(library: &ChartLibrary) -> String {
    format!(
        "<script data-inlined=\"{}\">{}</script>",
        library.global_probe, library.code
    )
}

fn matches_library(source: &str, library: &ChartLibrary) -> bool {
    Regex::new(&format!("(?i){}", library.source_pattern))
        .map(|pattern| pattern.is_match(source))
        .unwrap_or(false)
}

fn replace_library_tags(html: &str, library: &ChartLibrary) -> (String, bool) {
    let mut replaced = false;
    let output = script_tag_regex().replace_all(html, |captures: &regex::Captures| {
        let source = captures.get(1).map_or("", |found| found.as_str());
        if !matches_library(source, library) {
            return captures[0].to_string();
        }
        if replaced {
            return String::new();
        }
        replaced = true;
        inline_tag(library)
    });
    (output.into_owned(), replaced)
}

fn inject_before_first_script(html: &str, library: &ChartLibrary) -> String {
    let lower = html.to_ascii_lowercase();
    let position = lower
        .find("<script")
        .or_else(|| lower.find("</head>"))
        .or_else(|| lower.find("<body"))
        .unwrap_or(0);
    let mut output = String::with_capacity(html.len() + library.code.len() + 64);
    output.push_str(&html[..position]);
    output.push_str(&inline_tag(library));
    output.push_str(&html[position..]);
    output
}

fn inline_library(html: String, library: &ChartLibrary) -> String {
    if html.contains(library.global_probe) {
        return html;
    }
    let (html, replaced) = replace_library_tags(&html, library);
    if replaced {
        return html;
    }
    let used = library
        .usage_markers
        .iter()
        .any(|marker| html.contains(marker));
    if used {
        inject_before_first_script(&html, library)
    } else {
        html
    }
}

pub fn inline_chart_libraries(html: &str) -> String {
    LIBRARIES.iter().fold(html.to_string(), |current, library| {
        inline_library(current, library)
    })
}

pub fn external_script_count(html: &str) -> usize {
    external_script_regex().find_iter(html).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cdn_echarts_tag_is_replaced_with_inline_code() {
        let html = r#"<html><head><script src="https://cdn.jsdelivr.net/npm/echarts@5/dist/echarts.min.js"></script></head><body><script>echarts.init(x)</script></body></html>"#;
        let output = inline_chart_libraries(html);
        assert!(!output.contains("cdn.jsdelivr"));
        assert!(output.contains("ECHARTS_INLINED"));
        assert_eq!(external_script_count(&output), 0);
    }

    #[test]
    fn chartjs_usage_without_tag_gets_library_injected_first() {
        let html =
            "<html><body><canvas id=c></canvas><script>new Chart(c, {})</script></body></html>";
        let output = inline_chart_libraries(html);
        let library_at = output.find("CHARTJS_INLINED").unwrap();
        let usage_at = output.find("new Chart(c").unwrap();
        assert!(library_at < usage_at);
    }

    #[test]
    fn plain_html_is_left_alone() {
        let html = "<html><body><p>hi</p></body></html>";
        assert_eq!(inline_chart_libraries(html), html);
    }

    #[test]
    fn inlining_twice_does_not_duplicate() {
        let html = "<script>echarts.init(a)</script>";
        let once = inline_chart_libraries(html);
        assert_eq!(inline_chart_libraries(&once).len(), once.len());
    }
}
