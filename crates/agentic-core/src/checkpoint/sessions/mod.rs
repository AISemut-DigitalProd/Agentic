mod browse;
mod discover;
mod lineage;
mod link;
mod query;
mod read;
mod schema;
mod sync;
mod types;

use std::io;

use rusqlite::Connection;

pub use read::DEFAULT_SCROLL_WINDOW;
pub use schema::INDEX_FILE;
pub use types::{SNIPPET_CHARS, SessionHit, SessionMessage, SessionSummary, SessionView};

use super::store::RunStore;

impl RunStore {
    pub fn search(&self, query: &str, limit: usize) -> io::Result<Vec<SessionHit>> {
        if query::match_expressions(query).is_empty() {
            return Ok(Vec::new());
        }
        self.with_index(|connection| discover::discover(connection, query, limit))
    }

    pub fn browse_sessions(&self, limit: usize) -> io::Result<Vec<SessionSummary>> {
        self.with_index(|connection| browse::browse(connection, limit))
    }

    pub fn read_session(&self, id: &str) -> Option<SessionView> {
        read::read_view(self.dir(), id)
    }

    pub fn scroll_session(&self, id: &str, around: usize, window: usize) -> Option<SessionView> {
        read::scroll_view(self.dir(), id, around, window)
    }

    fn with_index<T: Default>(
        &self,
        query: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> io::Result<T> {
        if !self.dir().is_dir() {
            return Ok(T::default());
        }
        let mut connection = schema::open_index(self.dir())?;
        sync::sync_index(&mut connection, self.dir()).map_err(io::Error::other)?;
        query(&connection).map_err(io::Error::other)
    }
}
