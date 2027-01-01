use std::path::PathBuf;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InboundEvent {
    pub channel_id: String,
    pub platform: String,
    pub sender: String,
    pub text: String,
    pub cursor: String,
}

pub fn is_routine_due(cron_expr: &str, last_run_at: u64, now_epoch: u64) -> bool {
    let expr = cron_expr.trim().to_ascii_lowercase();
    if let Some(rest) = expr.strip_prefix("every:") {
        let secs = if let Some(m) = rest.strip_suffix('m') {
            m.trim().parse::<u64>().ok().map(|v| v.max(1) * 60)
        } else if let Some(h) = rest.strip_suffix('h') {
            h.trim().parse::<u64>().ok().map(|v| v.max(1) * 3600)
        } else if let Some(s) = rest.strip_suffix('s') {
            s.trim().parse::<u64>().ok().map(|v| v.max(30))
        } else {
            None
        };
        return secs.is_some_and(|interval| now_epoch.saturating_sub(last_run_at) >= interval);
    }
    if let Some(rest) = expr.strip_prefix("daily:") {
        let Some((hh, mm)) = rest.split_once(':') else { return false };
        let (Ok(h), Ok(m)) = (hh.trim().parse::<u64>(), mm.trim().parse::<u64>()) else { return false };
        if h >= 24 || m >= 60 { return false; }
        let sec_of_day = now_epoch % 86400;
        let target = h * 3600 + m * 60;
        let window_ok = sec_of_day >= target && sec_of_day < target + 180;
        let cooldown_ok = last_run_at == 0 || now_epoch.saturating_sub(last_run_at) >= 3600 * 20;
        return window_ok && cooldown_ok;
    }
    false
}

pub fn poll_imessage_chat_db(channel_id: &str, since_rowid: i64) -> Result<(Vec<InboundEvent>, i64), String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let db_path = PathBuf::from(home).join("Library/Messages/chat.db");
    if !db_path.is_file() {
        return Ok((Vec::new(), since_rowid));
    }
    let conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("iMessage chat.db access error (grant Full Disk Access): {e}"))?;
    let mut max_id = since_rowid;
    if max_id == 0 {
        let latest: i64 = conn
            .query_row("SELECT COALESCE(MAX(ROWID), 0) FROM message", [], |r| r.get(0))
            .unwrap_or(0);
        return Ok((Vec::new(), latest));
    }
    let mut stmt = conn
        .prepare(
            "SELECT m.ROWID, COALESCE(h.id, 'unknown'), COALESCE(m.text, '')
             FROM message m LEFT JOIN handle h ON m.handle_id = h.ROWID
             WHERE m.ROWID > ?1 AND m.is_from_me = 0 AND m.text IS NOT NULL AND m.text != ''
             ORDER BY m.ROWID ASC LIMIT 10",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([since_rowid], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (rowid, sender, text) in rows.flatten() {
        if rowid > max_id { max_id = rowid; }
        out.push(InboundEvent {
            channel_id: channel_id.into(),
            platform: "imessage".into(),
            sender,
            text,
            cursor: rowid.to_string(),
        });
    }
    Ok((out, max_id))
}

pub async fn poll_discord_messages(
    channel_id: &str,
    discord_channel: &str,
    bot_token: &str,
    after_id: &str,
) -> Result<(Vec<InboundEvent>, String), String> {
    if discord_channel.trim().is_empty() || bot_token.trim().is_empty() {
        return Ok((Vec::new(), after_id.into()));
    }
    let mut url = format!("https://discord.com/api/v10/channels/{}/messages?limit=10", discord_channel.trim());
    if !after_id.trim().is_empty() {
        url.push_str("&after=");
        url.push_str(after_id.trim());
    }
    let client = reqwest::Client::builder().timeout(Duration::from_secs(10)).build().map_err(|e| e.to_string())?;
    let res = client
        .get(&url)
        .header("Authorization", format!("Bot {}", bot_token.trim()))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("Discord poll HTTP {}", res.status().as_u16()));
    }
    let arr: Vec<Value> = res.json().await.unwrap_or_default();
    let mut next_cursor = after_id.to_string();
    let mut events = Vec::new();
    for item in arr.iter().rev() {
        let id = item["id"].as_str().unwrap_or_default();
        if !id.is_empty() { next_cursor = id.to_string(); }
        if after_id.is_empty() || item["author"]["bot"].as_bool() == Some(true) {
            continue;
        }
        let text = item["content"].as_str().unwrap_or_default().trim();
        if text.is_empty() { continue; }
        let sender = item["author"]["username"].as_str().unwrap_or("discord-user").to_string();
        events.push(InboundEvent {
            channel_id: channel_id.into(),
            platform: "discord".into(),
            sender,
            text: text.into(),
            cursor: id.into(),
        });
    }
    Ok((events, next_cursor))
}

pub async fn poll_matrix_sync(
    channel_id: &str,
    homeserver: &str,
    room_id: &str,
    access_token: &str,
    since: &str,
) -> Result<(Vec<InboundEvent>, String), String> {
    if homeserver.trim().is_empty() || access_token.trim().is_empty() {
        return Ok((Vec::new(), since.into()));
    }
    let mut url = format!("{}/_matrix/client/v3/sync?timeout=0", homeserver.trim_end_matches('/'));
    if !since.trim().is_empty() {
        url.push_str("&since=");
        url.push_str(since.trim());
    }
    let client = reqwest::Client::builder().timeout(Duration::from_secs(10)).build().map_err(|e| e.to_string())?;
    let res = client.get(&url).bearer_auth(access_token.trim()).send().await.map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("Matrix sync HTTP {}", res.status().as_u16()));
    }
    let val: Value = res.json().await.unwrap_or_default();
    let next_batch = val["next_batch"].as_str().unwrap_or(since).to_string();
    if since.is_empty() {
        return Ok((Vec::new(), next_batch));
    }
    let mut events = Vec::new();
    let room_events = val["rooms"]["join"][room_id.trim()]["timeline"]["events"].as_array();
    if let Some(arr) = room_events {
        for ev in arr {
            if ev["type"].as_str() != Some("m.room.message") { continue; }
            let body = ev["content"]["body"].as_str().unwrap_or_default().trim();
            if body.is_empty() { continue; }
            events.push(InboundEvent {
                channel_id: channel_id.into(),
                platform: "matrix".into(),
                sender: ev["sender"].as_str().unwrap_or("matrix-user").into(),
                text: body.into(),
                cursor: next_batch.clone(),
            });
        }
    }
    Ok((events, next_batch))
}
