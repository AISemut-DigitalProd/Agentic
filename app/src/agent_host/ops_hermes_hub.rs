use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use agentic_core::cli_agents::CLI_AGENTS;
use agentic_core::gateway::channels::{
    GatewayChannel, PLATFORM_KINDS, dispatch_channel_message, load_hub_config, save_hub_config,
    validate_platform,
};
use agentic_core::gateway::webhook_server::{WebhookEvent, start_webhook_listener};
use agentic_core::memory::StateDb;
use agentic_core::profiles::multi_bot::{
    BotProfile, BotRoutine, MultiBotStore, default_multi_bot_dir, sanitize_bot_id,
};
use agentic_core::settings::load_settings;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::bot_daemon::{execute_bot_turn, hydrate_channel, post_bot_bus as dispatch_bus, read_hub_secret, run_routine_now as trigger_routine, write_hub_secret};
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

fn webhook_port_state() -> &'static Mutex<Option<u16>> {
    static PORT: OnceLock<Mutex<Option<u16>>> = OnceLock::new();
    PORT.get_or_init(|| Mutex::new(None))
}
pub fn hub_root(app: &AppHandle) -> PathBuf { default_multi_bot_dir(&app.state::<AppState>().paths.data_dir) }

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "hermesHubPage" => emit_hub(app, None, None),
        "hermesChannelSave" => save_channel(app, payload),
        "hermesChannelDelete" => delete_channel(app, payload),
        "hermesChannelTest" => test_channel(app, payload),
        "hermesWebhookStart" => start_webhook(app, payload),
        "hermesBotSave" => save_bot(app, payload),
        "hermesBotDelete" => delete_bot(app, payload),
        "hermesRoutineAdd" => add_routine(app, payload),
        "hermesRoutineRunNow" => run_routine_now(app, payload),
        "hermesBotPost" => post_bot_bus(app, payload),
        _ => return false,
    }
    true
}

pub fn emit_hub(app: &AppHandle, notice: Option<String>, error: Option<String>) {
    let root = hub_root(app);
    let mut gateway = load_hub_config(&root.join("channels.json"));
    gateway.webhook_secret.clear();
    for ch in &mut gateway.channels { ch.token.clear(); }
    let bots = MultiBotStore::new(root.clone()).load();
    let db_stats = StateDb::open(&root.join("state.db")).map(|d| d.stats()).ok();
    let settings = load_settings(&app.state::<AppState>().paths);
    let models: Vec<String> = settings.models.iter().map(|m| m.display_label().to_string()).collect();
    let cli_ids: Vec<&str> = CLI_AGENTS.iter().map(|c| c.id).collect();
    let running_port = *webhook_port_state().lock().unwrap_or_else(|e| e.into_inner());
    emit(app, "hermesHubRender", json!({
        "platforms": PLATFORM_KINDS, "gateway": gateway, "webhookRunningPort": running_port,
        "bots": bots, "dbStats": db_stats, "models": models, "cliAgents": cli_ids,
        "notice": notice, "error": error,
    }));
}

fn save_channel(app: &AppHandle, payload: &Value) {
    let platform = match validate_platform(payload["platform"].as_str().unwrap_or_default()) {
        Ok(p) => p,
        Err(e) => return emit_hub(app, None, Some(e)),
    };
    let id = sanitize_bot_id(payload["id"].as_str().unwrap_or(&platform));
    let final_id = if id.is_empty() { platform.clone() } else { id };
    let token = payload["token"].as_str().unwrap_or_default().trim();
    if !token.is_empty() { write_hub_secret(&app.state::<AppState>().paths, &format!("gateway:ch:{final_id}"), token); }
    let ch = GatewayChannel {
        id: final_id.clone(), platform,
        label: payload["label"].as_str().unwrap_or("Channel").trim().into(),
        enabled: payload["enabled"].as_bool().unwrap_or(true),
        endpoint: payload["endpoint"].as_str().unwrap_or_default().trim().into(),
        target: payload["target"].as_str().unwrap_or_default().trim().into(),
        token: String::new(),
        bot_profile: payload["botProfile"].as_str().unwrap_or("mochi-main").trim().into(),
    };
    let cfg_path = hub_root(app).join("channels.json");
    let mut cfg = load_hub_config(&cfg_path);
    cfg.channels.retain(|c| c.id != ch.id);
    cfg.channels.push(ch.clone());
    let _ = save_hub_config(&cfg_path, &cfg);
    emit_hub(app, Some(format!("Saved channel '{}' (token in Keychain).", ch.id)), None);
}

fn delete_channel(app: &AppHandle, payload: &Value) {
    let (id, cfg_path) = (payload["id"].as_str().unwrap_or_default(), hub_root(app).join("channels.json"));
    let mut cfg = load_hub_config(&cfg_path);
    cfg.channels.retain(|c| c.id != id);
    let _ = save_hub_config(&cfg_path, &cfg);
    emit_hub(app, Some(format!("Removed channel '{id}'.")), None);
}

fn delete_bot(app: &AppHandle, payload: &Value) {
    let id = payload["id"].as_str().unwrap_or_default();
    let _ = MultiBotStore::new(hub_root(app)).remove_profile(id);
    emit_hub(app, Some(format!("Removed bot profile '@{id}'.")), None);
}

fn test_channel(app: &AppHandle, payload: &Value) {
    let (id, msg) = (payload["id"].as_str().unwrap_or_default().to_string(), payload["message"].as_str().unwrap_or("Hello from MochiAgent!").to_string());
    let Some(raw) = load_hub_config(&hub_root(app).join("channels.json")).channels.into_iter().find(|c| c.id == id) else {
        return emit_hub(app, None, Some(format!("Channel '{id}' not found.")));
    };
    let (ch, app) = (hydrate_channel(&app.state::<AppState>().paths, raw), app.clone());
    tauri::async_runtime::spawn(async move {
        match dispatch_channel_message(&ch, &msg).await {
            Ok(ok) => emit_hub(&app, Some(format!("[{}] {ok}", ch.platform)), None),
            Err(err) => emit_hub(&app, None, Some(format!("[{}] {err}", ch.platform))),
        }
    });
}

fn start_webhook(app: &AppHandle, payload: &Value) {
    let (paths, cfg_path) = (app.state::<AppState>().paths.clone(), hub_root(app).join("channels.json"));
    let mut cfg = load_hub_config(&cfg_path);
    cfg.webhook_port = payload["port"].as_u64().unwrap_or(cfg.webhook_port as u64).clamp(1024, 65535) as u16;
    let raw_sec = payload["secret"].as_str().unwrap_or_default().trim();
    if !raw_sec.is_empty() { write_hub_secret(&paths, "gateway:webhook_secret", raw_sec); }
    let secret = read_hub_secret(&paths, "gateway:webhook_secret", &cfg.webhook_secret);
    cfg.webhook_secret.clear();
    cfg.webhook_enabled = true;
    let _ = save_hub_config(&cfg_path, &cfg);
    let (root, app_c) = (hub_root(app), app.clone());
    tauri::async_runtime::spawn(async move {
        let app_ev = app_c.clone();
        let cb = Arc::new(move |ev: WebhookEvent| {
            let (r, a) = (root.clone(), app_ev.clone());
            tauri::async_runtime::spawn(async move {
                let _ = StateDb::open(&r.join("state.db")).and_then(|db| db.insert("message", "webhook", &format!("webhook/{}", ev.route), &ev.payload, "webhook"));
                let _ = MultiBotStore::new(r.clone()).post_bus("webhook", &ev.route, "webhook", &ev.payload);
                if let Some(bot) = MultiBotStore::new(r.clone()).load().profiles.into_iter().find(|p| p.id == ev.route) {
                    let _ = execute_bot_turn(&a, &r, &bot, &format!("[Webhook /webhook/{}]\n{}", ev.route, ev.payload), bot.channels.first().map(String::as_str)).await;
                }
            });
        });
        match start_webhook_listener(cfg.webhook_port, secret, cb).await {
            Ok(port) => {
                *webhook_port_state().lock().unwrap_or_else(|e| e.into_inner()) = Some(port);
                emit_hub(&app_c, Some(format!("Webhook active on 127.0.0.1:{port}/webhook/<bot-id> (auto-wake)")), None);
            }
            Err(err) => emit_hub(&app_c, None, Some(err)),
        }
    });
}

fn save_bot(app: &AppHandle, payload: &Value) {
    let store = MultiBotStore::new(hub_root(app));
    let id = sanitize_bot_id(payload["id"].as_str().unwrap_or_default());
    let existing = store.load().profiles.into_iter().find(|p| p.id == id);
    let channels = payload["channels"].as_str().unwrap_or_default().split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect();
    let bot = BotProfile {
        id: id.clone(), name: payload["name"].as_str().unwrap_or(&id).trim().into(),
        role: payload["role"].as_str().unwrap_or("ops").trim().into(),
        model: payload["model"].as_str().unwrap_or_default().trim().into(),
        cli_delegate: payload["cliDelegate"].as_str().unwrap_or_default().trim().into(),
        bot_mode_24_7: payload["botMode247"].as_bool().unwrap_or(false),
        channels, routines: existing.map(|p| p.routines).unwrap_or_default(),
    };
    if bot.bot_mode_24_7 { let _ = store.acquire_lock(&bot.id); } else { store.release_lock(&bot.id); }
    match store.upsert_profile(bot) {
        Ok(_) => emit_hub(app, Some(format!("Saved bot profile '@{id}'.")), None),
        Err(err) => emit_hub(app, None, Some(err)),
    }
}

fn add_routine(app: &AppHandle, payload: &Value) {
    let (bot_id, store) = (payload["botId"].as_str().unwrap_or_default(), MultiBotStore::new(hub_root(app)));
    let Some(mut bot) = store.load().profiles.into_iter().find(|p| p.id == bot_id) else {
        return emit_hub(app, None, Some(format!("Bot '@{bot_id}' not found.")));
    };
    bot.routines.push(BotRoutine {
        id: format!("rt-{}", bot.routines.len() + 1),
        name: payload["name"].as_str().unwrap_or("Routine").trim().into(),
        cron_expr: payload["cronExpr"].as_str().unwrap_or("every:30m").trim().into(),
        prompt: payload["prompt"].as_str().unwrap_or_default().trim().into(),
        target_channel: payload["targetChannel"].as_str().unwrap_or_default().trim().into(),
        enabled: true, last_run_at: 0,
    });
    let _ = store.upsert_profile(bot);
    emit_hub(app, Some(format!("Added 24/7 routine to @{bot_id}.")), None);
}

fn run_routine_now(app: &AppHandle, payload: &Value) {
    trigger_routine(app, hub_root(app), payload["botId"].as_str().unwrap_or_default(), payload["routineId"].as_str().unwrap_or_default());
}

fn post_bot_bus(app: &AppHandle, payload: &Value) {
    let body = payload["message"].as_str().unwrap_or_default().trim().to_string();
    if !body.is_empty() {
        dispatch_bus(app, hub_root(app), payload["from"].as_str().unwrap_or("user"), payload["to"].as_str().unwrap_or_default(), body);
    }
}
