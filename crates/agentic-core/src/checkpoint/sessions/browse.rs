use rusqlite::{Connection, params};

use super::discover::lineage_sizes;
use super::lineage::status_label;
use super::types::SessionSummary;

const BROWSE_QUERY: &str = "
    SELECT latest.id, latest.task, latest.done, latest.at, latest.lineage
    FROM indexed_runs AS latest
    WHERE NOT EXISTS (
        SELECT 1 FROM indexed_runs AS newer
        WHERE newer.lineage = latest.lineage AND (newer.at, newer.id) > (latest.at, latest.id)
    )
    ORDER BY latest.at DESC, latest.id DESC
    LIMIT ?1
";

pub(super) fn browse(
    connection: &Connection,
    limit: usize,
) -> rusqlite::Result<Vec<SessionSummary>> {
    let sizes = lineage_sizes(connection)?;
    let mut statement = connection.prepare(BROWSE_QUERY)?;
    let rows = statement.query_map(params![i64::try_from(limit).unwrap_or(i64::MAX)], |row| {
        let lineage: String = row.get(4)?;
        Ok(SessionSummary {
            id: row.get(0)?,
            task: row.get(1)?,
            status: status_label(row.get(2)?).to_string(),
            at: row.get::<_, i64>(3)?.try_into().unwrap_or_default(),
            lineage_runs: sizes.get(&lineage).copied().unwrap_or(1),
            lineage,
        })
    })?;
    rows.collect()
}
