const PAGE_STYLE: &str = "background:#141518;color:#e9eaee;font:15px system-ui;display:grid;place-items:center;height:100vh;margin:0";

pub fn result_page(server: &str, ok: bool) -> String {
    let name = server
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let (title, color, body) = if ok {
        (
            "✓ MCP OAuth successful",
            "#5fd38a",
            format!(
                "Server <b>{name}</b> is connected to AISemut_Agentic. You can close this tab and click <b>▶ Resume</b> in the AI Agent panel."
            ),
        )
    } else {
        (
            "✕ MCP OAuth failed",
            "#ff6b6b",
            format!(
                "Failed to exchange token for <b>{name}</b>. Close this tab and retry authentication."
            ),
        )
    };
    format!(
        "<!doctype html><meta charset='utf-8'><body style='{PAGE_STYLE}'><div style='text-align:center;max-width:420px;padding:28px;border:1px solid #2c2f35;border-radius:14px;background:#1c1e22'><h2 style='margin:0 0 8px;color:{color}'>{title}</h2><p style='color:#9aa3b2'>{body}</p></div></body>"
    )
}
