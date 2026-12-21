use std::collections::HashMap;

use rusqlite::{Connection, params};

use super::lineage::status_label;
use super::query::match_expressions;
use super::types::{SNIPPET_CHARS, SessionHit};

const SCAN_LIMIT: i64 = 300;
const SNIPPET_TOKENS: i64 = 32;
const ELLIPSIS: &str = "…";

const DISCOVER_QUERY: &str = "
    SELECT text.run_id, text.position, text.role,
           snippet(message_text, 0, '', '', ?2, ?3),
           runs.task, runs.done, runs.at, runs.lineage
    FROM message_text AS text
    JOIN indexed_runs AS runs ON runs.id = text.run_id
    WHERE message_text MATCH ?1
      AND NOT (runs.parent IS NOT NULL AND text.position IS NOT NULL AND text.position < runs.carried_end)
    ORDER BY bm25(message_text), runs.at DESC, runs.id DESC
    LIMIT ?4
";

pub(super) fn discover(
    connection: &Connection,
    query: &str,
    limit: usize,
) -> rusqlite::Result<Vec<SessionHit>> {
    for expression in match_expressions(query) {
        let hits = ranked_hits(connection, &expression, limit)?;
        if !hits.is_empty() {
            return attach_lineage_sizes(connection, hits);
        }
    }
    Ok(Vec::new())
}

fn ranked_hits(
    connection: &Connection,
    expression: &str,
    limit: usize,
) -> rusqlite::Result<Vec<SessionHit>> {
    let mut statement = connection.prepare(DISCOVER_QUERY)?;
    let rows = statement.query_map(
        params![expression, ELLIPSIS, SNIPPET_TOKENS, SCAN_LIMIT],
        |row| {
            let position: Option<i64> = row.get(1)?;
            let snippet: String = row.get(3)?;
            Ok(SessionHit {
                id: row.get(0)?,
                position: position.and_then(|value| usize::try_from(value).ok()),
                role: row.get(2)?,
                snippet: snippet.chars().take(SNIPPET_CHARS).collect(),
                task: row.get(4)?,
                status: status_label(row.get(5)?).to_string(),
                at: row.get::<_, i64>(6)?.try_into().unwrap_or_default(),
                lineage: row.get(7)?,
                lineage_runs: 0,
            })
        },
    )?;
    let mut seen_lineages = Vec::new();
    let mut hits = Vec::new();
    for hit in rows {
        let hit = hit?;
        if seen_lineages.contains(&hit.lineage) {
            continue;
        }
        seen_lineages.push(hit.lineage.clone());
        hits.push(hit);
        if hits.len() >= limit {
            break;
        }
    }
    Ok(hits)
}

fn attach_lineage_sizes(
    connection: &Connection,
    hits: Vec<SessionHit>,
) -> rusqlite::Result<Vec<SessionHit>> {
    let sizes = lineage_sizes(connection)?;
    Ok(hits
        .into_iter()
        .map(|hit| SessionHit {
            lineage_runs: sizes.get(&hit.lineage).copied().unwrap_or(1),
            ..hit
        })
        .collect())
}

pub(super) fn lineage_sizes(connection: &Connection) -> rusqlite::Result<HashMap<String, usize>> {
    let mut statement =
        connection.prepare("SELECT lineage, COUNT(*) FROM indexed_runs GROUP BY lineage")?;
    let rows = statement.query_map([], |row| {
        let count: i64 = row.get(1)?;
        Ok((row.get(0)?, usize::try_from(count).unwrap_or_default()))
    })?;
    rows.collect()
}
