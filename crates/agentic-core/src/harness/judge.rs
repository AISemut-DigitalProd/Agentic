use crate::output::external_script_count;

pub const MIN_ARTIFACT_BYTES: usize = 80;
const FULL_SCORE: i32 = 100;
const EMPTY_PENALTY: i32 = 60;
const TRUNCATED_PENALTY: i32 = 30;
const CHART_PENALTY: i32 = 15;
const PLACEHOLDER_PENALTY: i32 = 15;
const MOTION_PENALTY: i32 = 10;
const SCRIPT_PENALTY: i32 = 10;
const EXTERNAL_PENALTY: i32 = 20;
const BROKEN_PENALTY: i32 = 15;
const DEFAULT_KIND: &str = "artifact";
const EMPTY_CHART: &str = "No chart data.";
const ANIMATION_MARKERS: [&str; 4] = [
    "@keyframes",
    "requestanimationframe",
    "<animate",
    ".animate(",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgeVerdict {
    pub ok: bool,
    pub broken: bool,
    pub score: u8,
    pub issues: Vec<String>,
    pub repair_hint: Option<String>,
}

struct Findings {
    score: i32,
    broken: bool,
    issues: Vec<String>,
    hints: Vec<String>,
}

impl Findings {
    fn flag(&mut self, issue: String, hint: String, penalty: i32) {
        self.issues.push(issue);
        self.hints.push(hint);
        self.score -= penalty;
        self.broken |= penalty >= BROKEN_PENALTY;
    }
}

pub fn judge_deliverable(kind: &str, html: &str) -> JudgeVerdict {
    let kind = match kind.trim() {
        "" => DEFAULT_KIND,
        kind => kind,
    };
    let lower = html.to_lowercase();
    let mut found = Findings {
        score: FULL_SCORE,
        broken: false,
        issues: Vec::new(),
        hints: Vec::new(),
    };
    check_size(&mut found, kind, html);
    check_structure(&mut found, html, &lower);
    check_scripts(&mut found, &lower);
    check_external(&mut found, html);
    JudgeVerdict {
        ok: found.issues.is_empty(),
        broken: found.broken,
        score: u8::try_from(found.score.clamp(0, FULL_SCORE)).unwrap_or_default(),
        issues: found.issues,
        repair_hint: (!found.hints.is_empty()).then(|| found.hints.join(" ")),
    }
}

fn check_size(found: &mut Findings, kind: &str, html: &str) {
    if html.len() < MIN_ARTIFACT_BYTES {
        found.flag(
            format!("artifact is empty or too small ({} bytes)", html.len()),
            format!("Regenerate a complete {kind} document."),
            EMPTY_PENALTY,
        );
    }
}

fn check_structure(found: &mut Findings, html: &str, lower: &str) {
    if !lower.contains("</html>") || !lower.contains("</body>") {
        found.flag(
            "missing closing </body> or </html> (output likely truncated)".into(),
            "Close </body></html>; use render_html with mode \"append\" or a more concise structure.".into(),
            TRUNCATED_PENALTY,
        );
    }
    if html.contains(EMPTY_CHART) {
        found.flag(
            "chart rendered without data".into(),
            "Pass real numeric chart data: labels+values, series: [{name, data}], data: [{x, y}], or OHLC rows data: [{time, open, high, low, close}] with chart_type \"candlestick\".".into(),
            CHART_PENALTY,
        );
    }
    if html.contains("TODO:") || lower.contains("lorem ipsum") || html.contains("// ...") {
        found.flag(
            "artifact contains unfilled placeholders".into(),
            "Replace TODO/Lorem ipsum/placeholder comments with real content.".into(),
            PLACEHOLDER_PENALTY,
        );
    }
    let animated = ANIMATION_MARKERS
        .iter()
        .any(|marker| lower.contains(marker));
    if animated && !lower.contains("prefers-reduced-motion") {
        found.flag(
            "animation lacks prefers-reduced-motion fallback".into(),
            "Add @media (prefers-reduced-motion: reduce) that disables or simplifies the animation.".into(),
            MOTION_PENALTY,
        );
    }
}

fn check_scripts(found: &mut Findings, lower: &str) {
    let open = lower.matches("<script").count();
    let close = lower.matches("</script").count();
    if open != close {
        found.flag(
            format!("unbalanced <script> tags ({open} open, {close} close)"),
            "Balance <script> and </script> tags.".into(),
            SCRIPT_PENALTY,
        );
    }
}

fn check_external(found: &mut Findings, html: &str) {
    let external = external_script_count(html);
    if external > 0 {
        found.flag(
            format!("{external} external <script src> cannot load (artifacts are offline)"),
            "Drop CDN scripts: ECharts and Chart.js are inlined automatically, anything else must be written inline.".into(),
            EXTERNAL_PENALTY,
        );
    }
}
