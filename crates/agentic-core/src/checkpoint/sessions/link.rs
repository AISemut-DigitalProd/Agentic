use std::collections::HashMap;

use rusqlite::{OptionalExtension, Transaction, params};

const PARENT_QUERY: &str = "
    SELECT digests.run_id FROM message_digests AS digests
    JOIN indexed_runs AS runs ON runs.id = digests.run_id
    WHERE digests.digest = ?1 AND (runs.at, runs.id) < (?2, ?3)
    ORDER BY runs.at DESC, runs.id DESC
    LIMIT 1
";

struct LinkCandidate {
    id: String,
    at: i64,
    anchor: Option<String>,
}

pub(super) fn relink_lineages(transaction: &Transaction) -> rusqlite::Result<()> {
    let mut lineages: HashMap<String, String> = HashMap::new();
    for candidate in candidates(transaction)? {
        let parent = find_parent(transaction, &candidate)?;
        let lineage = parent
            .as_ref()
            .and_then(|parent| lineages.get(parent).cloned())
            .unwrap_or_else(|| candidate.id.clone());
        transaction.execute(
            "UPDATE indexed_runs SET parent = ?1, lineage = ?2 WHERE id = ?3",
            params![parent, lineage, candidate.id],
        )?;
        lineages.insert(candidate.id, lineage);
    }
    Ok(())
}

fn candidates(transaction: &Transaction) -> rusqlite::Result<Vec<LinkCandidate>> {
    let mut statement =
        transaction.prepare("SELECT id, at, anchor FROM indexed_runs ORDER BY at, id")?;
    let rows = statement.query_map([], |row| {
        Ok(LinkCandidate {
            id: row.get(0)?,
            at: row.get(1)?,
            anchor: row.get(2)?,
        })
    })?;
    rows.collect()
}

fn find_parent(
    transaction: &Transaction,
    candidate: &LinkCandidate,
) -> rusqlite::Result<Option<String>> {
    let Some(anchor) = &candidate.anchor else {
        return Ok(None);
    };
    transaction
        .query_row(
            PARENT_QUERY,
            params![anchor, candidate.at, candidate.id],
            |row| row.get(0),
        )
        .optional()
}
