use crate::core::storage::{StorageError, StorageResult};
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

pub struct SqliteStorage {
    db: Connection,
}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error.to_string())
    }
}

impl SqliteStorage {
    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(2))?;
        db.pragma_update(None, "foreign_keys", true)?;
        // Only one process may own the timer and recover unfinished work.
        db.execute_batch("PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE; COMMIT;")?;
        Ok(Self { db })
    }
}

#[test]
fn connections_enforce_foreign_keys() {
    let store = SqliteStorage::open(":memory:").unwrap();
    let enabled: bool = store
        .db
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .unwrap();
    assert!(enabled);
}
