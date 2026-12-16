mod llm_server;

use agentic_core::llm::LlmClient;
use agentic_core::settings::AppPaths;
use agentic_core::usage::{TokenStats, civil_date};
use llm_server::{NAVIGATE_SSE, any_chat, model_on, request_for, sse_response, text_completion};
use tempfile::{TempDir, tempdir};
use wiremock::MockServer;

const USAGE_SSE: &str = concat!(
    "data: {\"choices\":[{\"delta\":{\"content\":\"hai\"}}]}\n\n",
    "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":120,\"completion_tokens\":7,\"prompt_tokens_details\":{\"cached_tokens\":100}}}\n\n",
    "data: [DONE]\n\n"
);

fn stats_in(dir: &TempDir) -> TokenStats {
    TokenStats::at(AppPaths::at(dir.path()).token_stats_file())
}

async fn server_with(response: wiremock::ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    any_chat().respond_with(response).mount(&server).await;
    server
}

#[tokio::test]
async fn streaming_usage_is_recorded() {
    let dir = tempdir().unwrap();
    let server = server_with(sse_response(USAGE_SSE)).await;
    let client = LlmClient::new(reqwest::Client::new()).with_token_stats(stats_in(&dir));
    let request = request_for(vec![model_on("Qwen", &server)], false);
    client.chat_stream(request, |_| {}).await.unwrap();
    let stats = stats_in(&dir).load();
    assert_eq!(
        (stats.input, stats.output, stats.cache, stats.calls),
        (120, 7, 100, 1)
    );
    assert_eq!(stats.models["Qwen"].calls, 1);
    assert_eq!(stats.days.values().map(|day| day.input).sum::<u64>(), 120);
}

#[tokio::test]
async fn streaming_without_usage_falls_back_to_estimates() {
    let dir = tempdir().unwrap();
    let server = server_with(sse_response(NAVIGATE_SSE)).await;
    let client = LlmClient::new(reqwest::Client::new()).with_token_stats(stats_in(&dir));
    let request = request_for(vec![model_on("Qwen", &server)], true);
    let messages_chars = serde_json::to_string(&request.messages).unwrap().len() as u64;
    client.chat_stream(request, |_| {}).await.unwrap();
    let stats = stats_in(&dir).load();
    assert_eq!(stats.input, messages_chars.div_ceil(4));
    assert_eq!(stats.calls, 1);
}

#[tokio::test]
async fn non_streaming_calls_accumulate_per_model() {
    let dir = tempdir().unwrap();
    let server = server_with(text_completion("ok")).await;
    let client = LlmClient::new(reqwest::Client::new()).with_token_stats(stats_in(&dir));
    for _ in 0..2 {
        let request = request_for(vec![model_on("Aux", &server)], false);
        client.chat(request).await.unwrap();
    }
    let stats = stats_in(&dir).load();
    assert_eq!((stats.input, stats.output, stats.calls), (6, 2, 2));
    assert_eq!(stats.models["Aux"].calls, 2);
}

#[test]
fn civil_dates_match_the_calendar() {
    assert_eq!(civil_date(0), "1970-01-01");
    assert_eq!(civil_date(951_782_400), "2000-02-29");
    assert_eq!(civil_date(1_797_379_200), "2026-12-16");
}
