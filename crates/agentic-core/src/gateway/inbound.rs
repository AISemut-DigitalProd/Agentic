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

/// Evaluate daily times in the supplied local offset. Catch up once within
/// one hour, including across midnight. Intervals never replay missed ticks.
pub fn next_routine_at(expr: &str, last: u64, now: u64, offset: i64) -> Option<u64> {
    let expr = expr.trim().to_ascii_lowercase();
    if let Some(interval) = expr.strip_prefix("every:") {
        let factor = match interval.as_bytes().last()? {
            b's' => 1,
            b'm' => 60,
            b'h' => 3600,
            _ => return None,
        };
        let secs = interval[..interval.len() - 1]
            .parse::<u64>()
            .ok()?
            .checked_mul(factor)?;
        if secs < 30 {
            return None;
        }
        return Some(last.checked_add(secs)?.max(now));
    }
    let (hh, mm) = expr.strip_prefix("daily:")?.split_once(':')?;
    if hh.len() != 2 || mm.len() != 2 || !hh.bytes().chain(mm.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (h, m) = (hh.parse::<i128>().ok()?, mm.parse::<i128>().ok()?);
    if h >= 24 || m >= 60 {
        return None;
    }
    let now = i128::from(now);
    let local = now + i128::from(offset);
    let elapsed = (local - h * 3600 - m * 60).rem_euclid(86400);
    let slot = now - elapsed;
    if elapsed < 3600 && (last == 0 || i128::from(last) < slot) {
        return u64::try_from(now).ok();
    }
    u64::try_from(slot + 86400).ok()
}

pub fn is_routine_due(expr: &str, last: u64, now: u64) -> bool {
    next_routine_at(expr, last, now, 0) == Some(now)
}

pub fn poll_imessage_chat_db(
    channel_id: &str,
    target: &str,
    since_rowid: i64,
) -> Result<(Vec<InboundEvent>, i64), String> {
    if target.trim().is_empty() {
        return Err("iMessage requires a direct recipient.".into());
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let db_path = PathBuf::from(home).join("Library/Messages/chat.db");
    if !db_path.is_file() {
        return Ok((Vec::new(), since_rowid));
    }
    let conn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("iMessage chat.db access error (grant Full Disk Access): {e}"))?;
    poll_imessage_conn(&conn, channel_id, target, since_rowid)
}

fn poll_imessage_conn(
    conn: &Connection,
    channel_id: &str,
    target: &str,
    since_rowid: i64,
) -> Result<(Vec<InboundEvent>, i64), String> {
    let mut max_id = since_rowid;
    if max_id == 0 {
        let latest: i64 = conn
            .query_row("SELECT COALESCE(MAX(ROWID), 0) FROM message", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        return Ok((Vec::new(), latest));
    }
    let mut stmt = conn
        .prepare(
            "SELECT m.ROWID, COALESCE(h.id, 'unknown'), COALESCE(m.text, '')
             FROM message m JOIN handle h ON m.handle_id = h.ROWID
             JOIN chat_message_join j ON j.message_id = m.ROWID
             JOIN chat c ON c.ROWID = j.chat_id
             WHERE c.chat_identifier = ?2 AND h.id = ?2 AND c.service_name = 'iMessage'
             AND m.ROWID > ?1 AND m.is_from_me = 0 AND m.text IS NOT NULL AND m.text != ''
             ORDER BY m.ROWID ASC LIMIT 10",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params![since_rowid, target.trim()], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (rowid, sender, text) in rows.flatten() {
        if rowid > max_id {
            max_id = rowid;
        }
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
    let mut url = format!(
        "https://discord.com/api/v10/channels/{}/messages?limit=10",
        discord_channel.trim()
    );
    if !after_id.trim().is_empty() {
        url.push_str("&after=");
        url.push_str(after_id.trim());
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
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
        if !id.is_empty() {
            next_cursor = id.to_string();
        }
        if after_id.is_empty() || item["author"]["bot"].as_bool() == Some(true) {
            continue;
        }
        let text = item["content"].as_str().unwrap_or_default().trim();
        if text.is_empty() {
            continue;
        }
        let sender = item["author"]["username"]
            .as_str()
            .unwrap_or("discord-user")
            .to_string();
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
    let mut url = format!(
        "{}/_matrix/client/v3/sync?timeout=0",
        homeserver.trim_end_matches('/')
    );
    if !since.trim().is_empty() {
        url.push_str("&since=");
        url.push_str(since.trim());
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let res = client
        .get(&url)
        .bearer_auth(access_token.trim())
        .send()
        .await
        .map_err(|e| e.to_string())?;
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
            if ev["type"].as_str() != Some("m.room.message") {
                continue;
            }
            let body = ev["content"]["body"].as_str().unwrap_or_default().trim();
            if body.is_empty() {
                continue;
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_daily_and_missed_slots() {
        let now = 86400 + 1800;
        let daily = |last, t| next_routine_at("daily:07:30", last, t, 7 * 3600);
        assert_eq!(daily(0, now - 1), Some(now));
        assert_eq!(daily(0, now), Some(now));
        assert_eq!(daily(0, now + 600), Some(now + 600));
        assert_eq!(daily(now, now + 600), Some(now + 86400));
        assert_eq!(daily(0, now + 3600), Some(now + 86400));
        assert_eq!(next_routine_at("daily:23:59", 0, 86460, 0), Some(86460));
        for bad in [
            "daily:24:10",
            "daily:02:60",
            "every:0m",
            "every:1s",
            "every:18446744073709551615h",
        ] {
            assert_eq!(next_routine_at(bad, 0, now, 0), None);
        }
    }
    #[test]
    fn only_configured_direct_imessages_are_returned() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("
            CREATE TABLE message(handle_id INTEGER, is_from_me INTEGER, text TEXT);
            CREATE TABLE handle(id TEXT);
            CREATE TABLE chat(chat_identifier TEXT, service_name TEXT);
            CREATE TABLE chat_message_join(chat_id INTEGER, message_id INTEGER);
            INSERT INTO handle VALUES ('a'),('b');
            INSERT INTO chat VALUES ('a','iMessage'),('b','iMessage'),('group','iMessage'),('a','SMS');
            INSERT INTO message VALUES (1,0,'old'),(1,0,'hello'),(2,0,'other'),(1,0,'group'),(1,1,'self'),(1,0,'sms'),(2,0,'wrong sender');
            INSERT INTO chat_message_join VALUES(1,1),(1,2),(2,3),(3,4),(1,5),(4,6),(1,7);
        ").unwrap();
        let read = |id| poll_imessage_conn(&db, "direct", "a", id).unwrap();
        assert_eq!(read(0).1, 7);
        let (events, next) = read(1);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].text, "hello");
        assert_eq!(events[0].sender, "a");
        assert!(read(next).0.is_empty());
    }
}
