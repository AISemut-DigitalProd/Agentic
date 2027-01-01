use crate::agent_host::{automation_setup::app_estop, local_clock::local_clock};
use agentic_core::estop::EmergencyStop;
use agentic_core::profiles::multi_bot::BotRoutine;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use agentic_core::cli_agents::{CLI_IDLE_TIMEOUT, IdleHooks, execute_cli};
use agentic_core::gateway::channels::{GatewayChannel, dispatch_channel_message, load_hub_config};
use agentic_core::gateway::inbound::{
    next_routine_at, poll_discord_messages, poll_imessage_chat_db, poll_matrix_sync,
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
    if let Some(val) = secrets.get(key)
        && !val.trim().is_empty()
    {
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

const STOPPED: &str = "Stopped by E-Stop";

pub fn paused(app: &AppHandle) -> bool {
    app_estop(&app.state::<AppState>().paths).is_engaged()
}

async fn guarded<T>(
    stop: &EmergencyStop,
    work: impl std::future::Future<Output = Result<T, &'static str>>,
) -> Result<T, &'static str> {
    tokio::pin!(work);
    loop {
        if stop.is_engaged() {
            return Err(STOPPED);
        }
        tokio::select! {
            biased;
            _ = tokio::time::sleep(Duration::from_millis(200)) => continue,
            result = &mut work => return if stop.is_engaged() { Err(STOPPED) } else { result },
        }
    }
}

fn channel_matches(current: &GatewayChannel, origin: &GatewayChannel) -> bool {
    current.enabled
        && current.id == origin.id
        && current.platform == origin.platform
        && current.target == origin.target
        && current.endpoint == origin.endpoint
        && current.bot_profile == origin.bot_profile
}

fn channel(root: &std::path::Path, id: &str) -> Result<GatewayChannel, &'static str> {
    load_hub_config(&root.join("channels.json"))
        .channels
        .into_iter()
        .find(|ch| ch.enabled && ch.id == id)
        .ok_or("Channel unavailable")
}

pub async fn execute_bot_turn(
    app: &AppHandle,
    root: &PathBuf,
    bot: &BotProfile,
    incoming: &str,
    origin: Option<&GatewayChannel>,
    routine: Option<&BotRoutine>,
) -> Result<(), &'static str> {
    let paths = app.state::<AppState>().paths.clone();
    let stop = app_estop(&paths);
    let store = MultiBotStore::new(root.clone());
    let check = || {
        if stop.is_engaged() {
            return Err(STOPPED);
        }
        let state = store.load();
        let current = state
            .profiles
            .iter()
            .find(|b| b.id == bot.id)
            .ok_or("Bot removed")?;
        if current.bot_mode_24_7 != bot.bot_mode_24_7 {
            return Err("Bot mode changed");
        }
        if let Some(rt) = routine
            && !current.routines.iter().any(|r| r == rt)
        {
            return Err("Routine changed");
        }
        if let Some(ch) = origin
            && !channel_matches(&channel(root, &ch.id)?, ch)
        {
            return Err("Channel changed");
        }
        Ok(())
    };
    check()?;
    let persona = PersonaStore::new(root.join("personas")).render_prompt_block(&bot.id);
    let full_prompt = format!("{persona}\n\nTask / Message for @{}:\n{incoming}", bot.id);
    let reply = guarded(&stop, async {
        if !bot.cli_delegate.trim().is_empty() {
            let cli_id = bot.cli_delegate.clone();
            tokio::task::spawn_blocking(move || {
                let mut on_chunk = |_| {};
                let mut on_wait = |_| {};
                let mut hooks = IdleHooks {
                    on_chunk: &mut on_chunk,
                    on_wait: &mut on_wait,
                };
                execute_cli(&cli_id, &full_prompt, CLI_IDLE_TIMEOUT, &mut hooks)
                    .map_err(|_| "CLI failed")
            })
            .await
            .map_err(|_| "CLI failed")?
        } else {
            call_worker_llm(&paths, &bot.role, &full_prompt, &bot.model)
                .await
                .map(|(text, _)| text)
                .map_err(|_| "Model failed")
        }
    })
    .await?;
    if reply.trim().is_empty() {
        return Err("Empty reply");
    }
    check()?;
    if let Some(ch) = origin {
        let hydrated = hydrate_channel(&paths, ch.clone());
        check()?;
        guarded(&stop, async {
            dispatch_channel_message(&hydrated, &reply)
                .await
                .map_err(|_| "Delivery failed")
        })
        .await?;
    }
    if stop.is_engaged() {
        return Err(STOPPED);
    }
    store
        .post_bus(&bot.id, "", origin.map_or("bus", |c| &c.id), &reply)
        .map_err(|_| "Bus write failed")?;
    StateDb::open(&root.join("state.db"))
        .and_then(|db| db.insert("message", &bot.id, "bot-reply", &reply, "bot"))
        .map_err(|_| "History write failed")?;
    Ok(())
}

pub async fn respond(
    app: &AppHandle,
    root: &PathBuf,
    bot: &BotProfile,
    prompt: &str,
    origin: Option<&GatewayChannel>,
) {
    match execute_bot_turn(app, root, bot, prompt, origin, None).await {
        Ok(()) => emit_hub(app, Some(format!("@{} completed turn.", bot.id)), None),
        Err(reason) => emit_hub(app, None, Some(format!("@{} · {reason}", bot.id))),
    }
}

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(POLL_SECS));
        interval.tick().await;
        loop {
            interval.tick().await;
            if paused(&app) {
                continue;
            }
            tick_routines(&app).await;
            tick_inbound_channels(&app).await;
        }
    });
}

async fn tick_routines(app: &AppHandle) {
    let root = default_multi_bot_dir(&app.state::<AppState>().paths.data_dir);
    let clock = local_clock();
    let now = clock.now_unix();
    let offset = clock.utc_offset_secs();
    for bot in MultiBotStore::new(root.clone()).load().profiles {
        if !bot.bot_mode_24_7 {
            continue;
        }
        for rt in bot.routines {
            if paused(app) {
                return;
            }
            if rt.enabled
                && next_routine_at(&rt.cron_expr, rt.last_run_at, now, offset) == Some(now)
            {
                run_routine(app, &root, &bot.id, &rt.id, false).await;
            }
        }
    }
}

static ACTIVE: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

pub(super) fn routine_running(bot_id: &str, id: &str) -> bool {
    ACTIVE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|(bot, rt)| bot == bot_id && rt == id)
}

async fn run_routine(app: &AppHandle, root: &PathBuf, bot_id: &str, id: &str, manual: bool) {
    if paused(app) {
        return emit_hub(app, None, Some(STOPPED.into()));
    }
    let key = (bot_id.to_owned(), id.to_owned());
    {
        let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        if active.contains(&key) {
            drop(active);
            return emit_hub(app, None, Some("Routine already running".into()));
        }
        active.push(key.clone());
    }
    let store = MultiBotStore::new(root.clone());
    let clock = local_clock();
    let now = clock.now_unix();
    let claim = store.update(|state| {
        let bot = state
            .profiles
            .iter_mut()
            .find(|b| b.id == bot_id)
            .ok_or("Bot not found")?;
        let rt = bot
            .routines
            .iter_mut()
            .find(|r| r.id == id)
            .ok_or("Routine not found")?;
        if !manual
            && (!bot.bot_mode_24_7
                || !rt.enabled
                || next_routine_at(&rt.cron_expr, rt.last_run_at, now, clock.utc_offset_secs())
                    != Some(now))
        {
            return Ok(None);
        }
        if rt.prompt.trim().is_empty() {
            return Err("Empty routine prompt".into());
        }
        rt.last_run_at = now;
        rt.last_status = "Running".into();
        let rt = rt.clone();
        Ok(Some((bot.clone(), rt)))
    });
    match claim {
        Err(e) => emit_hub(app, None, Some(e)),
        Ok(None) => {}
        Ok(Some((bot, rt))) => {
            emit_hub(app, Some(format!("Running {}…", rt.name)), None);
            let result = async {
                let ch = if rt.target_channel.is_empty() {
                    None
                } else {
                    Some(channel(root, &rt.target_channel)?)
                };
                execute_bot_turn(
                    app,
                    root,
                    &bot,
                    &format!("[Routine: {}]\n{}", rt.name, rt.prompt),
                    ch.as_ref(),
                    Some(&rt),
                )
                .await
            }
            .await;
            // No blind retry: the external service may already have accepted the send.
            let saved = store.update(|state| {
                if let Some(item) =
                    state
                        .profiles
                        .iter_mut()
                        .find(|b| b.id == bot_id)
                        .and_then(|b| {
                            b.routines
                                .iter_mut()
                                .find(|r| r.id == id && r.last_run_at == now)
                        })
                {
                    item.last_status = result.err().unwrap_or("Completed").into();
                    if result.is_ok() {
                        item.last_success_at = clock.now_unix();
                    }
                }
                Ok(())
            });
            match saved.and_then(|_| result.map_err(String::from)) {
                Ok(()) => emit_hub(app, Some(format!("{} completed.", rt.name)), None),
                Err(e) => emit_hub(app, None, Some(format!("{} · {e}", rt.name))),
            }
        }
    }
    ACTIVE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|k| k != &key);
}

async fn tick_inbound_channels(app: &AppHandle) {
    let paths = app.state::<AppState>().paths.clone();
    let root = default_multi_bot_dir(&paths.data_dir);
    let cfg = load_hub_config(&root.join("channels.json"));
    let bots = MultiBotStore::new(root.clone()).load().profiles;
    for raw_ch in cfg.channels {
        if paused(app) {
            return;
        }
        if !raw_ch.enabled {
            continue;
        }
        let Some(bot) = bots
            .iter()
            .find(|b| b.id == raw_ch.bot_profile && b.bot_mode_24_7)
        else {
            continue;
        };
        let ch = hydrate_channel(&paths, raw_ch);
        let key = format!(
            "{:?}",
            (
                &ch.id,
                &ch.platform,
                &ch.target,
                &ch.bot_profile,
                &ch.endpoint
            )
        );
        if paused(app) {
            return;
        }
        let prev = cursors()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&key)
            .cloned()
            .unwrap_or_default();
        let events = match ch.platform.as_str() {
            "imessage" => {
                let rowid = prev.parse::<i64>().unwrap_or(0);
                let ch_id = ch.id.clone();
                let target = ch.target.clone();
                match tokio::task::spawn_blocking(move || {
                    poll_imessage_chat_db(&ch_id, &target, rowid)
                })
                .await
                .ok()
                .and_then(|r| r.ok())
                {
                    Some((evs, next)) => {
                        cursors()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(key.clone(), next.to_string());
                        evs
                    }
                    None => Vec::new(),
                }
            }
            "discord" => match poll_discord_messages(&ch.id, &ch.target, &ch.token, &prev).await {
                Ok((evs, next)) => {
                    cursors()
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(key.clone(), next);
                    evs
                }
                Err(_) => Vec::new(),
            },
            "matrix" => {
                match poll_matrix_sync(&ch.id, &ch.endpoint, &ch.target, &ch.token, &prev).await {
                    Ok((evs, next)) => {
                        cursors()
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(key.clone(), next);
                        evs
                    }
                    Err(_) => Vec::new(),
                }
            }
            _ => Vec::new(),
        };
        for ev in events {
            if paused(app) {
                return;
            }
            if ev.channel_id != ch.id
                || (ch.platform == "imessage" && ev.sender != ch.target.trim())
                || !channel(&root, &ch.id).is_ok_and(|current| channel_matches(&current, &ch))
            {
                continue;
            }
            let prompt = format!(
                "Inbound {} message from {}:\n{}",
                ev.platform, ev.sender, ev.text
            );
            let _ = StateDb::open(&root.join("state.db")).and_then(|db| {
                db.insert(
                    "message",
                    &bot.id,
                    &format!("in:{}", ev.sender),
                    &ev.text,
                    &ev.platform,
                )
            });
            respond(app, &root, bot, &prompt, Some(&ch)).await;
        }
    }
}

pub fn run_routine_now(app: &AppHandle, root: PathBuf, bot_id: &str, rt_id: &str) {
    let (app, bot_id, rt_id) = (app.clone(), bot_id.to_string(), rt_id.to_string());
    tauri::async_runtime::spawn(async move {
        run_routine(&app, &root, &bot_id, &rt_id, true).await;
    });
}

pub fn post_bot_bus(app: &AppHandle, root: PathBuf, from: &str, to: &str, body: String) {
    if paused(app) {
        return emit_hub(app, None, Some(STOPPED.into()));
    }
    let Ok(msg) = MultiBotStore::new(root.clone()).post_bus(from, to, "bus", &body) else {
        return;
    };
    let _ = StateDb::open(&root.join("state.db"))
        .and_then(|db| db.insert("message", from, "bot-bus", &body, "bot"));
    emit_hub(app, Some("Posted to Inter-Bot Bus.".into()), None);
    let (app_c, targets) = (app.clone(), msg.to_bots);
    tauri::async_runtime::spawn(async move {
        let all = MultiBotStore::new(root.clone()).load().profiles;
        for target in targets {
            if let Some(bot) = all.iter().find(|p| p.id == target) {
                respond(&app_c, &root, bot, &body, None).await;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn stop_blocks_new_and_inflight_work() {
        let root = std::env::temp_dir().join(format!("mochi-estop-bot-{}", std::process::id()));
        let stop = EmergencyStop::in_dir(&root);
        let mut sends = 0;
        stop.engage("test", 1).unwrap();
        let result = guarded(&stop, async {
            sends += 1;
            Ok(())
        })
        .await;
        assert_eq!(result, Err(STOPPED));
        stop.disengage().unwrap();
        let result = guarded(&stop, async {
            stop.engage("test", 2).unwrap();
            tokio::time::sleep(Duration::from_millis(500)).await;
            sends += 1;
            Ok(())
        })
        .await;
        assert_eq!(result, Err(STOPPED));
        assert_eq!(sends, 0);
        stop.disengage().unwrap();
        let _ = std::fs::remove_dir(root);
    }
}
