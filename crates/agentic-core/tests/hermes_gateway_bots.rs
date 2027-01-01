use std::sync::{Arc, Mutex};

use agentic_core::gateway::channels::{
    GatewayChannel, GatewayHubConfig, PLATFORM_KINDS, load_hub_config, save_hub_config,
    validate_platform,
};
use agentic_core::gateway::inbound::is_routine_due;
use agentic_core::gateway::webhook_server::{WebhookEvent, start_webhook_listener};
use agentic_core::profiles::multi_bot::{BotProfile, BotRoutine, MultiBotStore};
use tempfile::tempdir;

#[tokio::test]
async fn multi_platform_gateway_webhook_and_multi_bot_bus_work() {
    assert_eq!(PLATFORM_KINDS.len(), 10);
    for p in ["telegram", "discord", "slack", "whatsapp", "imessage", "signal", "matrix", "teams", "email", "webhook"] {
        assert_eq!(validate_platform(p).unwrap(), p);
    }
    assert!(validate_platform("unknown_app").is_err());

    let dir = tempdir().unwrap();
    let cfg_path = dir.path().join("channels.json");
    let cfg = GatewayHubConfig {
        webhook_port: 8799,
        webhook_secret: "tok123".into(),
        webhook_enabled: true,
        channels: vec![GatewayChannel {
            id: "imsg-1".into(),
            platform: "imessage".into(),
            label: "Personal iMessage".into(),
            enabled: true,
            endpoint: String::new(),
            target: "obie@example.com".into(),
            token: String::new(),
            bot_profile: "pikoo".into(),
        }],
    };
    save_hub_config(&cfg_path, &cfg).unwrap();
    assert_eq!(load_hub_config(&cfg_path).channels.len(), 1);

    let received: Arc<Mutex<Vec<WebhookEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let rec_c = Arc::clone(&received);
    let port = start_webhook_listener(
        0,
        "secret-xyz".into(),
        Arc::new(move |ev| rec_c.lock().unwrap().push(ev)),
    )
    .await
    .unwrap();

    let client = reqwest::Client::new();
    let unauth = client
        .post(format!("http://127.0.0.1:{port}/webhook/github"))
        .body("{\"ping\":1}")
        .send()
        .await
        .unwrap();
    assert_eq!(unauth.status().as_u16(), 401);

    let ok = client
        .post(format!("http://127.0.0.1:{port}/webhook/github"))
        .bearer_auth("secret-xyz")
        .body("{\"event\":\"push\"}")
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status().as_u16(), 200);
    assert_eq!(received.lock().unwrap().len(), 1);
    assert_eq!(received.lock().unwrap()[0].route, "github");

    let store = MultiBotStore::new(dir.path().to_path_buf());
    store
        .upsert_profile(BotProfile {
            id: "pikoo".into(),
            name: "Pikoo 24/7".into(),
            role: "ops".into(),
            model: "deepseek-v4.1-flash".into(),
            cli_delegate: "hermes".into(),
            bot_mode_24_7: true,
            channels: vec!["telegram".into(), "imessage".into()],
            routines: vec![BotRoutine {
                id: "r1".into(),
                name: "Morning Brief".into(),
                cron_expr: "daily:07:30".into(),
                prompt: "Summarize inbox & tasks".into(),
                target_channel: "telegram".into(),
                enabled: true,
                last_run_at: 0,
                ..Default::default()
            }],
        })
        .unwrap();
    let lock = store.acquire_lock("pikoo").unwrap();
    assert!(lock.exists());
    let msg = store.post_bus("pikoo", "coder", "bus", "@coder check build status").unwrap();
    assert!(msg.to_bots.contains(&"coder".to_string()));
    store.release_lock("pikoo");

    assert!(is_routine_due("every:30m", 1000, 1000 + 1800));
    assert!(!is_routine_due("every:30m", 1000, 1000 + 600));
    assert!(is_routine_due("daily:07:30", 0, 7 * 3600 + 30 * 60 + 10));
    assert!(!is_routine_due("daily:07:30", 7 * 3600 + 30 * 60, 7 * 3600 + 30 * 60 + 20));
}
