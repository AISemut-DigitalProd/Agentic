#[path = "support/tool_loop_calls.rs"]
mod tool_loop_calls;

use agentic_core::guard::{
    CYCLE_HALT_AFTER, CYCLE_MAX_PERIOD, CYCLE_WARN_AFTER, LoopSignal, ToolCallSignature,
    ToolLoopGuard, ToolLoopVerdict,
};
use serde_json::json;
use tool_loop_calls::{HARD_STOP, SOFT, signal_of, success};

fn call(tool: &str, target: &str) -> ToolCallSignature {
    ToolCallSignature::from_call(tool, &json!({"ref": target}))
}

fn play(
    guard: &mut ToolLoopGuard,
    sequence: &[(&str, &str, &str)],
    hard_stop: bool,
) -> Vec<ToolLoopVerdict> {
    sequence
        .iter()
        .map(|(tool, target, marker)| {
            guard.after_call(&call(tool, target), success(marker), hard_stop)
        })
        .collect()
}

fn repeat<'a>(
    pattern: &[(&'a str, &'a str, &'a str)],
    times: usize,
) -> Vec<(&'a str, &'a str, &'a str)> {
    pattern
        .iter()
        .cycle()
        .take(pattern.len() * times)
        .copied()
        .collect()
}

fn last_signal(verdicts: &[ToolLoopVerdict]) -> Option<(LoopSignal, u32)> {
    verdicts.last().and_then(signal_of)
}

#[test]
fn alternating_pair_warns_on_the_second_cycle() {
    let mut guard = ToolLoopGuard::default();
    let pattern = [("read_file", "a", "ra"), ("grep", "b", "rb")];
    let verdicts = play(&mut guard, &repeat(&pattern, 2), SOFT);
    assert_eq!(
        last_signal(&verdicts),
        Some((LoopSignal::CycleWarning, CYCLE_WARN_AFTER))
    );
    let earlier = signal_of(&verdicts[verdicts.len() - 2]);
    assert_ne!(
        earlier.map(|(signal, _)| signal),
        Some(LoopSignal::CycleWarning)
    );
}

#[test]
fn periods_up_to_the_maximum_are_detected() {
    let tools = ["read_file", "grep", "list_dir", "web_search"];
    for period in 2..=CYCLE_MAX_PERIOD {
        let pattern: Vec<(&str, &str, &str)> = tools[..period]
            .iter()
            .map(|tool| (*tool, "x", "same"))
            .collect();
        let mut guard = ToolLoopGuard::default();
        let verdicts = play(&mut guard, &repeat(&pattern, 2), SOFT);
        assert_eq!(
            last_signal(&verdicts),
            Some((LoopSignal::CycleWarning, CYCLE_WARN_AFTER)),
            "period {period}"
        );
    }
}

#[test]
fn halt_follows_only_when_unattended() {
    let pattern = [("read_file", "a", "ra"), ("grep", "b", "rb")];
    let sequence = repeat(&pattern, CYCLE_HALT_AFTER as usize);
    let attended = play(&mut ToolLoopGuard::default(), &sequence, SOFT);
    assert_eq!(
        last_signal(&attended),
        Some((LoopSignal::CycleWarning, CYCLE_HALT_AFTER))
    );
    let unattended = play(&mut ToolLoopGuard::default(), &sequence, HARD_STOP);
    assert_eq!(
        last_signal(&unattended),
        Some((LoopSignal::CycleHalt, CYCLE_HALT_AFTER))
    );
    assert!(matches!(unattended.last(), Some(ToolLoopVerdict::Halt(_))));
}

#[test]
fn advice_names_the_alternating_tools() {
    let pattern = [("read_file", "a", "ra"), ("grep", "b", "rb")];
    let verdicts = play(&mut ToolLoopGuard::default(), &repeat(&pattern, 2), SOFT);
    let Some(ToolLoopVerdict::Warn(notice)) = verdicts.last() else {
        panic!("expected warning");
    };
    assert!(notice.advice().contains("read_file -> grep"));
    assert!(notice.advice().contains("change approach"));
}

#[test]
fn halt_advice_asks_for_an_honest_report() {
    let pattern = [("read_file", "a", "ra"), ("grep", "b", "rb")];
    let sequence = repeat(&pattern, CYCLE_HALT_AFTER as usize);
    let verdicts = play(&mut ToolLoopGuard::default(), &sequence, HARD_STOP);
    let Some(ToolLoopVerdict::Halt(notice)) = verdicts.last() else {
        panic!("expected halt");
    };
    assert!(notice.advice().contains("report honestly"));
}

#[test]
fn varying_results_are_not_a_cycle() {
    let mut guard = ToolLoopGuard::default();
    let sequence = [
        ("read_file", "a", "r1"),
        ("grep", "b", "g1"),
        ("read_file", "a", "r2"),
        ("grep", "b", "g2"),
        ("read_file", "a", "r3"),
        ("grep", "b", "g3"),
    ];
    let verdicts = play(&mut guard, &sequence, HARD_STOP);
    assert!(verdicts.iter().all(|verdict| signal_of(verdict).is_none()));
}

#[test]
fn different_arguments_are_not_a_cycle() {
    let mut guard = ToolLoopGuard::default();
    let sequence = [
        ("read_file", "a", "same"),
        ("read_file", "b", "same"),
        ("read_file", "c", "same"),
        ("read_file", "d", "same"),
        ("read_file", "e", "same"),
        ("read_file", "f", "same"),
    ];
    let verdicts = play(&mut guard, &sequence, HARD_STOP);
    assert!(verdicts.iter().all(|verdict| signal_of(verdict).is_none()));
}

#[test]
fn breaking_the_pattern_resets_detection() {
    let mut guard = ToolLoopGuard::default();
    let pattern = [("read_file", "a", "ra"), ("grep", "b", "rb")];
    play(&mut guard, &repeat(&pattern, 2), SOFT);
    play(
        &mut guard,
        &[("list_dir", "c", "rc"), ("read_file", "a", "ra")],
        SOFT,
    );
    let verdicts = play(&mut guard, &[("grep", "b", "rb")], SOFT);
    assert_eq!(last_signal(&verdicts), None);
}

#[test]
fn reset_forgets_the_history() {
    let mut guard = ToolLoopGuard::default();
    let pattern = [("read_file", "a", "ra"), ("grep", "b", "rb")];
    play(&mut guard, &repeat(&pattern, 2), SOFT);
    guard.reset();
    let verdicts = play(&mut guard, &repeat(&pattern, 1), SOFT);
    assert_eq!(last_signal(&verdicts), None);
}
