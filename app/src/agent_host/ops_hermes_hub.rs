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

use super::bot_daemon::{
    hydrate_channel, paused, post_bot_bus as dispatch_bus, read_hub_secret, respond,
    routine_running, run_routine_now as trigger_routine, write_hub_secret,
};
use crate::agent_host::local_clock::local_clock;
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;
use agentic_core::gateway::inbound::next_routine_at;

fn webhook_port_state() -> &'static Mutex<Option<u16>> {
    static PORT: OnceLock<Mutex<Option<u16>>> = OnceLock::new();
    PORT.get_or_init(|| Mutex::new(None))
}
pub fn hub_root(app: &AppHandle) -> PathBuf {
    default_multi_bot_dir(&app.state::<AppState>().paths.data_dir)
}

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "hermesHubPage" => emit_hub(app, None, None),
        "hermesChannelSave" => save_channel(app, payload),
        "hermesChannelDelete" => delete_channel(app, payload),
        "hermesChannelTest" => test_channel(app, payload),
        "hermesWebhookStart" => start_webhook(app, payload),
        "hermesBotSave" => save_bot(app, payload),
        "hermesBotDelete" => delete_bot(app, payload),
        "hermesRoutineAdd" | "hermesRoutineToggle" | "hermesRoutineDelete" => {
            update_routine(app, op, payload)
        }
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
    for ch in &mut gateway.channels {
        ch.token.clear();
    }
    let bots = MultiBotStore::new(root.clone()).load();
    let clock = local_clock();
    let (now, offset) = (clock.now_unix(), clock.utc_offset_secs());
    let mut bots = json!(bots);
    let stopped = paused(app);
    for profile in bots["profiles"].as_array_mut().into_iter().flatten() {
        let active = profile["botMode247"] == true && !stopped;
        let bot_id = profile["id"].as_str().unwrap_or_default().to_owned();
        for rt in profile["routines"].as_array_mut().into_iter().flatten() {
            // A previous process can exit before persisting the final outcome.
            if rt["lastStatus"] == "Running"
                && !routine_running(&bot_id, rt["id"].as_str().unwrap_or_default())
            {
                rt["lastStatus"] = json!("Interrupted");
            }
            if active && rt["enabled"] == true {
                rt["nextRunAt"] = json!(next_routine_at(
                    rt["cronExpr"].as_str().unwrap_or_default(),
                    rt["lastRunAt"].as_u64().unwrap_or_default(),
                    now,
                    offset
                ));
            }
        }
    }
    let db_stats = StateDb::open(&root.join("state.db"))
        .map(|d| d.stats())
        .ok();
    let settings = load_settings(&app.state::<AppState>().paths);
    let models: Vec<String> = settings
        .models
        .iter()
        .map(|m| m.display_label().to_string())
        .collect();
    let cli_ids: Vec<&str> = CLI_AGENTS.iter().map(|c| c.id).collect();
    let running_port = *webhook_port_state()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    emit(
        app,
        "hermesHubRender",
        json!({
            "platforms": PLATFORM_KINDS, "gateway": gateway, "webhookRunningPort": running_port,
            "bots": bots, "stopped": stopped, "dbStats": db_stats, "models": models, "cliAgents": cli_ids,
            "notice": notice, "error": error,
        }),
    );
}

fn save_channel(app: &AppHandle, payload: &Value) {
    let platform = match validate_platform(payload["platform"].as_str().unwrap_or_default()) {
        Ok(p) => p,
        Err(e) => return emit_hub(app, None, Some(e)),
    };
    let id = sanitize_bot_id(payload["id"].as_str().unwrap_or(&platform));
    let final_id = if id.is_empty() { platform.clone() } else { id };
    let token = payload["token"].as_str().unwrap_or_default().trim();
    if !token.is_empty() {
        write_hub_secret(
            &app.state::<AppState>().paths,
            &format!("gateway:ch:{final_id}"),
            token,
        );
    }
    let ch = GatewayChannel {
        id: final_id.clone(),
        platform,
        label: payload["label"].as_str().unwrap_or("Channel").trim().into(),
        enabled: payload["enabled"].as_bool().unwrap_or(true),
        endpoint: payload["endpoint"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .into(),
        target: payload["target"].as_str().unwrap_or_default().trim().into(),
        token: String::new(),
        bot_profile: payload["botProfile"]
            .as_str()
            .unwrap_or("mochi-main")
            .trim()
            .into(),
    };
    let cfg_path = hub_root(app).join("channels.json");
    let mut cfg = load_hub_config(&cfg_path);
    cfg.channels.retain(|c| c.id != ch.id);
    cfg.channels.push(ch.clone());
    let _ = save_hub_config(&cfg_path, &cfg);
    emit_hub(
        app,
        Some(format!("Saved channel '{}' (token in Keychain).", ch.id)),
        None,
    );
}

fn delete_channel(app: &AppHandle, payload: &Value) {
    let (id, cfg_path) = (
        payload["id"].as_str().unwrap_or_default(),
        hub_root(app).join("channels.json"),
    );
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
    let (id, msg) = (
        payload["id"].as_str().unwrap_or_default().to_string(),
        payload["message"]
            .as_str()
            .unwrap_or("Hello from MochiAgent!")
            .to_string(),
    );
    let Some(raw) = load_hub_config(&hub_root(app).join("channels.json"))
        .channels
        .into_iter()
        .find(|c| c.id == id)
    else {
        return emit_hub(app, None, Some(format!("Channel '{id}' not found.")));
    };
    let (ch, app) = (
        hydrate_channel(&app.state::<AppState>().paths, raw),
        app.clone(),
    );
    tauri::async_runtime::spawn(async move {
        match dispatch_channel_message(&ch, &msg).await {
            Ok(ok) => emit_hub(&app, Some(format!("[{}] {ok}", ch.platform)), None),
            Err(err) => emit_hub(&app, None, Some(format!("[{}] {err}", ch.platform))),
        }
    });
}

fn start_webhook(app: &AppHandle, payload: &Value) {
    let (paths, cfg_path) = (
        app.state::<AppState>().paths.clone(),
        hub_root(app).join("channels.json"),
    );
    let mut cfg = load_hub_config(&cfg_path);
    cfg.webhook_port = payload["port"]
        .as_u64()
        .unwrap_or(cfg.webhook_port as u64)
        .clamp(1024, 65535) as u16;
    let raw_sec = payload["secret"].as_str().unwrap_or_default().trim();
    if !raw_sec.is_empty() {
        write_hub_secret(&paths, "gateway:webhook_secret", raw_sec);
    }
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
                if paused(&a) {
                    return;
                }
                let _ = StateDb::open(&r.join("state.db")).and_then(|db| {
                    db.insert(
                        "message",
                        "webhook",
                        &format!("webhook/{}", ev.route),
                        &ev.payload,
                        "webhook",
                    )
                });
                let _ = MultiBotStore::new(r.clone()).post_bus(
                    "webhook",
                    &ev.route,
                    "webhook",
                    &ev.payload,
                );
                if let Some(bot) = MultiBotStore::new(r.clone())
                    .load()
                    .profiles
                    .into_iter()
                    .find(|p| p.id == ev.route)
                {
                    if !bot.bot_mode_24_7 || paused(&a) {
                        return;
                    }
                    let channels = load_hub_config(&r.join("channels.json")).channels;
                    let target = bot.channels.first().and_then(|id| {
                        channels
                            .iter()
                            .find(|ch| ch.enabled && ch.id == *id && ch.bot_profile == bot.id)
                    });
                    respond(
                        &a,
                        &r,
                        &bot,
                        &format!("[Webhook /webhook/{}]\n{}", ev.route, ev.payload),
                        target,
                    )
                    .await;
                }
            });
        });
        match start_webhook_listener(cfg.webhook_port, secret, cb).await {
            Ok(port) => {
                *webhook_port_state()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = Some(port);
                emit_hub(
                    &app_c,
                    Some(format!(
                        "Webhook active on 127.0.0.1:{port}/webhook/<bot-id> (auto-wake)"
                    )),
                    None,
                );
            }
            Err(err) => emit_hub(&app_c, None, Some(err)),
        }
    });
}

fn save_bot(app: &AppHandle, payload: &Value) {
    let store = MultiBotStore::new(hub_root(app));
    let id = sanitize_bot_id(payload["id"].as_str().unwrap_or_default());
    if id.is_empty() {
        return emit_hub(app, None, Some("Bot ID required".into()));
    }
    let channels = payload["channels"]
        .as_str()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    let bot = BotProfile {
        id: id.clone(),
        name: payload["name"].as_str().unwrap_or(&id).trim().into(),
        role: payload["role"].as_str().unwrap_or("ops").trim().into(),
        model: payload["model"].as_str().unwrap_or_default().trim().into(),
        cli_delegate: payload["cliDelegate"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .into(),
        bot_mode_24_7: payload["botMode247"].as_bool().unwrap_or(false),
        channels,
        routines: Vec::new(),
    };
    if bot.bot_mode_24_7 {
        let _ = store.acquire_lock(&bot.id);
    } else {
        store.release_lock(&bot.id);
    }
    match store.update(|state| {
        if let Some(current) = state.profiles.iter_mut().find(|p| p.id == id) {
            *current = BotProfile {
                routines: std::mem::take(&mut current.routines),
                ..bot
            };
        } else {
            state.profiles.push(bot);
        }
        Ok(())
    }) {
        Ok(_) => emit_hub(app, Some(format!("Saved bot profile '@{id}'.")), None),
        Err(err) => emit_hub(app, None, Some(err)),
    }
}

fn update_routine(app: &AppHandle, op: &str, payload: &Value) {
    let field = |key: &str| payload[key].as_str().unwrap_or_default().trim();
    let bot_id = field("botId");
    let id = field("routineId");
    let root = hub_root(app);
    let store = MultiBotStore::new(root.clone());
    let clock = local_clock();
    let now = clock.now_unix();
    let result = store.update(|state| {
        let bot = state
            .profiles
            .iter_mut()
            .find(|b| b.id == bot_id)
            .ok_or("Bot not found")?;
        if !id.is_empty() || op != "hermesRoutineAdd" {
            let index = bot
                .routines
                .iter()
                .position(|r| r.id == id)
                .ok_or("Routine not found")?;
            if op == "hermesRoutineDelete" {
                bot.routines.remove(index);
                return Ok(());
            }
            if op == "hermesRoutineToggle" {
                let rt = &mut bot.routines[index];
                rt.enabled = !rt.enabled;
                return Ok(());
            }
        }
        let (name, expr, prompt, target) = (
            field("name"),
            field("cronExpr"),
            field("prompt"),
            field("targetChannel"),
        );
        if name.is_empty() || prompt.is_empty() {
            return Err("Enter a routine name and prompt.".into());
        }
        if next_routine_at(expr, 0, now, clock.utc_offset_secs()).is_none() {
            return Err(
                "Use daily:HH:MM or every:30s, every:5m, every:1h (minimum 30 seconds).".into(),
            );
        }
        if !target.is_empty()
            && !load_hub_config(&root.join("channels.json"))
                .channels
                .iter()
                .any(|ch| ch.id == target && ch.enabled)
        {
            return Err("Select an enabled channel.".into());
        }
        let mut item = BotRoutine {
            name: name.into(),
            cron_expr: expr.into(),
            prompt: prompt.into(),
            target_channel: target.into(),
            enabled: true,
            ..Default::default()
        };
        if id.is_empty() {
            item.id = format!(
                "rt-{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            );
            bot.routines.push(item);
        } else if let Some(rt) = bot.routines.iter_mut().find(|rt| rt.id == id) {
            item.id = rt.id.clone();
            item.enabled = rt.enabled;
            item.last_run_at = rt.last_run_at;
            item.last_success_at = rt.last_success_at;
            item.last_status = rt.last_status.clone();
            *rt = item;
        }
        Ok(())
    });
    match result {
        Ok(()) => {
            if op == "hermesRoutineAdd" {
                emit(
                    app,
                    "hermesRoutineSaved",
                    json!({"botId":bot_id,"routineId":id}),
                );
            }
            emit_hub(app, Some(format!("Updated routines for @{bot_id}.")), None)
        }
        Err(e) => emit_hub(app, None, Some(e)),
    }
}

fn run_routine_now(app: &AppHandle, payload: &Value) {
    trigger_routine(
        app,
        hub_root(app),
        payload["botId"].as_str().unwrap_or_default(),
        payload["routineId"].as_str().unwrap_or_default(),
    );
}

fn post_bot_bus(app: &AppHandle, payload: &Value) {
    let body = payload["message"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string();
    if !body.is_empty() {
        dispatch_bus(
            app,
            hub_root(app),
            payload["from"].as_str().unwrap_or("user"),
            payload["to"].as_str().unwrap_or_default(),
            body,
        );
    }
}
