use std::future::Future;
use std::pin::Pin;

use super::derive::{MAX_TITLE_INPUT_CHARS, clean_llm_title, is_titleable};
use super::state::{TitleSource, TitleState};

pub const TITLE_MAX_TOKENS: u32 = 512;
const MAX_TITLE_WORDS: usize = 12;

pub type TitleFuture = Pin<Box<dyn Future<Output = Result<String, String>> + Send>>;

pub trait TitlePort: Send + Sync {
    fn generate(&self, prompt: String, max_tokens: u32) -> TitleFuture;
}

pub fn title_prompt(opener: &str, reply: &str) -> String {
    format!(
        "Write a title of at most {MAX_TITLE_WORDS} words for this conversation. \
         Use the same language as the user's message. \
         Reply with the title only.\n\nUser:\n{}\n\nAssistant:\n{}",
        clip(opener),
        clip(reply)
    )
}

fn clip(text: &str) -> String {
    text.chars().take(MAX_TITLE_INPUT_CHARS).collect()
}

pub async fn upgrade_title(
    state: &mut TitleState,
    port: &dyn TitlePort,
    opener: &str,
    reply: &str,
) -> bool {
    if !state.awaits_upgrade() || !is_titleable(opener) {
        return false;
    }
    let Ok(raw) = port
        .generate(title_prompt(opener, reply), TITLE_MAX_TOKENS)
        .await
    else {
        return false;
    };
    let Some(title) = clean_llm_title(&raw) else {
        return false;
    };
    state.offer(&title, TitleSource::Llm)
}
