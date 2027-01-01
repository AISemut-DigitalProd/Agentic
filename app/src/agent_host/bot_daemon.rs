use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use agentic_core::cli_agents::{CLI_IDLE_TIMEOUT, IdleHooks, execute_cli};
use agentic_core::gateway::channels::{GatewayChannel, dispatch_channel_message, load_hub_config};
use agentic_core::gateway::inbound::{
    is_routine_due, poll_discord_messages, poll_imessage_chat_db, poll_matrix_sync,
};
use agentic_core::memory::{PersonaStore, StateDb};
use agentic_core::profiles::multi_bot::{BotProfile, MultiBotStore, default_multi_bot_dir};
use agentic_core::settings::{AppPaths, load_secrets, save_secrets};
use tauri::{AppHandle, Manager};

use crate::agent_host::actions::orchestrate::call_worker_llm;
use crate::agent_host::ops_extras::ops_hermes_hub::emit_hub;
use crate::state::AppState;

const POLL_SECS: u64 = 30;

fn cursors() -> &'static Mutex<HashMap<String, String>> {
    static MAP: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    MAP.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn read_hub_secret(paths: &AppPaths, key: &str, fallback: &str) -> String {
    let secrets = load_secrets(paths);
    if let Some(val) = secrets.get(key) && !val.trim().is_empty() {
        return val.to_string();
    }
    fallback.to_string()
}

pub fn write_hub_secret(paths: &AppPaths, key: &str, value: &str) {
    if value.trim().is_empty() {
        return;
    }
    let mut secrets = load_secrets(paths);
    secrets.set(key.to_string(), value.trim().to_string());
    let _ = save_secrets(paths, &secrets);
}

pub fn hydrate_channel(paths: &AppPaths, mut ch: GatewayChannel) -> GatewayChannel {
    ch.token = read_hub_secret(paths, &format!("gateway:ch:{}", ch.id), &ch.token);
    ch
}

pub async fn execute_bot_turn(
    app: &AppHandle,
    root: &PathBuf,
    bot: &BotProfile,
    incoming: &str,
    reply_channel: Option<&str>,
) -> String {
    let paths = app.state::<AppState>().paths.clone();
    let persona = PersonaStore::new(root.join("personas")).render_prompt_block(&bot.id);
    let full_prompt = format!("{persona}\n\nTask / Message for @{}:\n{incoming}", bot.id);
    let reply = if !bot.cli_delegate.trim().is_empty() {
        let cli_id = bot.cli_delegate.clone();
        let prompt_c = full_prompt.clone();
        tokio::task::spawn_blocking(move || {
            let mut on_chunk = |_| {};
            let mut on_wait = |_| {};
            let mut hooks = IdleHooks { on_chunk: &mut on_chunk, on_wait: &mut on_wait };
            execute_cli(&cli_id, &prompt_c, CLI_IDLE_TIMEOUT, &mut hooks)
                .map_err(|e| e.message)
        })
        .await
        .unwrap_or_else(|e| Err(e.to_string()))
        .unwrap_or_else(|e| format!("CLI delegate '{}' error: {e}", bot.cli_delegate))
    } else {
        call_worker_llm(&paths, &bot.role, &full_prompt, &bot.model)
            .await
            .map(|(t, _)| t)
            .unwrap_or_else(|e| format!("Bot error: {e}"))
    };
    let _ = MultiBotStore::new(root.clone()).post_bus(&bot.id, "", reply_channel.unwrap_or("bus"), &reply);
    let _ = StateDb::open(&root.join("state.db")).and_then(|db| db.insert("message", &bot.id, "bot-reply", &reply, "bot"));
    if let Some(ch_id) = reply_channel.filter(|s| !s.trim().is_empty()) {
        let cfg = load_hub_config(&root.join("channels.json"));
        if let Some(ch) = cfg.channels.into_iter().find(|c| c.id == ch_id || c.platform == ch_id) {
            let hydrated = hydrate_channel(&paths, ch);
            let _ = dispatch_channel_message(&hydrated, &reply).await;
        }
    }
    emit_hub(app, Some(format!("@{} completed turn.", bot.id)), None);
    reply
}

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(POLL_SECS));
        interval.tick().await;
        loop {
            interval.tick().await;
            tick_routines(&app).await;
            tick_inbound_channels(&app).await;
        }
    });
}

async fn tick_routines(app: &AppHandle) {
    let root = default_multi_bot_dir(&app.state::<AppState>().paths.data_dir);
    let store = MultiBotStore::new(root.clone());
    let mut state = store.load();
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut due_jobs = Vec::new();
    for bot in &mut state.profiles {
        if !bot.bot_mode_24_7 { continue; }
        let snap = bot.clone();
        for rt in &mut bot.routines {
            if rt.enabled && !rt.prompt.trim().is_empty() && is_routine_due(&rt.cron_expr, rt.last_run_at, now) {
                rt.last_run_at = now;
                due_jobs.push((snap.clone(), rt.name.clone(), rt.prompt.clone(), rt.target_channel.clone()));
            }
        }
    }
    if due_jobs.is_empty() { return; }
    let _ = store.save(&state);
    for (bot, name, prompt, ch) in due_jobs {
        let target = (!ch.is_empty()).then_some(ch.as_str());
        let _ = execute_bot_turn(app, &root, &bot, &format!("[Routine: {name}]\n{prompt}"), target).await;
    }
}

async fn tick_inbound_channels(app: &AppHandle) {
    let paths = app.state::<AppState>().paths.clone();
    let root = default_multi_bot_dir(&paths.data_dir);
    let cfg = load_hub_config(&root.join("channels.json"));
    let bots = MultiBotStore::new(root.clone()).load().profiles;
    for raw_ch in cfg.channels {
        if !raw_ch.enabled { continue; }
        let Some(bot) = bots.iter().find(|b| b.id == raw_ch.bot_profile && b.bot_mode_24_7) else { continue };
        let ch = hydrate_channel(&paths, raw_ch);
        let prev = cursors().lock().unwrap_or_else(|e| e.into_inner()).get(&ch.id).cloned().unwrap_or_default();
        let events = match ch.platform.as_str() {
            "imessage" => {
                let rowid = prev.parse::<i64>().unwrap_or(0);
                let ch_id = ch.id.clone();
                match tokio::task::spawn_blocking(move || poll_imessage_chat_db(&ch_id, rowid)).await.ok().and_then(|r| r.ok()) {
                    Some((evs, next)) => {
                        cursors().lock().unwrap_or_else(|e| e.into_inner()).insert(ch.id.clone(), next.to_string());
                        evs
                    }
                    None => Vec::new(),
                }
            }
            "discord" => match poll_discord_messages(&ch.id, &ch.target, &ch.token, &prev).await {
                Ok((evs, next)) => {
                    cursors().lock().unwrap_or_else(|e| e.into_inner()).insert(ch.id.clone(), next);
                    evs
                }
                Err(_) => Vec::new(),
            },
            "matrix" => match poll_matrix_sync(&ch.id, &ch.endpoint, &ch.target, &ch.token, &prev).await {
                Ok((evs, next)) => {
                    cursors().lock().unwrap_or_else(|e| e.into_inner()).insert(ch.id.clone(), next);
                    evs
                }
                Err(_) => Vec::new(),
            },
            _ => Vec::new(),
        };
        for ev in events {
            let prompt = format!("Inbound {} message from {}:\n{}", ev.platform, ev.sender, ev.text);
            let _ = StateDb::open(&root.join("state.db")).and_then(|db| db.insert("message", &bot.id, &format!("in:{}", ev.sender), &ev.text, &ev.platform));
            let _ = execute_bot_turn(app, &root, bot, &prompt, Some(&ch.id)).await;
        }
    }
}

pub fn run_routine_now(app: &AppHandle, root: PathBuf, bot_id: &str, rt_id: &str) {
    let Some(bot) = MultiBotStore::new(root.clone()).load().profiles.into_iter().find(|p| p.id == bot_id) else { return };
    let Some(rt) = bot.routines.iter().find(|r| r.id == rt_id).cloned() else { return };
    let app_c = app.clone();
    emit_hub(app, Some(format!("Running routine '{}' on @{}...", rt.name, bot.id)), None);
    tauri::async_runtime::spawn(async move {
        let ch = (!rt.target_channel.is_empty()).then_some(rt.target_channel.as_str());
        let _ = execute_bot_turn(&app_c, &root, &bot, &format!("[Manual Routine: {}]\n{}", rt.name, rt.prompt), ch).await;
    });
}

pub fn post_bot_bus(app: &AppHandle, root: PathBuf, from: &str, to: &str, body: String) {
    let Ok(msg) = MultiBotStore::new(root.clone()).post_bus(from, to, "bus", &body) else { return };
    let _ = StateDb::open(&root.join("state.db")).and_then(|db| db.insert("message", from, "bot-bus", &body, "bot"));
    emit_hub(app, Some("Posted to Inter-Bot Bus.".into()), None);
    let (app_c, targets) = (app.clone(), msg.to_bots);
    tauri::async_runtime::spawn(async move {
        let all = MultiBotStore::new(root.clone()).load().profiles;
        for target in targets {
            if let Some(bot) = all.iter().find(|p| p.id == target) { let _ = execute_bot_turn(&app_c, &root, bot, &body, None).await; }
        }
    });
}
