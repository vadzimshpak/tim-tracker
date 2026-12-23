use crate::core::storage::{StorageError, StorageResult};
use rusqlite::Connection;

// The one-based position is the persisted user_version. Append new migrations in order.
const MIGRATIONS: &[&str] = &[
    include_str!("migrations/001_initial.sql"),
    include_str!("migrations/002_timezone.sql"),
    include_str!("migrations/003_task_completion.sql"),
];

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

#[test]
fn timezone_upgrade_keeps_legacy_days_and_periods() {
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch(MIGRATIONS[0]).unwrap();
    db.execute_batch("PRAGMA user_version=1;
        INSERT INTO workdays(day) VALUES('2026-02-01');
        INSERT INTO periods(day,started,confirmed) VALUES('2026-02-01','2026-02-01T10:00:00Z','2026-02-01T10:15:00Z');").unwrap();
    apply(&mut db).unwrap();
    let row: (String, Option<String>, String) = db
        .query_row(
            "SELECT day,timezone,confirmed FROM workdays JOIN periods USING(day)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        row,
        ("2026-02-01".into(), None, "2026-02-01T10:15:00Z".into())
    );
}

#[test]
fn task_upgrade_preserves_undated_archive_and_active_tasks() {
    use crate::model::{TaskId, TaskStatus};
    let mut db = Connection::open_in_memory().unwrap();
    for sql in &MIGRATIONS[..2] {
        db.execute_batch(sql).unwrap();
    }
    db.execute_batch(
        "PRAGMA user_version=2;
        INSERT INTO workspaces(title,rate,currency) VALUES ('Work','20','USD');
        INSERT INTO projects(workspace_id,title) VALUES (1,'Project');
        INSERT INTO tasks(project_id,title,completed) VALUES (1,'Open',0),(1,'Done',1);",
    )
    .unwrap();
    apply(&mut db).unwrap();
    let status = |id| {
        super::catalog::task_by_id(&db, TaskId(id))
            .unwrap()
            .unwrap()
            .status
    };
    assert_eq!(status(1), TaskStatus::Active);
    assert_eq!(status(2), TaskStatus::LegacyCompleted);
    let filter = crate::core::storage::WorkTimeFilter::day(
        chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
    );
    assert!(
        super::query::completed_tasks_by_day(&db, filter)
            .unwrap()
            .is_empty()
    );
    assert!(
        db.execute("UPDATE tasks SET completed_day='2026-01-01' WHERE id=2", [])
            .is_err()
    );
}
