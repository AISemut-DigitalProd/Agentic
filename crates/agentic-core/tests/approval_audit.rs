use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::Duration;

use agentic_core::approval::{
    AUDIT_MAX_BYTES, Approvals, AuditEntry, ConsentRequest, Grants, Risk,
};
use agentic_core::settings::AppPaths;
use serde_json::Value;
use tempfile::tempdir;

const PRIVATE_MODE: u32 = 0o600;
const MODE_BITS: u32 = 0o777;

fn request(tool: &str, host: &str) -> ConsentRequest {
    ConsentRequest {
        risk: Risk::Write,
        tool: tool.into(),
        host: host.into(),
    }
}

fn audit_lines(paths: &AppPaths) -> Vec<Value> {
    fs::read_to_string(paths.audit_file())
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn decisions_are_audited_without_arguments() {
    let dir = tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    let approvals = Approvals::from_paths(&paths, false);
    let mut grants = Grants::default();
    approvals.decide(&mut grants, &request("browser.type", "example.test"), None);
    grants.allow_once = Some(("browser.type".into(), "example.test".into()));
    approvals.decide(&mut grants, &request("browser.type", "example.test"), None);
    let lines = audit_lines(&paths);
    assert_eq!(lines.len(), 2);
    assert_eq!(
        (lines[0]["approved"].as_bool(), lines[0]["ok"].as_bool()),
        (Some(false), Some(false))
    );
    assert_eq!(
        (lines[1]["approved"].as_bool(), lines[1]["ok"].as_bool()),
        (Some(true), Some(true))
    );
    for line in &lines {
        let keys: Vec<&String> = line.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["approved", "at", "ms", "ok", "risk", "tool"]);
    }
    let mode = fs::metadata(paths.audit_file())
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & MODE_BITS, PRIVATE_MODE);
}

#[test]
fn audit_is_cut_after_one_mebibyte() {
    let dir = tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    fs::create_dir_all(&paths.data_dir).unwrap();
    fs::write(paths.audit_file(), vec![b'x'; AUDIT_MAX_BYTES as usize + 1]).unwrap();
    let approvals = Approvals::from_paths(&paths, false);
    approvals.audit.record(AuditEntry {
        tool: "browser.click",
        risk: Risk::Write,
        approved: false,
        ok: true,
        elapsed: Duration::ZERO,
    });
    assert_eq!(audit_lines(&paths).len(), 1);
}

#[test]
fn auto_allow_setting_skips_the_prompt() {
    let dir = tempdir().unwrap();
    let approvals = Approvals::from_paths(&AppPaths::at(dir.path()), true);
    let decision = approvals.decide(
        &mut Grants::default(),
        &request("file.write", "workspace"),
        None,
    );
    assert_eq!(decision, agentic_core::approval::GateDecision::Allow);
}
