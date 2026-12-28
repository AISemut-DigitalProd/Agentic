use serde_json::Value;

pub const CREDENTIAL_REFUSAL: &str = "Refused: never type passwords or credentials. Ask the user to sign in themselves, then continue with the existing session.";

const TYPING_TOOLS: [&str; 4] = ["type", "type_mark", "desktop_type", "desktop_type_mark"];
const FIELD_KEYS: [&str; 7] = [
    "ref",
    "selector",
    "label",
    "name",
    "field",
    "input_type",
    "field_type",
];
const TEXT_KEY: &str = "text";
const PASSWORD_FIELD_TOKENS: [&str; 5] = ["password", "passwd", "kata sandi", "katasandi", "pwd"];
const CREDENTIAL_TEXT_TOKENS: [&str; 9] = [
    "password:",
    "password is",
    "my password",
    "passwd:",
    "kata sandi:",
    "kata sandi saya",
    "sandi saya",
    "sandi:",
    "enter your password",
];

pub fn refuse_credential_entry(name: &str, action: &Value) -> Option<&'static str> {
    if !TYPING_TOOLS.contains(&name) {
        return None;
    }
    (targets_password_field(action) || text_requests_credentials(action))
        .then_some(CREDENTIAL_REFUSAL)
}

fn targets_password_field(action: &Value) -> bool {
    FIELD_KEYS.iter().any(|key| {
        let value = action[*key]
            .as_str()
            .unwrap_or_default()
            .to_ascii_lowercase();
        PASSWORD_FIELD_TOKENS
            .iter()
            .any(|token| value.contains(token))
    })
}

fn text_requests_credentials(action: &Value) -> bool {
    let text = action[TEXT_KEY]
        .as_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    CREDENTIAL_TEXT_TOKENS
        .iter()
        .any(|token| text.contains(token))
}
