use super::lesson::{MAX_LESSON_KEYWORDS, OverlayKind, normalize_keywords};

const NETWORK_ERROR_MARKERS: [&str; 8] = [
    "network",
    "offline",
    "unreachable",
    "connection",
    "dns",
    "socket",
    "timed out",
    "ssl",
];
const FALLBACK_TOOLS: [&str; 7] = [
    "web_extract",
    "web_search",
    "render_openui",
    "render_html",
    "read_file",
    "write_file",
    "run_code",
];
const OFFLINE_ALTERNATIVES: [&str; 4] =
    ["web_search", "web_extract", "render_openui", "render_html"];
const CHART_ERROR_MARKERS: [&str; 5] = ["chart", "schema", "data", "labels", "values"];
const PYTHON_TOOL: &str = "execute_python";
const OPENUI_TOOL: &str = "render_openui";
const HTML_TOOL: &str = "render_html";
const WORKFLOW_SCOPE: &str = "workflow";
const MIN_TASK_WORD_CHARS: usize = 4;
const MAX_TASK_KEYWORDS: usize = 5;
const RECOVERY_TOOLS_SHOWN: usize = 3;
const PYTHON_LESSON: &str = "Python sandbox is offline (no network). Fetch data with web_search/web_extract and render with render_openui/render_html instead of asking execute_python to reach the internet.";
const OPENUI_LESSON: &str = "render_openui needs valid chart data (labels+values or data: [{x, y}]) and a well-formed component schema; normalize the payload before rendering.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reflection {
    pub kind: OverlayKind,
    pub scope: String,
    pub lesson: String,
    pub keywords: Vec<String>,
}

pub fn reflect_contrast(
    failed_tools: &[(String, String)],
    succeeded_tools: &[String],
    task: &str,
) -> Vec<Reflection> {
    let succeeded: Vec<String> = succeeded_tools.iter().map(|tool| lower(tool)).collect();
    let has = |name: &str| succeeded.iter().any(|tool| tool == name);
    let mut out: Vec<Reflection> = Vec::new();
    for (tool, error) in failed_tools {
        let tool = lower(tool);
        let error = error.to_lowercase();
        let offline = tool == PYTHON_TOOL
            && NETWORK_ERROR_MARKERS
                .iter()
                .any(|marker| error.contains(marker))
            && OFFLINE_ALTERNATIVES.iter().any(|name| has(name));
        if offline && !has_scope(&out, PYTHON_TOOL) {
            out.push(tool_guidance(
                PYTHON_TOOL,
                PYTHON_LESSON,
                &["execute_python", "python", "network", "offline"],
            ));
        }
        let chart = tool == OPENUI_TOOL
            && CHART_ERROR_MARKERS
                .iter()
                .any(|marker| error.contains(marker))
            && (has(OPENUI_TOOL) || has(HTML_TOOL));
        if chart && !has_scope(&out, OPENUI_TOOL) {
            out.push(tool_guidance(
                OPENUI_TOOL,
                OPENUI_LESSON,
                &["render_openui", "chart", "schema"],
            ));
        }
    }
    let failed_names: Vec<String> = failed_tools.iter().map(|(tool, _)| lower(tool)).collect();
    if let Some(recovery) = recovery_pattern(&failed_names, &succeeded, task) {
        out.push(recovery);
    }
    out
}

fn recovery_pattern(failed: &[String], succeeded: &[String], task: &str) -> Option<Reflection> {
    if failed.is_empty() || succeeded.is_empty() {
        return None;
    }
    let retried = failed.iter().any(|name| succeeded.contains(name));
    let fallback = succeeded
        .iter()
        .any(|name| FALLBACK_TOOLS.contains(&name.as_str()));
    if !retried && !fallback {
        return None;
    }
    let mut keywords: Vec<String> = failed.to_vec();
    keywords.extend(succeeded.iter().cloned());
    keywords.extend(task_keywords(task));
    let mut keywords = normalize_keywords(&keywords);
    keywords.truncate(MAX_LESSON_KEYWORDS);
    let worked: Vec<String> = succeeded
        .iter()
        .take(RECOVERY_TOOLS_SHOWN)
        .cloned()
        .collect();
    Some(Reflection {
        kind: OverlayKind::DomainGuardrail,
        scope: WORKFLOW_SCOPE.into(),
        lesson: format!(
            "Recovery pattern: {} failed, then {} worked. On failure switch tool or fix the payload instead of repeating the same call.",
            failed.join(", "),
            worked.join(", ")
        ),
        keywords,
    })
}

fn tool_guidance(scope: &str, lesson: &str, keywords: &[&str]) -> Reflection {
    Reflection {
        kind: OverlayKind::ToolGuidance,
        scope: scope.into(),
        lesson: lesson.into(),
        keywords: keywords.iter().map(|keyword| keyword.to_string()).collect(),
    }
}

fn has_scope(reflections: &[Reflection], scope: &str) -> bool {
    reflections
        .iter()
        .any(|reflection| reflection.scope == scope)
}

fn lower(text: &str) -> String {
    text.trim().to_lowercase()
}

fn task_keywords(task: &str) -> Vec<String> {
    let mut words: Vec<String> = task
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() >= MIN_TASK_WORD_CHARS)
        .map(str::to_string)
        .collect();
    words.sort();
    words.dedup();
    words.truncate(MAX_TASK_KEYWORDS);
    words
}
