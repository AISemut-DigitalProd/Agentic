use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use rusqlite::{Connection, Transaction, TransactionBehavior, params};

use super::lineage::{
    anchor_digest, is_conversation, message_digest, message_role, message_text, task_position,
};
use super::link::relink_lineages;
use crate::checkpoint::run_checkpoint::RunCheckpoint;
use crate::checkpoint::store::{RunStore, is_run_file};

const TASK_ROLE: &str = "task";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    modified: i64,
    size: i64,
}

pub(super) fn sync_index(connection: &mut Connection, runs_dir: &Path) -> rusqlite::Result<()> {
    let on_disk = run_files(runs_dir);
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let indexed = indexed_stamps(&transaction)?;
    let mut changed = false;
    for id in indexed.keys().filter(|id| !on_disk.contains_key(*id)) {
        remove_run(&transaction, id)?;
        changed = true;
    }
    for (id, (path, stamp)) in &on_disk {
        if indexed.get(id) == Some(stamp) {
            continue;
        }
        remove_run(&transaction, id)?;
        if let Some(run) = RunStore::load(path) {
            insert_run(&transaction, id, *stamp, &run)?;
        }
        changed = true;
    }
    if changed {
        relink_lineages(&transaction)?;
    }
    transaction.commit()
}

fn run_id(path: &Path) -> Option<String> {
    path.file_stem()?.to_str().map(str::to_string)
}

fn run_files(runs_dir: &Path) -> HashMap<String, (PathBuf, Stamp)> {
    let Ok(entries) = fs::read_dir(runs_dir) else {
        return HashMap::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_run_file(path))
        .filter_map(|path| {
            let stamp = file_stamp(&path)?;
            Some((run_id(&path)?, (path, stamp)))
        })
        .collect()
}

fn file_stamp(path: &Path) -> Option<Stamp> {
    let metadata = fs::metadata(path).ok()?;
    let modified = metadata.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(Stamp {
        modified: i64::try_from(modified.as_nanos()).ok()?,
        size: i64::try_from(metadata.len()).ok()?,
    })
}

fn indexed_stamps(transaction: &Transaction) -> rusqlite::Result<HashMap<String, Stamp>> {
    let mut statement = transaction.prepare("SELECT id, modified, size FROM indexed_runs")?;
    let rows = statement.query_map([], |row| {
        let stamp = Stamp {
            modified: row.get(1)?,
            size: row.get(2)?,
        };
        Ok((row.get(0)?, stamp))
    })?;
    rows.collect()
}

fn remove_run(transaction: &Transaction, id: &str) -> rusqlite::Result<()> {
    transaction.execute("DELETE FROM indexed_runs WHERE id = ?1", [id])?;
    transaction.execute("DELETE FROM message_digests WHERE run_id = ?1", [id])?;
    transaction.execute("DELETE FROM message_text WHERE run_id = ?1", [id])?;
    Ok(())
}

fn insert_run(
    transaction: &Transaction,
    id: &str,
    stamp: Stamp,
    run: &RunCheckpoint,
) -> rusqlite::Result<()> {
    let carried_end = task_position(run).unwrap_or_default();
    transaction.execute(
        "INSERT INTO indexed_runs (id, modified, size, task, done, at, carried_end, anchor, parent, lineage)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL, ?1)",
        params![
            id,
            stamp.modified,
            stamp.size,
            run.task,
            run.done,
            i64::try_from(run.at).unwrap_or(i64::MAX),
            i64::try_from(carried_end).unwrap_or(i64::MAX),
            anchor_digest(run, carried_end),
        ],
    )?;
    insert_text(transaction, id, None, TASK_ROLE, &run.task)?;
    for (position, message) in run.messages.iter().enumerate() {
        if !is_conversation(message) {
            continue;
        }
        let position = i64::try_from(position).unwrap_or(i64::MAX);
        transaction.execute(
            "INSERT INTO message_digests (run_id, position, digest) VALUES (?1, ?2, ?3)",
            params![id, position, message_digest(message)],
        )?;
        insert_text(
            transaction,
            id,
            Some(position),
            message_role(message),
            &message_text(message),
        )?;
    }
    Ok(())
}

fn insert_text(
    transaction: &Transaction,
    id: &str,
    position: Option<i64>,
    role: &str,
    body: &str,
) -> rusqlite::Result<()> {
    if body.trim().is_empty() {
        return Ok(());
    }
    transaction.execute(
        "INSERT INTO message_text (body, run_id, position, role) VALUES (?1, ?2, ?3, ?4)",
        params![body, id, position, role],
    )?;
    Ok(())
}
