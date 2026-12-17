pub const MIN_ARTIFACT_BYTES: usize = 80;
const FULL_SCORE: i32 = 100;
const EMPTY_PENALTY: i32 = 60;
const TRUNCATED_PENALTY: i32 = 30;
const CHART_PENALTY: i32 = 15;
const PLACEHOLDER_PENALTY: i32 = 15;
const MOTION_PENALTY: i32 = 10;
const SCRIPT_PENALTY: i32 = 10;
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
    pub score: u8,
    pub issues: Vec<String>,
    pub repair_hint: Option<String>,
}

struct Findings {
    score: i32,
    issues: Vec<String>,
    hints: Vec<String>,
}

impl Findings {
    fn flag(&mut self, issue: String, hint: String, penalty: i32) {
        self.issues.push(issue);
        self.hints.push(hint);
        self.score -= penalty;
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
        issues: Vec::new(),
        hints: Vec::new(),
    };
    check_size(&mut found, kind, html);
    check_structure(&mut found, html, &lower);
    check_scripts(&mut found, &lower);
    JudgeVerdict {
        ok: found.issues.is_empty(),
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
            "Pass valid numeric chart data via labels+values or data: [{x, y}].".into(),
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
