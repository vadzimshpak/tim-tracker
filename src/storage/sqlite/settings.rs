use crate::core::storage::{StorageError, StorageResult};
use crate::model::Settings;
use rusqlite::{Connection, OptionalExtension};

pub(super) fn load(db: &mut Connection) -> StorageResult<Settings> {
    let tx = db.transaction()?;
    let name: Option<String> = tx
        .query_row(
            "SELECT value FROM settings WHERE key='timezone'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let settings = if let Some(name) = name {
        Settings {
            timezone: name
                .parse()
                .map_err(|_| StorageError::Database(format!("Unknown saved timezone: {name}")))?,
        }
    } else {
        let settings = Settings::default();
        tx.execute(
            "INSERT INTO settings(key,value) VALUES ('timezone',?)",
            [settings.timezone.name()],
        )?;
        settings
    };
    tx.execute(
        "UPDATE workdays SET timezone=? WHERE timezone IS NULL",
        [settings.timezone.name()],
    )?;
    tx.commit()?;
    Ok(settings)
}

#[test]
fn saved_zone_wins_over_detection_and_is_assigned_to_legacy_days() {
    let mut db = Connection::open_in_memory().unwrap();
    super::migrations::apply(&mut db).unwrap();
    let first = load(&mut db).unwrap();
    assert_eq!(first, load(&mut db).unwrap());
    db.execute_batch(
        "UPDATE settings SET value='Asia/Tokyo' WHERE key='timezone';
        INSERT INTO workdays(day) VALUES ('2026-01-01');",
    )
    .unwrap();
    assert_eq!(load(&mut db).unwrap().timezone, chrono_tz::Asia::Tokyo);
    let name: String = db
        .query_row("SELECT timezone FROM workdays", [], |row| row.get(0))
        .unwrap();
    assert_eq!(name, "Asia/Tokyo");
}
