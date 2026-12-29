use super::risk::Risk;
use crate::mcp::webmcp::REGISTER_TOOL;

const SENSITIVE_TOKENS: [&str; 34] = [
    "bank",
    "bca",
    "mandiri",
    "bri.co.id",
    "bni.co.id",
    "cimb",
    "jenius",
    "paypal",
    "stripe",
    "midtrans",
    "xendit",
    "gopay",
    "ovo",
    "dana.id",
    "accounts.google",
    "login.",
    "auth.",
    "signin",
    "sso.",
    "mail.google",
    "outlook.",
    "proton.me",
    "icloud.com",
    "btn.co.id",
    "shopeepay",
    "linkaja",
    "permata",
    "danamon",
    "binance",
    "coinbase",
    "indodax",
    "tokocrypto",
    "wise.com",
    "account.",
];
const CACHEABLE_TOOLS: [&str; 9] = [
    "browser.click",
    "browser.dblclick",
    "browser.click_xy",
    "browser.drag",
    "browser.type",
    "browser.press",
    "browser.shortcut",
    "browser.select",
    "browser.check",
];

pub fn is_sensitive_host(host: &str) -> bool {
    let host = host.trim().to_ascii_lowercase();
    !host.is_empty() && SENSITIVE_TOKENS.iter().any(|token| host.contains(token))
}

pub fn valid_host(host: &str) -> bool {
    host.contains('.')
        && host.split('.').all(|label| !label.is_empty())
        && host
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
}

pub fn cacheable(tool: &str, host: &str) -> bool {
    let page_tool = !is_sensitive_host(host) && CACHEABLE_TOOLS.contains(&tool);
    valid_host(host) && (page_tool || tool == REGISTER_TOOL)
}

pub fn can_remember(risk: Risk, tool: &str, host: &str) -> bool {
    risk == Risk::Write && cacheable(tool, host)
}
