mod llm_server;

use std::sync::Arc;
use std::time::Duration;

use agentic_core::agent::{LlmBridge, LlmPort, ReplySlot, take_slot};
use agentic_core::llm::{ChatReply, LlmClient, SavingPolicy, SavingsTracker};
use llm_server::{any_chat, model_on, request_for, text_completion};
use serde_json::json;
use wiremock::{MockServer, ResponseTemplate};

const POLL_INTERVAL: Duration = Duration::from_millis(20);
const POLL_ATTEMPTS: usize = 250;
const MAIN_LABEL: &str = "Main";
const CHEAP_LABEL: &str = "Cheap";
const LIGHT_PROMPT: &str = "Summarize this article about solar panels";
const HEAVY_PROMPT: &str = "Debug this failing integration test";

struct Servers {
    main: MockServer,
    cheap: MockServer,
}

async fn servers() -> Servers {
    let main = MockServer::start().await;
    let cheap = MockServer::start().await;
    any_chat()
        .respond_with(text_completion("from main"))
        .mount(&main)
        .await;
    any_chat()
        .respond_with(text_completion("from cheap"))
        .mount(&cheap)
        .await;
    Servers { main, cheap }
}

fn bridge_for(servers: &Servers, tracker: SavingsTracker, policy: SavingPolicy) -> LlmBridge {
    let models = vec![
        model_on(MAIN_LABEL, &servers.main),
        model_on(CHEAP_LABEL, &servers.cheap),
    ];
    let client = Arc::new(LlmClient::new(reqwest::Client::new()));
    let template = request_for(models, false);
    let bridge = LlmBridge::new(client, tokio::runtime::Handle::current(), template)
        .with_savings_tracker(tracker);
    bridge.set_saving_policy(policy);
    bridge
}

fn cheap_policy(enabled: bool) -> SavingPolicy {
    SavingPolicy {
        enabled,
        cheap_model_label: CHEAP_LABEL.into(),
        ..SavingPolicy::default()
    }
}

async fn ask(bridge: &LlmBridge, prompt: &str) -> ChatReply {
    let slot = ReplySlot::default();
    bridge.start(vec![json!({"role":"user","content":prompt})], slot.clone());
    for _ in 0..POLL_ATTEMPTS {
        if let Some(reply) = take_slot(&slot) {
            return reply.unwrap();
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
    panic!("bridge never filled the reply slot");
}

#[tokio::test(flavor = "multi_thread")]
async fn light_task_goes_to_the_cheap_model_and_heavy_task_stays_on_main() {
    let servers = servers().await;
    let tracker = SavingsTracker::new();
    let bridge = bridge_for(&servers, tracker.clone(), cheap_policy(true));
    assert_eq!(ask(&bridge, LIGHT_PROMPT).await.model, CHEAP_LABEL);
    assert_eq!(ask(&bridge, HEAVY_PROMPT).await.model, MAIN_LABEL);
    let report = bridge.savings_report();
    assert_eq!(report.total_tasks, 2);
    assert_eq!(report.cheap_tasks, 1);
    assert_eq!(report.local_tasks, 0);
    assert!(report.saved_cost_usd > 0.0);
    assert_eq!(tracker.report(), report);
}

#[tokio::test(flavor = "multi_thread")]
async fn saving_mode_off_keeps_everything_on_the_first_model_and_records_nothing() {
    let servers = servers().await;
    let bridge = bridge_for(&servers, SavingsTracker::new(), cheap_policy(false));
    assert_eq!(ask(&bridge, LIGHT_PROMPT).await.model, MAIN_LABEL);
    assert_eq!(bridge.savings_report().total_tasks, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn default_bridge_never_diverts() {
    let servers = servers().await;
    let client = Arc::new(LlmClient::new(reqwest::Client::new()));
    let models = vec![
        model_on(MAIN_LABEL, &servers.main),
        model_on(CHEAP_LABEL, &servers.cheap),
    ];
    let bridge = LlmBridge::new(
        client,
        tokio::runtime::Handle::current(),
        request_for(models, false),
    );
    assert_eq!(ask(&bridge, LIGHT_PROMPT).await.model, MAIN_LABEL);
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_cheap_model_is_booked_as_a_main_task() {
    let servers = servers().await;
    servers.cheap.reset().await;
    any_chat()
        .respond_with(ResponseTemplate::new(503))
        .mount(&servers.cheap)
        .await;
    let bridge = bridge_for(&servers, SavingsTracker::new(), cheap_policy(true));
    assert_eq!(ask(&bridge, LIGHT_PROMPT).await.model, MAIN_LABEL);
    let report = bridge.savings_report();
    assert_eq!(report.total_tasks, 1);
    assert_eq!(report.cheap_tasks, 0);
}
