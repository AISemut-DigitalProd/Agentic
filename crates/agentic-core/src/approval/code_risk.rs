use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::deobfuscate::deobfuscate;
use super::risk::Risk;

const CODE_FIELD: &str = "code";
const COMMAND_FIELD: &str = "command";
const DESTRUCTIVE_CODE_PATTERN: &str = r"(?i)(\brm\s|\brmdir\b|\bunlink\b|\bshred\b|\bmkfs\b|\bdd\s+if=|\btruncate\b|remove_file|remove_dir|rmtree|os\.remove|os\.rmdir|path\.unlink|find\b.*-delete|>\s*/dev/|\bdd\s+[^|;&]*\bof=/dev/|\bchmod\s+(-\w+\s+)*0?777\s+/|\b(curl|wget)\b[^|;&]*\|\s*(sudo\s+)?(ba|z|da|k)?sh\b)";

static DESTRUCTIVE_CODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(DESTRUCTIVE_CODE_PATTERN).expect("destructive code pattern is valid")
});

pub fn is_destructive_code(action: &Value) -> bool {
    is_destructive_field(action, CODE_FIELD)
}

pub fn code_execution_risk(action: &Value) -> Risk {
    field_execution_risk(action, CODE_FIELD)
}

pub fn command_execution_risk(action: &Value) -> Risk {
    field_execution_risk(action, COMMAND_FIELD)
}

fn is_destructive_field(action: &Value, field: &str) -> bool {
    action[field].as_str().is_some_and(|code| {
        DESTRUCTIVE_CODE.is_match(code) || DESTRUCTIVE_CODE.is_match(&deobfuscate(code).text)
    })
}

fn runs_unresolved_payload(action: &Value, field: &str) -> bool {
    action[field]
        .as_str()
        .is_some_and(|code| deobfuscate(code).runs_unresolved_payload)
}

fn field_execution_risk(action: &Value, field: &str) -> Risk {
    if is_destructive_field(action, field) || runs_unresolved_payload(action, field) {
        Risk::External
    } else {
        Risk::Write
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn risk_of(code: &str) -> Risk {
        code_execution_risk(&json!({"code": code}))
    }

    #[test]
    fn shell_deletes_are_external() {
        assert_eq!(risk_of("rm -f notes/a.txt"), Risk::External);
        assert_eq!(risk_of("find . -name '*.txt' -delete"), Risk::External);
    }

    #[test]
    fn language_level_deletes_are_external() {
        assert_eq!(risk_of("fs::remove_file(path)"), Risk::External);
        assert_eq!(risk_of("shutil.rmtree('dir')"), Risk::External);
        assert_eq!(risk_of("os.remove('a')"), Risk::External);
        assert_eq!(risk_of("Path('a').unlink()"), Risk::External);
    }

    #[test]
    fn background_commands_use_the_command_field() {
        let risk = |command: &str| command_execution_risk(&json!({"command": command}));
        assert_eq!(risk("rm -rf build"), Risk::External);
        assert_eq!(risk("npm run dev"), Risk::Write);
    }

    #[test]
    fn harmless_code_stays_write() {
        assert_eq!(risk_of("print(sum(range(1, 101)))"), Risk::Write);
        assert_eq!(risk_of("let platform = \"perform\";"), Risk::Write);
        assert_eq!(code_execution_risk(&json!({})), Risk::Write);
    }
}
