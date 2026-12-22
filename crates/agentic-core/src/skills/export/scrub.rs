use std::sync::OnceLock;

use regex::Regex;

use crate::safety::redact_secrets;

pub const EMAIL_MASK: &str = "<email>";
pub const PHONE_MASK: &str = "<phone>";
pub const VALUE_MASK: &str = "<value>";
pub const HOME_MASK: &str = "~";

const EMAIL_PATTERN: &str = r"[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}";
const URL_QUERY_PATTERN: &str = r#"([A-Za-z][A-Za-z0-9+.-]*://[^\s?#)>\]"']+)[?#][^\s)>\]"']*"#;
const PHONE_PATTERN: &str =
    r"\+\d{8,15}\b|\+?\d{1,3}?[\s.-]?\(?\d{2,4}\)?[\s.-]\d{3,4}[\s.-]\d{3,4}\b";
const HOME_PATTERN: &str = r"(?:/home/[^/\s]+|/Users/[^/\s]+|/root\b|[A-Za-z]:\\Users\\[^\\\s]+)";
const TYPED_VALUE_PATTERN: &str = r#"(?i)(\b(?:type|typed|typing|enter|entered|fill|filled)\b[^"'\n]{0,40}?)(?:"[^"\n]+"|'[^'\n]+')"#;

struct Scrubber {
    url_query: Regex,
    email: Regex,
    phone: Regex,
    home: Regex,
    typed_value: Regex,
}

fn compile(source: &str) -> Regex {
    Regex::new(source).expect("valid scrub pattern")
}

fn scrubber() -> &'static Scrubber {
    static SCRUBBER: OnceLock<Scrubber> = OnceLock::new();
    SCRUBBER.get_or_init(|| Scrubber {
        url_query: compile(URL_QUERY_PATTERN),
        email: compile(EMAIL_PATTERN),
        phone: compile(PHONE_PATTERN),
        home: compile(HOME_PATTERN),
        typed_value: compile(TYPED_VALUE_PATTERN),
    })
}

pub fn scrub_for_export(text: &str) -> String {
    let scrubber = scrubber();
    let secrets = redact_secrets(text);
    let urls = scrubber.url_query.replace_all(&secrets, "$1");
    let emails = scrubber.email.replace_all(&urls, EMAIL_MASK);
    let homes = scrubber.home.replace_all(&emails, HOME_MASK);
    let phones = scrubber.phone.replace_all(&homes, PHONE_MASK);
    let typed = format!("${{1}}\"{VALUE_MASK}\"");
    scrubber
        .typed_value
        .replace_all(&phones, typed.as_str())
        .into_owned()
}
