mod backend;
mod catalog;
mod path;
mod periods;
mod query;
#[cfg(test)]
mod tests;
use crate::core::storage::{StorageError, StorageResult};
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

pub struct SqliteStorage {
    db: Connection,
    pub(crate) recovered_timer: bool,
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
        migrate(&mut db)?;
        let recovered_timer = periods::recover(&mut db)?;
        Ok(Self {
            db,
            recovered_timer,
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

fn migrate(db: &mut Connection) -> StorageResult<()> {
    const MIGRATIONS: &[&str] = &[include_str!("sqlite/001_initial.sql")];
    let tx = db.transaction()?;
    let version: u32 = tx.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let version = version as usize;
    if version > MIGRATIONS.len() {
        return Err(StorageError::Database(
            "Database requires a newer version of TiM.".into(),
        ));
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version) {
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", index as i64 + 1)?;
    }
    tx.commit()?;
    Ok(())
}

#[test]
fn migrations_preserve_existing_rows_and_reject_newer_versions() {
    let mut store = SqliteStorage::open(":memory:").unwrap();
    let db = &mut store.db;
    db.execute(
        "INSERT INTO workspaces(title,rate,currency) VALUES ('Test','20','USD')",
        [],
    )
    .unwrap();
    migrate(db).unwrap();
    assert_eq!(
        db.query_row("SELECT title FROM workspaces", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "Test"
    );
    db.pragma_update(None, "user_version", 999).unwrap();
    assert!(migrate(db).is_err());
}
