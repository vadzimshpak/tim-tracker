use crate::core::storage::{StorageError, StorageResult};
use rusqlite::Connection;

// The one-based position is the persisted user_version. Append new migrations in order.
const MIGRATIONS: &[&str] = &[include_str!("migrations/001_initial.sql")];

pub(super) fn apply(db: &mut Connection) -> StorageResult<()> {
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
    let db = &mut Connection::open_in_memory().unwrap();
    apply(db).unwrap();
    db.execute(
        "INSERT INTO workspaces(title,rate,currency) VALUES ('Test','20','USD')",
        [],
    )
    .unwrap();
    apply(db).unwrap();
    assert_eq!(
        db.query_row("SELECT title FROM workspaces", [], |r| r
            .get::<_, String>(0))
            .unwrap(),
        "Test"
    );
    db.pragma_update(None, "user_version", 999).unwrap();
    assert!(apply(db).is_err());
}

#[test]
fn failed_migration_rolls_back_schema_and_version() {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute("CREATE TABLE projects(id INTEGER PRIMARY KEY)", [])
        .unwrap();
    assert!(apply(&mut db).is_err());
    let version: i64 = db
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 0);
    let workspaces: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE name='workspaces'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(workspaces, 0);
}
