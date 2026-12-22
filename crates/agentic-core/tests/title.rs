use std::sync::{Arc, Mutex};

use agentic_core::title::{
    MAX_DERIVED_TITLE_CHARS, TITLE_MAX_TOKENS, TitleFuture, TitlePort, TitleSource, TitleState,
    clean_llm_title, derive_title, title_prompt, upgrade_title,
};

struct FakeTitles {
    reply: Result<String, String>,
    seen: Arc<Mutex<Vec<(String, u32)>>>,
}

impl FakeTitles {
    fn replying(reply: Result<&str, &str>) -> Self {
        Self {
            reply: reply.map(str::to_string).map_err(str::to_string),
            seen: Arc::default(),
        }
    }
}

impl TitlePort for FakeTitles {
    fn generate(&self, prompt: String, max_tokens: u32) -> TitleFuture {
        self.seen.lock().unwrap().push((prompt, max_tokens));
        let reply = self.reply.clone();
        Box::pin(async move { reply })
    }
}

#[test]
fn short_opener_becomes_the_title() {
    assert_eq!(
        derive_title("  Fix the login bug \n more").as_deref(),
        Some("Fix the login bug")
    );
}

#[test]
fn long_opener_is_cut_at_a_word_boundary() {
    let title =
        derive_title("Please help me refactor the scheduler module so that retries work properly")
            .unwrap();
    assert!(title.ends_with('…'));
    assert!(title.chars().count() <= MAX_DERIVED_TITLE_CHARS + 1);
    assert!(!title.contains("prope"));
}

#[test]
fn unbroken_text_is_hard_cut_and_multibyte_safe() {
    let title = derive_title(&"é".repeat(200)).unwrap();
    assert_eq!(title.chars().count(), MAX_DERIVED_TITLE_CHARS + 1);
}

#[test]
fn machine_and_empty_openers_have_no_title() {
    assert!(derive_title("").is_none());
    assert!(derive_title("   \n  ").is_none());
    assert!(derive_title("[Background delegate bg-1 finished]").is_none());
    assert!(derive_title("<system>x</system>").is_none());
}

#[test]
fn llm_title_is_cleaned() {
    assert_eq!(
        clean_llm_title("Title: \"Fixing login\"\nextra").as_deref(),
        Some("Fixing login")
    );
    assert_eq!(clean_llm_title("'Plain'").as_deref(), Some("Plain"));
    assert!(clean_llm_title("  \n ").is_none());
    assert!(clean_llm_title("title:").is_none());
}

#[test]
fn priority_is_derived_then_llm_then_user() {
    assert!(TitleSource::Derived < TitleSource::Llm && TitleSource::Llm < TitleSource::User);
}

#[test]
fn lower_priority_never_overwrites() {
    let mut state = TitleState::new();
    assert!(state.offer("derived", TitleSource::Derived));
    assert!(state.offer("smart", TitleSource::Llm));
    assert!(!state.offer("derived again", TitleSource::Derived));
    assert!(state.offer("mine", TitleSource::User));
    assert!(!state.offer("smart 2", TitleSource::Llm));
    assert!(state.offer("mine 2", TitleSource::User));
    assert_eq!(state.title(), Some("mine 2"));
    assert_eq!(state.source(), Some(TitleSource::User));
}

#[test]
fn blank_offers_are_ignored() {
    let mut state = TitleState::new();
    assert!(!state.offer("   ", TitleSource::User));
    assert!(state.title().is_none());
}

#[tokio::test]
async fn derived_title_is_upgraded_by_the_cheap_model() {
    let mut state = TitleState::new();
    state.offer("Fix the login bug", TitleSource::Derived);
    let port = FakeTitles::replying(Ok("Title: \"Login bug fix\""));
    assert!(upgrade_title(&mut state, &port, "Fix the login bug", "done").await);
    assert_eq!(state.title(), Some("Login bug fix"));
    let seen = port.seen.lock().unwrap();
    assert_eq!(seen[0].1, TITLE_MAX_TOKENS);
    assert!(seen[0].0.contains("Fix the login bug"));
}

#[tokio::test]
async fn user_title_is_never_upgraded_or_even_queried() {
    let mut state = TitleState::restore("Mine".to_string(), TitleSource::User);
    let port = FakeTitles::replying(Ok("Robot"));
    assert!(!upgrade_title(&mut state, &port, "hello", "hi").await);
    assert_eq!(state.title(), Some("Mine"));
    assert!(port.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn llm_titled_threads_are_not_requeried() {
    let mut state = TitleState::restore("Smart".to_string(), TitleSource::Llm);
    let port = FakeTitles::replying(Ok("Other"));
    assert!(!upgrade_title(&mut state, &port, "hello", "hi").await);
    assert!(port.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn failures_and_junk_keep_the_derived_title() {
    let mut state = TitleState::new();
    state.offer("Derived", TitleSource::Derived);
    assert!(
        !upgrade_title(
            &mut state,
            &FakeTitles::replying(Err("down")),
            "hello",
            "hi"
        )
        .await
    );
    assert!(!upgrade_title(&mut state, &FakeTitles::replying(Ok("  ")), "hello", "hi").await);
    assert!(
        !upgrade_title(
            &mut state,
            &FakeTitles::replying(Ok("X")),
            "[machine]",
            "hi"
        )
        .await
    );
    assert_eq!(state.title(), Some("Derived"));
}

#[test]
fn prompt_inputs_are_clipped() {
    let prompt = title_prompt(&"a".repeat(5000), &"b".repeat(5000));
    assert!(prompt.len() < 2300);
}
