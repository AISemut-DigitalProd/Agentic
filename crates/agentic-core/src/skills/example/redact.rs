pub const SECRET_PLACEHOLDER: &str = "<rahasia>";
pub const PASSWORD_FIELD_TYPE: &str = "password";

pub fn redact_value(field_type: &str, sensitive: bool, value: &str) -> String {
    let is_password = field_type.trim().eq_ignore_ascii_case(PASSWORD_FIELD_TYPE);
    if is_password || sensitive {
        return SECRET_PLACEHOLDER.to_string();
    }
    value.to_string()
}
