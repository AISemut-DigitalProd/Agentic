use crate::args::{Command, parse};
use crate::resume_target::ResumeTarget;
use crate::run_args::{OUTPUT_CONFLICT, RESUME_CONFLICT};

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn run_command(items: &[&str]) -> Command {
    parse(&strings(items)).unwrap()
}

#[test]
fn resume_takes_a_run_id() {
    let Command::Run { task, resume, .. } = run_command(&["run", "--resume", "run-42", "go", "on"])
    else {
        panic!("expected a run command");
    };
    assert_eq!(task, "go on");
    assert_eq!(resume, Some(ResumeTarget::Id("run-42".into())));
}

#[test]
fn continue_targets_the_latest_run() {
    let Command::Run { resume, .. } = run_command(&["run", "--continue", "next"]) else {
        panic!("expected a run command");
    };
    assert_eq!(resume, Some(ResumeTarget::Latest));
}

#[test]
fn resume_needs_an_id_and_a_task() {
    assert!(parse(&strings(&["run", "task", "--resume"])).is_err());
    assert!(parse(&strings(&["run", "--continue"])).is_err());
}

#[test]
fn resume_and_continue_conflict() {
    let outcome = parse(&strings(&["run", "--resume", "a", "--continue", "go"]));
    assert_eq!(outcome, Err(RESUME_CONFLICT.to_string()));
}

#[test]
fn fork_takes_a_run_id() {
    let Command::Run { task, resume, .. } =
        run_command(&["run", "--fork", "run-7", "branch", "off"])
    else {
        panic!("expected a run command");
    };
    assert_eq!(task, "branch off");
    assert_eq!(resume, Some(ResumeTarget::Fork("run-7".into())));
}

#[test]
fn fork_needs_an_id() {
    assert!(parse(&strings(&["run", "task", "--fork"])).is_err());
}

#[test]
fn fork_conflicts_with_resume_and_continue() {
    for other in [&["--resume", "a"][..], &["--continue"][..]] {
        let mut words = vec!["run", "--fork", "b"];
        words.extend_from_slice(other);
        words.push("go");
        assert_eq!(parse(&strings(&words)), Err(RESUME_CONFLICT.to_string()));
    }
}

#[test]
fn stream_flag_is_parsed_and_conflicts_with_json() {
    let Command::Run { stream, json, .. } = run_command(&["run", "--stream", "go"]) else {
        panic!("expected a run command");
    };
    assert!(stream && !json);
    let outcome = parse(&strings(&["run", "--stream", "--json", "go"]));
    assert_eq!(outcome, Err(OUTPUT_CONFLICT.to_string()));
}

#[test]
fn runs_command_takes_no_arguments() {
    assert_eq!(parse(&strings(&["runs"])), Ok(Command::Runs));
    assert!(parse(&strings(&["runs", "extra"])).is_err());
    assert!(!Command::Runs.yes());
}

#[test]
fn run_help_documents_the_new_options() {
    let text = run_command(&["run", "--help"]).info_text().unwrap();
    for needle in [
        "--resume",
        "--continue",
        "--fork",
        "--stream",
        "agentic runs",
        "session_start",
        "stop",
    ] {
        assert!(text.contains(needle), "{needle}");
    }
}
