use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

pub const INDEX_FILE: &str = "session-index.sqlite3";
const SCHEMA_VERSION: i64 = 1;
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
const PRIVATE_FILE_MODE: u32 = 0o600;

const DROP_TABLES: &str = "
    DROP TABLE IF EXISTS indexed_runs;
    DROP TABLE IF EXISTS message_digests;
    DROP TABLE IF EXISTS message_text;
";

const CREATE_TABLES: &str = "
    CREATE TABLE IF NOT EXISTS indexed_runs (
        id TEXT PRIMARY KEY,
        modified INTEGER NOT NULL,
        size INTEGER NOT NULL,
        task TEXT NOT NULL,
        done INTEGER NOT NULL,
        at INTEGER NOT NULL,
        carried_end INTEGER NOT NULL,
        anchor TEXT,
        parent TEXT,
        lineage TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS indexed_runs_lineage ON indexed_runs (lineage);
    CREATE TABLE IF NOT EXISTS message_digests (
        run_id TEXT NOT NULL,
        position INTEGER NOT NULL,
        digest TEXT NOT NULL
    );
    CREATE INDEX IF NOT EXISTS message_digests_digest ON message_digests (digest);
    CREATE INDEX IF NOT EXISTS message_digests_run ON message_digests (run_id);
    CREATE VIRTUAL TABLE IF NOT EXISTS message_text USING fts5 (
        body,
        run_id UNINDEXED,
        position UNINDEXED,
        role UNINDEXED,
        tokenize = 'unicode61 remove_diacritics 2'
    );
";

pub(super) fn open_index(runs_dir: &Path) -> io::Result<Connection> {
    let path = runs_dir.join(INDEX_FILE);
    let connection = Connection::open(&path).map_err(io::Error::other)?;
    fs::set_permissions(&path, Permissions::from_mode(PRIVATE_FILE_MODE))?;
    connection
        .busy_timeout(BUSY_TIMEOUT)
        .map_err(io::Error::other)?;
    ensure_schema(&connection).map_err(io::Error::other)?;
    Ok(connection)
}

fn ensure_schema(connection: &Connection) -> rusqlite::Result<()> {
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version != SCHEMA_VERSION {
        connection.execute_batch(DROP_TABLES)?;
    }
    connection.execute_batch(CREATE_TABLES)?;
    connection.pragma_update(None, "user_version", SCHEMA_VERSION)
}
