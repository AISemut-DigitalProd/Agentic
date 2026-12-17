pub const AI_TAB_TEXT_JS: &str = "(function(){var m=document.querySelector('main')||document.body;var t=m?m.innerText:'';return t.slice(0,80000)})()";
pub const NO_AI_TAB: &str = "No Gemini/Claude/ChatGPT tab is open. Ask the user to open one first.";
const AI_HOSTS: [&str; 5] = [
    "gemini.google.com",
    "claude.ai",
    "chatgpt.com",
    "chat.openai.com",
    "copilot.microsoft.com",
];

pub fn is_ai_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    AI_HOSTS.iter().any(|ai| host.ends_with(ai))
}

pub fn ai_tab_observation(host: &str, transcript: &str) -> Result<String, String> {
    if transcript.trim().is_empty() {
        return Err(format!(
            "AI tab {host} is still loading or empty. Wait, then retry read_ai_tab."
        ));
    }
    Ok(format!(
        "AI tab transcript from {host}:\n{transcript}\n\nExtract the reusable method from this conversation, then save it with create_skill (concise markdown, numbered steps, verification). Do not copy verbatim."
    ))
}
