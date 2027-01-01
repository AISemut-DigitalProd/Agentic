use agentic_core::harness::{
    MAX_PREFLIGHT_CHARS, OverlayKind, PreflightReport, format_preflight, judge_deliverable,
    reflect_contrast,
};

fn report() -> PreflightReport {
    PreflightReport {
        models_count: 3,
        orchestration_mode: "orchestrator".into(),
        orchestrator_label: "lead".into(),
        worker_labels: vec!["worker-a".into(), "worker-b".into()],
        python_sandbox: "offline (bwrap, stdlib only)".into(),
        mcp_servers_count: 4,
        skills_count: 162,
        ..PreflightReport::default()
    }
}

#[test]
fn preflight_block_is_compact_and_states_capabilities() {
    let text = format_preflight(&report());
    assert!(text.starts_with("[PREFLIGHT]"));
    for needle in [
        "models=3",
        "mode=orchestrator",
        "lead=lead",
        "worker-a+worker-b",
        "offline (bwrap, stdlib only)",
        "opencli=missing",
        "paperbanana=builtin-svg",
        "fibo=schema-only",
        "vectors=builtin",
        "mcp=4",
        "skills=162",
    ] {
        assert!(text.contains(needle), "missing {needle:?} in {text:?}");
    }
    let huge = PreflightReport {
        worker_labels: (0..40).map(|i| format!("worker-{i}-long-label")).collect(),
        ..report()
    };
    let capped = format_preflight(&huge);
    assert_eq!(capped.chars().count(), MAX_PREFLIGHT_CHARS);
    assert!(capped.ends_with('…'));
    let ready = PreflightReport {
        orchestrator_label: String::new(),
        worker_labels: Vec::new(),
        opencli_available: true,
        paperbanana_available: true,
        fibo_available: true,
        vector_clis: vec!["svgo".into(), "potrace".into()],
        ..report()
    };
    let text = format_preflight(&ready);
    for needle in [
        "lead=none",
        "workers=none",
        "opencli=installed",
        "paperbanana=installed",
        "fibo=ready",
        "vectors=builtin+svgo+potrace",
    ] {
        assert!(text.contains(needle), "missing {needle:?} in {text:?}");
    }
}

#[test]
fn reflector_turns_offline_python_into_guidance_and_recovery() {
    let failed = vec![(
        "execute_python".to_string(),
        "network unreachable while fetching API".to_string(),
    )];
    let lessons = reflect_contrast(&failed, &["web_extract".to_string()], "fetch API data");
    let python = lessons
        .iter()
        .find(|entry| entry.scope == "execute_python")
        .expect("python guidance");
    assert_eq!(python.kind, OverlayKind::ToolGuidance);
    assert!(python.lesson.contains("offline"));
    assert!(
        lessons
            .iter()
            .any(|entry| entry.kind == OverlayKind::DomainGuardrail && entry.scope == "workflow")
    );
}

#[test]
fn reflector_emits_openui_guidance_and_skips_runs_without_failure() {
    let failed = vec![(
        "render_openui".to_string(),
        "invalid chart data: labels missing".to_string(),
    )];
    let succeeded = vec!["render_openui".to_string(), "render_html".to_string()];
    let lessons = reflect_contrast(&failed, &succeeded, "render sales chart");
    assert!(
        lessons
            .iter()
            .any(|entry| entry.kind == OverlayKind::ToolGuidance && entry.scope == "render_openui")
    );
    assert!(
        lessons
            .iter()
            .any(|entry| entry.kind == OverlayKind::DomainGuardrail)
    );
    assert!(reflect_contrast(&[], &["web_search".to_string()], "search").is_empty());
}

#[test]
fn judge_flags_broken_artifacts_and_accepts_clean_html() {
    let empty = judge_deliverable("openui", "");
    assert!(!empty.ok && empty.score < 100 && empty.repair_hint.is_some());
    let truncated = judge_deliverable("html", &"<html><body>".repeat(20));
    assert!(
        truncated
            .issues
            .iter()
            .any(|issue| issue.contains("truncated"))
    );
    let chart = judge_deliverable(
        "openui",
        "<html><body><div>No chart data.</div><p>padding padding padding</p></body></html>",
    );
    assert!(chart.issues.iter().any(|issue| issue.contains("chart")));
    let placeholder = judge_deliverable(
        "html",
        "<html><body><p>Lorem ipsum dolor sit amet, consectetur adipiscing elit</p></body></html>",
    );
    assert!(
        placeholder
            .issues
            .iter()
            .any(|issue| issue.contains("placeholder"))
    );
    let scripts = judge_deliverable(
        "html",
        "<html><body><p>Chart padding padding padding padding padding</p><script>draw()</body></html>",
    );
    assert!(scripts.issues.iter().any(|issue| issue.contains("script")));
    let external = judge_deliverable(
        "html",
        "<html><head><script src=\"https://cdn.example.com/lib.js\"></script></head><body><p>padding padding padding</p></body></html>",
    );
    assert!(external.broken);
    assert!(
        external
            .issues
            .iter()
            .any(|issue| issue.contains("external"))
    );
    let motion = judge_deliverable(
        "html",
        "<html><head><style>@keyframes spin{}</style></head><body><p>spinning padding text</p></body></html>",
    );
    assert!(
        motion
            .issues
            .iter()
            .any(|issue| issue.contains("reduced-motion"))
    );
    let clean = judge_deliverable(
        "html",
        "<html><body><h1>Sales report</h1><p>All figures verified against the ledger.</p></body></html>",
    );
    assert!(clean.ok, "{:?}", clean.issues);
    assert_eq!(clean.score, 100);
    assert!(clean.repair_hint.is_none());
    let tiny = judge_deliverable("html", "<html><body><p>ok</p></body></html>");
    assert_eq!(tiny.score, 40);
    assert!(tiny.issues.iter().any(|issue| issue.contains("too small")));
}
