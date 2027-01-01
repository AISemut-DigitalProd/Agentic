use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FtsHit {
    pub id: i64,
    pub kind: String,
    pub profile: String,
    pub title: String,
    pub content: String,
    pub tags: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateDbStats {
    pub path: String,
    pub memories: i64,
    pub messages: i64,
    pub sessions: i64,
}

pub struct StateDb {
    conn: Connection,
    path: String,
}

impl StateDb {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("state.db dir error: {e}"))?;
        }
        let conn = Connection::open(path).map_err(|e| format!("state.db open error: {e}"))?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS entries (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               kind TEXT NOT NULL,
               profile TEXT NOT NULL,
               title TEXT NOT NULL,
               content TEXT NOT NULL,
               tags TEXT NOT NULL DEFAULT '',
               created_at INTEGER NOT NULL
             );
             CREATE VIRTUAL TABLE IF NOT EXISTS entries_fts USING fts5(
               title, content, tags, profile, kind,
               content='entries', content_rowid='id'
             );
             CREATE TRIGGER IF NOT EXISTS entries_ai AFTER INSERT ON entries BEGIN
               INSERT INTO entries_fts(rowid, title, content, tags, profile, kind)
               VALUES (new.id, new.title, new.content, new.tags, new.profile, new.kind);
             END;
             CREATE TRIGGER IF NOT EXISTS entries_ad AFTER DELETE ON entries BEGIN
               INSERT INTO entries_fts(entries_fts, rowid, title, content, tags, profile, kind)
               VALUES ('delete', old.id, old.title, old.content, old.tags, old.profile, old.kind);
             END;",
        )
        .map_err(|e| format!("state.db schema error: {e}"))?;
        Ok(Self { conn, path: path.to_string_lossy().into_owned() })
    }

    pub fn insert(&self, kind: &str, profile: &str, title: &str, content: &str, tags: &str) -> Result<i64, String> {
        let now = now_ts();
        self.conn
            .execute(
                "INSERT INTO entries(kind, profile, title, content, tags, created_at) VALUES(?1,?2,?3,?4,?5,?6)",
                params![kind, profile, title, content, tags, now],
            )
            .map_err(|e| format!("state.db insert error: {e}"))?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn search(&self, query: &str, profile: Option<&str>, limit: usize) -> Result<Vec<FtsHit>, String> {
        let q = sanitize_fts_query(query);
        if q.is_empty() {
            return self.recent(profile, limit);
        }
        let lim = limit.clamp(1, 100) as i64;
        let sql = if profile.is_some() {
            "SELECT e.id, e.kind, e.profile, e.title, e.content, e.tags, e.created_at
             FROM entries_fts f JOIN entries e ON e.id = f.rowid
             WHERE entries_fts MATCH ?1 AND e.profile = ?2
             ORDER BY bm25(entries_fts), e.created_at DESC LIMIT ?3"
        } else {
            "SELECT e.id, e.kind, e.profile, e.title, e.content, e.tags, e.created_at
             FROM entries_fts f JOIN entries e ON e.id = f.rowid
             WHERE entries_fts MATCH ?1
             ORDER BY bm25(entries_fts), e.created_at DESC LIMIT ?2"
        };
        let mut stmt = self.conn.prepare(sql).map_err(|e| format!("fts prepare: {e}"))?;
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok(FtsHit {
                id: r.get(0)?, kind: r.get(1)?, profile: r.get(2)?,
                title: r.get(3)?, content: r.get(4)?, tags: r.get(5)?, created_at: r.get(6)?,
            })
        };
        let rows = if let Some(p) = profile {
            stmt.query_map(params![q, p, lim], map_row)
        } else {
            stmt.query_map(params![q, lim], map_row)
        }
        .map_err(|e| format!("fts query: {e}"))?;
        Ok(rows.flatten().collect())
    }

    pub fn recent(&self, profile: Option<&str>, limit: usize) -> Result<Vec<FtsHit>, String> {
        let lim = limit.clamp(1, 100) as i64;
        let sql = if profile.is_some() {
            "SELECT id, kind, profile, title, content, tags, created_at FROM entries WHERE profile = ?1 ORDER BY created_at DESC, id DESC LIMIT ?2"
        } else {
            "SELECT id, kind, profile, title, content, tags, created_at FROM entries ORDER BY created_at DESC, id DESC LIMIT ?1"
        };
        let mut stmt = self.conn.prepare(sql).map_err(|e| e.to_string())?;
        let map_row = |r: &rusqlite::Row<'_>| {
            Ok(FtsHit {
                id: r.get(0)?, kind: r.get(1)?, profile: r.get(2)?,
                title: r.get(3)?, content: r.get(4)?, tags: r.get(5)?, created_at: r.get(6)?,
            })
        };
        let rows = if let Some(p) = profile {
            stmt.query_map(params![p, lim], map_row)
        } else {
            stmt.query_map(params![lim], map_row)
        }
        .map_err(|e| e.to_string())?;
        Ok(rows.flatten().collect())
    }

    pub fn stats(&self) -> StateDbStats {
        let count = |kind: &str| -> i64 {
            self.conn
                .query_row("SELECT COUNT(*) FROM entries WHERE kind = ?1", params![kind], |r| r.get(0))
                .unwrap_or(0)
        };
        StateDbStats {
            path: self.path.clone(),
            memories: count("memory"),
            messages: count("message"),
            sessions: count("session"),
        }
    }
}

fn sanitize_fts_query(raw: &str) -> String {
    raw.split_whitespace()
        .map(|tok| tok.chars().filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect::<String>())
        .filter(|s| !s.is_empty())
        .map(|s| format!("\"{s}\"*"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn now_ts() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}
