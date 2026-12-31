use crate::args::*;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn serve_command(port: u16, token_file: Option<&str>, yes: bool) -> Command {
    Command::Serve {
        host: LOOPBACK.into(),
        port,
        token_file: token_file.map(str::to_string),
        yes,
    }
}

#[test]
fn run_joins_words() {
    let parsed = parse(&strings(&["run", "open", "the", "page"]));
    assert_eq!(
        parsed,
        Ok(Command::Run {
            task: "open the page".into(),
            yes: false,
            json: false,
            stream: false,
            plan: false,
            max_steps: None,
            resume: None,
        })
    );
}

#[test]
fn run_accepts_yes_anywhere() {
    let parsed = parse(&strings(&["run", "--yes", "list", "files"])).unwrap();
    assert_eq!(
        parsed,
        Command::Run {
            task: "list files".into(),
            yes: true,
            json: false,
            stream: false,
            plan: false,
            max_steps: None,
            resume: None,
        }
    );
    assert!(parsed.yes());
}

#[test]
fn run_requires_task() {
    assert!(parse(&strings(&["run"])).is_err());
    assert!(parse(&strings(&["run", "--yes"])).is_err());
}

#[test]
fn serve_defaults_to_loopback() {
    let parsed = parse(&strings(&["serve"]));
    assert_eq!(parsed, Ok(serve_command(DEFAULT_PORT, None, false)));
}

#[test]
fn serve_reads_flags() {
    let parsed = parse(&strings(&["serve", "--port", "9000"]));
    assert_eq!(parsed, Ok(serve_command(9000, None, false)));
    assert!(parse(&strings(&["serve", "--port", "x"])).is_err());
    assert!(parse(&strings(&["serve", "--port"])).is_err());
}

#[test]
fn export_trajectory_routes_to_request() {
    let parsed = parse(&strings(&[
        "export-trajectory",
        "--all",
        "--out",
        "o.jsonl",
    ]));
    assert!(matches!(parsed, Ok(Command::ExportTrajectory(_))));
    assert!(parse(&strings(&["export-trajectory"])).is_err());
}

#[test]
fn serve_reads_token_file_and_yes() {
    let parsed = parse(&strings(&["serve", "--token-file", "/x/t", "--yes"]));
    assert_eq!(parsed, Ok(serve_command(DEFAULT_PORT, Some("/x/t"), true)));
    assert!(parse(&strings(&["serve", "--token-file"])).is_err());
}

#[test]
fn mcp_and_unknown() {
    assert_eq!(parse(&strings(&["mcp"])), Ok(Command::Mcp { yes: false }));
    assert_eq!(
        parse(&strings(&["mcp", "--yes"])),
        Ok(Command::Mcp { yes: true })
    );
    assert!(parse(&strings(&["mcp", "extra"])).is_err());
    assert!(parse(&strings(&["bogus"])).is_err());
    assert!(parse(&[]).is_err());
}

#[test]
fn doctor_takes_no_arguments() {
    assert_eq!(parse(&strings(&["doctor"])), Ok(Command::Doctor));
    assert!(parse(&strings(&["doctor", "extra"])).is_err());
    assert!(!Command::Doctor.yes());
}

#[test]
fn version_flags_parse_to_version() {
    for flag in ["--version", "-V", "version"] {
        assert_eq!(parse(&strings(&[flag])), Ok(Command::Version));
    }
    assert_eq!(Command::Version.info_text(), Some(VERSION_TEXT));
}

#[test]
fn help_flags_parse_to_help() {
    for flag in ["--help", "-h", "help"] {
        assert_eq!(parse(&strings(&[flag])), Ok(Command::Help));
    }
    assert_eq!(Command::Help.info_text(), Some(USAGE));
}

#[test]
fn run_reads_json_and_max_steps() {
    let parsed = parse(&strings(&["run", "--json", "--max-steps", "7", "go"])).unwrap();
    assert_eq!(
        parsed,
        Command::Run {
            task: "go".into(),
            yes: false,
            json: true,
            stream: false,
            plan: false,
            max_steps: Some(7),
            resume: None,
        }
    );
}

#[test]
fn run_rejects_bad_max_steps() {
    assert!(parse(&strings(&["run", "--max-steps", "x", "go"])).is_err());
    assert!(parse(&strings(&["run", "--max-steps", "0", "go"])).is_err());
    assert!(parse(&strings(&["run", "go", "--max-steps"])).is_err());
}

#[test]
fn run_help_documents_exit_codes() {
    let parsed = parse(&strings(&["run", "--help"])).unwrap();
    assert_eq!(parsed, Command::RunHelp);
    let text = parsed.info_text().unwrap();
    assert!(text.contains("130") && text.contains("needs input"));
}

#[test]
fn run_reads_plan_flag() {
    let parsed = parse(&strings(&["run", "--plan", "fix", "it"])).unwrap();
    assert_eq!(
        parsed,
        Command::Run {
            task: "fix it".into(),
            yes: false,
            json: false,
            stream: false,
            plan: true,
            max_steps: None,
            resume: None,
        }
    );
}

#[test]
fn trust_takes_an_optional_path() {
    assert_eq!(
        parse(&strings(&["trust"])),
        Ok(Command::Trust { path: None })
    );
    assert_eq!(
        parse(&strings(&["trust", "/work/app"])),
        Ok(Command::Trust {
            path: Some("/work/app".to_string())
        })
    );
    assert!(parse(&strings(&["trust", "a", "b"])).is_err());
    assert!(!Command::Trust { path: None }.yes());
}

#[test]
fn compact_takes_exactly_one_run_id() {
    let run_id = "abc".to_string();
    assert_eq!(
        parse(&strings(&["compact", "abc"])),
        Ok(Command::Compact { run_id })
    );
    assert!(parse(&strings(&["compact"])).is_err());
    assert!(parse(&strings(&["compact", "a", "b"])).is_err());
}
