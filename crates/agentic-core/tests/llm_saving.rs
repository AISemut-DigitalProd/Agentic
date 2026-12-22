use agentic_core::llm::{
    FixedRam, ModelSpec, Reason, SavingPolicy, SavingsTracker, Target, TaskKind, classify_task,
    order_models_for, parse_meminfo_available_mb, route_task,
};

const ENOUGH_RAM_MB: u64 = 8_000;
const LOW_RAM_MB: u64 = 500;
const MIN_REDUCTION_PERCENT: f64 = 30.0;
const TOKENS_IN: u64 = 2_000;
const TOKENS_OUT: u64 = 400;
const LIGHT_TASKS: u64 = 7;

fn policy() -> SavingPolicy {
    SavingPolicy {
        local_model_label: "ollama".into(),
        cheap_model_label: "mini".into(),
        ..SavingPolicy::default()
    }
}

fn workload() -> Vec<&'static str> {
    vec![
        "Summarize this article about solar panels",
        "Classify the sentiment of this review",
        "Extract the invoice fields as JSON",
        "Check if this email address is valid",
        "Ringkas catatan rapat ini",
        "Make a plan for migrating the database",
        "Debug this failing integration test",
        "Implement the new retry logic",
        "Summarize the changelog",
        "Categorize these support tickets",
    ]
}

fn run(ram: &FixedRam, policy: &SavingPolicy) -> SavingsTracker {
    let tracker = SavingsTracker::new();
    for prompt in workload() {
        let decision = route_task(policy, ram, prompt);
        tracker.record(policy, &decision, TOKENS_IN, TOKENS_OUT);
    }
    tracker
}

#[test]
fn classifies_kinds() {
    assert_eq!(classify_task("Summarize this"), TaskKind::Summarize);
    assert_eq!(classify_task("classify the text"), TaskKind::Classify);
    assert_eq!(
        classify_task("extract fields as json"),
        TaskKind::JsonExtract
    );
    assert_eq!(classify_task("yes or no: is it done"), TaskKind::SmallCheck);
    assert_eq!(classify_task("make a plan for launch"), TaskKind::Planning);
    assert_eq!(classify_task("refactor the parser"), TaskKind::HardStep);
    assert_eq!(classify_task("something unclear"), TaskKind::HardStep);
}

#[test]
fn planning_wins_over_light_markers() {
    assert_eq!(
        classify_task("plan how to summarize the corpus"),
        TaskKind::Planning
    );
}

#[test]
fn light_goes_local_when_ram_is_enough() {
    let ram = FixedRam::new(ENOUGH_RAM_MB);
    let decision = route_task(&policy(), &ram, "Summarize this");
    assert_eq!(decision.target, Target::Local);
    assert_eq!(decision.reason, Reason::LocalAvailable);
}

#[test]
fn low_ram_skips_local_and_uses_cheap() {
    let ram = FixedRam::new(LOW_RAM_MB);
    let decision = route_task(&policy(), &ram, "Summarize this");
    assert_eq!(decision.target, Target::Cheap);
    assert_eq!(decision.reason, Reason::LowRam);
}

#[test]
fn ram_recovery_returns_to_local() {
    let ram = FixedRam::new(LOW_RAM_MB);
    ram.set(ENOUGH_RAM_MB);
    assert_eq!(
        route_task(&policy(), &ram, "Summarize this").target,
        Target::Local
    );
}

#[test]
fn unknown_ram_is_treated_as_low() {
    let decision = route_task(&policy(), &FixedRam::unknown(), "Summarize this");
    assert_eq!(decision.target, Target::Cheap);
}

#[test]
fn no_cheap_model_falls_back_to_main() {
    let mut settings = policy();
    settings.cheap_model_label.clear();
    let decision = route_task(&settings, &FixedRam::new(LOW_RAM_MB), "Summarize this");
    assert_eq!(decision.target, Target::Main);
    assert_eq!(decision.reason, Reason::NoCheapModel);
}

#[test]
fn heavy_long_and_disabled_stay_on_main() {
    let ram = FixedRam::new(ENOUGH_RAM_MB);
    assert_eq!(
        route_task(&policy(), &ram, "make a plan").target,
        Target::Main
    );
    let long = format!("Summarize {}", "x".repeat(policy().max_light_chars));
    assert_eq!(route_task(&policy(), &ram, &long).reason, Reason::TooLong);
    let mut off = policy();
    off.enabled = false;
    assert_eq!(
        route_task(&off, &ram, "Summarize this").reason,
        Reason::Disabled
    );
}

#[test]
fn model_order_puts_target_first() {
    let models: Vec<ModelSpec> = ["main", "mini", "ollama"]
        .iter()
        .map(|label| ModelSpec {
            label: (*label).into(),
            ..ModelSpec::default()
        })
        .collect();
    let ordered = order_models_for(&policy(), Target::Local, &models);
    assert_eq!(ordered[0].label, "ollama");
    let main_first = order_models_for(&policy(), Target::Main, &models);
    assert_eq!(main_first[0].label, "main");
}

#[test]
fn mixed_workload_cuts_cost_at_least_thirty_percent_with_local() {
    let report = run(&FixedRam::new(ENOUGH_RAM_MB), &policy()).report();
    assert_eq!(report.local_tasks, LIGHT_TASKS);
    assert_eq!(report.total_tasks, 10);
    assert!(report.saved_percent >= MIN_REDUCTION_PERCENT, "{report:?}");
}

#[test]
fn mixed_workload_cuts_cost_at_least_thirty_percent_on_cheap_only() {
    let report = run(&FixedRam::new(LOW_RAM_MB), &policy()).report();
    assert_eq!(report.cheap_tasks, LIGHT_TASKS);
    assert!(report.saved_percent >= MIN_REDUCTION_PERCENT, "{report:?}");
    assert_eq!(report.diverted_input_tokens, LIGHT_TASKS * TOKENS_IN);
    assert_eq!(report.diverted_output_tokens, LIGHT_TASKS * TOKENS_OUT);
}

#[test]
fn local_saves_more_than_cheap_and_disabled_saves_nothing() {
    let local = run(&FixedRam::new(ENOUGH_RAM_MB), &policy()).report();
    let cheap = run(&FixedRam::new(LOW_RAM_MB), &policy()).report();
    assert!(local.saved_cost_usd > cheap.saved_cost_usd);
    let mut off = policy();
    off.enabled = false;
    let none = run(&FixedRam::new(ENOUGH_RAM_MB), &off).report();
    assert_eq!(none.diverted_tasks(), 0);
    assert_eq!(none.saved_percent, 0.0);
}

#[test]
fn reset_clears_report() {
    let tracker = run(&FixedRam::new(ENOUGH_RAM_MB), &policy());
    tracker.reset();
    assert_eq!(tracker.report().total_tasks, 0);
}

#[test]
fn policy_defaults_apply_to_partial_json() {
    let parsed: SavingPolicy = serde_json::from_str(r#"{"cheap_model_label":"mini"}"#).unwrap();
    assert!(parsed.enabled);
    assert_eq!(parsed.cheap_model_label, "mini");
    assert_eq!(parsed.light_kinds.len(), 4);
}

#[test]
fn parses_meminfo() {
    let text = "MemTotal: 1 kB\nMemAvailable:    2048000 kB\n";
    assert_eq!(parse_meminfo_available_mb(text), Some(2000));
    assert_eq!(parse_meminfo_available_mb("MemTotal: 1 kB\n"), None);
}
