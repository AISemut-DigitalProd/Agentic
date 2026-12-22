use std::path::PathBuf;

use agentic_core::checkpoint::{ExportSelection, export_for_paths};
use agentic_core::settings::AppPaths;

pub const EXPORT_USAGE: &str = "usage: agentic export-trajectory (--session <id> | --all) --out <path> [--force] [--screenshots] [--message-images]";

const SESSION_FLAG: &str = "--session";
const ALL_FLAG: &str = "--all";
const OUT_FLAG: &str = "--out";
const FORCE_FLAG: &str = "--force";
const SCREENSHOTS_FLAG: &str = "--screenshots";
const MESSAGE_IMAGES_FLAG: &str = "--message-images";

#[derive(Debug, Default, PartialEq)]
pub struct ExportRequest {
    pub session: Option<String>,
    pub out: PathBuf,
    pub force: bool,
    pub screenshots: bool,
    pub message_images: bool,
}

pub fn parse_export(rest: &[String]) -> Result<ExportRequest, String> {
    let mut request = ExportRequest::default();
    let mut all = false;
    let mut out = None;
    let mut iter = rest.iter();
    while let Some(flag) = iter.next() {
        match flag.as_str() {
            ALL_FLAG => all = true,
            FORCE_FLAG => request.force = true,
            SCREENSHOTS_FLAG => request.screenshots = true,
            MESSAGE_IMAGES_FLAG => request.message_images = true,
            SESSION_FLAG => request.session = Some(next_value(&mut iter, flag)?),
            OUT_FLAG => out = Some(PathBuf::from(next_value(&mut iter, flag)?)),
            _ => return Err(EXPORT_USAGE.to_string()),
        }
    }
    if all == request.session.is_some() {
        return Err(EXPORT_USAGE.to_string());
    }
    request.out = out.ok_or(EXPORT_USAGE)?;
    Ok(request)
}

fn next_value<'a>(
    iter: &mut impl Iterator<Item = &'a String>,
    flag: &str,
) -> Result<String, String> {
    iter.next()
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value"))
}

pub fn run_export(request: &ExportRequest, paths: &AppPaths) -> Result<String, String> {
    let selection = ExportSelection {
        session: request.session.as_deref(),
        include_screenshots: request.screenshots,
        include_message_images: request.message_images,
        overwrite: request.force,
    };
    let report = export_for_paths(paths, &selection, &request.out)
        .map_err(|error| format!("export failed: {error}"))?;
    Ok(format!(
        "exported {} runs to {} ({} skipped)",
        report.exported,
        request.out.display(),
        report.skipped
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use agentic_core::checkpoint::{RunCheckpoint, RunStore};
    use serde_json::json;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn parses_session_and_flags() {
        let parsed = parse_export(&strings(&[
            "--session",
            "run-1",
            "--out",
            "o.jsonl",
            "--force",
        ]));
        assert_eq!(
            parsed,
            Ok(ExportRequest {
                session: Some("run-1".into()),
                out: PathBuf::from("o.jsonl"),
                force: true,
                ..ExportRequest::default()
            })
        );
    }

    #[test]
    fn requires_exactly_one_selector_and_out() {
        assert!(parse_export(&strings(&["--out", "o"])).is_err());
        assert!(parse_export(&strings(&["--all"])).is_err());
        assert!(parse_export(&strings(&["--all", "--session", "x", "--out", "o"])).is_err());
        assert!(parse_export(&strings(&["--all", "--out"])).is_err());
        assert!(parse_export(&strings(&["--all", "--out", "o", "--bogus"])).is_err());
        assert!(parse_export(&strings(&["--all", "--out", "o"])).is_ok());
    }

    #[test]
    fn export_refuses_overwrite_unless_forced() {
        let dir = tempfile::tempdir().unwrap();
        let paths = AppPaths::at(dir.path());
        let store = RunStore::at(paths.runs_dir());
        let run_file = store.new_run_file();
        let checkpoint = RunCheckpoint {
            task: "task".into(),
            step: 1,
            messages: vec![json!({"role": "user", "content": "hi"})],
            pending: None,
            done: true,
            at: 1,
        };
        store.save(&run_file, &checkpoint).unwrap();
        let mut request = ExportRequest {
            out: dir.path().join("out.jsonl"),
            ..ExportRequest::default()
        };
        assert!(
            run_export(&request, &paths)
                .unwrap()
                .starts_with("exported 1")
        );
        assert!(run_export(&request, &paths).is_err());
        request.force = true;
        assert!(run_export(&request, &paths).is_ok());
    }
}
