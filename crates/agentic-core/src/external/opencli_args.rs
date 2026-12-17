use serde_json::Value;

pub const MAX_OPENCLI_ARGS: usize = 16;
const BLOCKED_TOKENS: [&str; 8] = [";", "&&", "||", "|", "`", "$(", ">", "<"];
const READ_ONLY_VERBS: [&str; 23] = [
    "list",
    "doctor",
    "help",
    "--help",
    "-h",
    "--version",
    "-v",
    "version",
    "info",
    "status",
    "adapters",
    "hot",
    "top",
    "search",
    "read",
    "get",
    "fetch",
    "feed",
    "trending",
    "profile",
    "comments",
    "threads",
    "view",
];
const MUTATING_VERBS: [&str; 23] = [
    "post",
    "reply",
    "like",
    "unlike",
    "delete",
    "remove",
    "create",
    "send",
    "submit",
    "publish",
    "login",
    "logout",
    "auth",
    "install",
    "uninstall",
    "update",
    "upgrade",
    "set",
    "write",
    "edit",
    "upload",
    "follow",
    "unfollow",
];

pub fn opencli_args(action: &Value) -> Vec<String> {
    let from_array: Vec<String> = action["args"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if !from_array.is_empty() {
        return from_array;
    }
    action["command"]
        .as_str()
        .map(|command| command.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

pub fn parse_and_validate_args(raw_args: &[String]) -> Result<Vec<String>, String> {
    if raw_args.is_empty() {
        return Err("opencli needs at least one argument, e.g. [\"list\"] or [\"hn\", \"top\", \"--limit\", \"10\"].".into());
    }
    if raw_args.len() > MAX_OPENCLI_ARGS {
        return Err(format!(
            "opencli accepts at most {MAX_OPENCLI_ARGS} arguments (got {}). Split the work into smaller commands.",
            raw_args.len()
        ));
    }
    raw_args
        .iter()
        .enumerate()
        .map(|(index, raw)| validate_arg(index + 1, raw.trim()))
        .collect()
}

pub fn is_read_only_command(args: &[String]) -> bool {
    let lowered: Vec<String> = args
        .iter()
        .map(|arg| arg.trim().to_ascii_lowercase())
        .filter(|arg| !arg.is_empty())
        .collect();
    if lowered
        .iter()
        .any(|arg| MUTATING_VERBS.contains(&arg.as_str()))
    {
        return false;
    }
    lowered
        .iter()
        .any(|arg| READ_ONLY_VERBS.contains(&arg.as_str()))
}

fn validate_arg(number: usize, arg: &str) -> Result<String, String> {
    if arg.is_empty() {
        return Err(format!("argument #{number} is empty."));
    }
    if arg.chars().any(char::is_control) {
        return Err(format!(
            "argument #{number} contains control characters; pass a single plain value."
        ));
    }
    if let Some(token) = BLOCKED_TOKENS.iter().find(|token| arg.contains(**token)) {
        return Err(format!(
            "argument #{number} contains the shell token `{token}`; opencli runs without a shell, so pass plain arguments only."
        ));
    }
    Ok(arg.to_string())
}
