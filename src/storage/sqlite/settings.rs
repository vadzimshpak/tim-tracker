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
            previous_day: load_previous_day(&tx)?,
            currency_display: super::exchange::load_display(&tx)?,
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

fn load_previous_day(db: &Connection) -> StorageResult<Option<crate::core::calendar::DaySpan>> {
    let get = |key: &str| {
        db.query_row("SELECT value FROM settings WHERE key=?", [key], |r| {
            r.get::<_, String>(0)
        })
    };
    let Some(date) = get("previous_day").optional()? else {
        return Ok(None);
    };
    let zone = get("previous_zone")?
        .parse()
        .map_err(|_| StorageError::InvalidDay)?;
    let mut day = crate::core::calendar::DaySpan::new(
        date.parse().map_err(|_| StorageError::InvalidDay)?,
        zone,
    )
    .ok_or(StorageError::InvalidDay)?;
    day.start = super::periods::parse(&get("previous_start")?)?;
    day.end = super::periods::parse(&get("previous_end")?)?;
    if day.start >= day.end {
        return Err(StorageError::InvalidDay);
    }
    Ok(Some(day))
}

pub(super) fn save(db: &mut Connection, settings: Settings) -> StorageResult<()> {
    let tx = db.transaction()?;
    tx.execute(
        "UPDATE settings SET value=? WHERE key='timezone'",
        [settings.timezone.name()],
    )?;
    tx.execute("DELETE FROM settings WHERE key IN ('previous_day','previous_zone','previous_start','previous_end')",[])?;
    if let Some(day) = settings.previous_day {
        for (key, value) in [
            ("previous_zone", day.zone.name().to_owned()),
            ("previous_day", day.date.to_string()),
            ("previous_start", super::periods::stamp(day.start)),
            ("previous_end", super::periods::stamp(day.end)),
        ] {
            tx.execute(
                "INSERT INTO settings(key,value) VALUES (?,?)",
                [key, &value],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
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
