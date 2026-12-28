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
            yes: false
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
            yes: true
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
