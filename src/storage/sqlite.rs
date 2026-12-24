use crate::core::exchange::ExchangeRates;
use std::sync::Arc;
mod backend;
mod catalog;
mod exchange;
mod migrations;
mod path;
mod periods;
mod query;
mod settings;
#[cfg(test)]
mod tests;
use crate::core::storage::{StorageError, StorageResult};
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

pub struct SqliteStorage {
    db: Connection,
    pub(crate) recovered_timer: bool,
    settings: crate::model::Settings,
    rates: Option<Arc<ExchangeRates>>,
}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error.to_string())
    }
}

impl SqliteStorage {
    pub(crate) fn open_default() -> Result<Self, String> {
        let path = path::database_path()?;
        Self::open(&path).map_err(|error| format!("Cannot open {}: {error}", path.display()))
    }

    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(2))?;
        db.pragma_update(None, "foreign_keys", true)?;
        // Only one process may own the timer and recover unfinished work.
        db.execute_batch("PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE; COMMIT;")?;
        migrations::apply(&mut db)?;
        let settings = settings::load(&mut db)?;
        let recovered_timer = periods::recover(&mut db)?;
        let rates = exchange::load(&db)?.map(Arc::new);
        Ok(Self {
            rates,
            db,
            recovered_timer,
            settings,
        })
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
