const ALWAYS: &str = "always";
const OFF: &str = "off";
const ON_ACTION: &str = "on_action";

pub fn normalize_pointer_mode(raw: &str) -> &'static str {
    let mode = raw.trim();
    if mode.eq_ignore_ascii_case(ALWAYS) {
        ALWAYS
    } else if mode.eq_ignore_ascii_case(OFF) {
        OFF
    } else {
        ON_ACTION
    }
}
