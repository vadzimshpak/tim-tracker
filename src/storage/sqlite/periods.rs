use super::catalog::rate;
use crate::core::calendar::DaySpan;
use crate::core::storage::{StorageError, StorageResult};
use crate::model::Settings;
use crate::model::{TaskId, TaskSnapshot, WorkDay, WorkDayError, WorkTime, WorkTimeId};
use chrono::{DateTime, Local, NaiveDate, SecondsFormat, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};

pub(super) fn stamp(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

pub(super) fn parse(value: &str) -> StorageResult<DateTime<Utc>> {
    value
        .parse()
        .map_err(|_| StorageError::Database("Invalid UTC timestamp.".into()))
}

pub(super) fn decode(row: &Row<'_>) -> StorageResult<WorkTime> {
    let task = match row.get::<_, Option<i64>>("task_id")? {
        None => None,
        Some(id) => Some(TaskSnapshot {
            id: TaskId(id),
            hourly_rate: rate(row)?.ok_or(StorageError::InvalidRate)?.hourly_rate,
        }),
    };
    let mut period = WorkTime::start_at(
        WorkTimeId(row.get("id")?),
        task,
        parse(&row.get::<_, String>("started")?)?,
    );
    if let Some(end) = row.get::<_, Option<String>>("ended")? {
        period.end_at(parse(&end)?).map_err(WorkDayError::Period)?;
    }
    Ok(period)
}

pub(super) fn active(db: &Connection) -> StorageResult<Option<WorkTime>> {
    let mut stmt = db.prepare("SELECT * FROM periods WHERE ended IS NULL")?;
    stmt.query([])?.next()?.map(decode).transpose()
}

pub(super) fn zone(row: &Row<'_>) -> StorageResult<chrono_tz::Tz> {
    row.get::<_, String>("timezone")?
        .parse()
        .map_err(|_| StorageError::InvalidDay)
}

pub(super) fn day(db: &Connection, date: NaiveDate) -> StorageResult<Option<WorkDay>> {
    let mut stmt = db.prepare(
        "SELECT p.*,d.timezone,d.starts_at FROM workdays d LEFT JOIN periods p ON p.day=d.day
         WHERE d.day=? ORDER BY p.started",
    )?;
    let mut rows = stmt.query([date.to_string()])?;
    let mut result = None;
    while let Some(row) = rows.next()? {
        let start: Option<String> = row.get("starts_at")?;
        if result.is_none() {
            let mut span = DaySpan::new(date, zone(row)?).ok_or(StorageError::InvalidDay)?;
            if let Some(value) = &start {
                span.start = parse(value)?;
            }
            result = Some(WorkDay::new(span));
        }
        if row.get::<_, Option<i64>>("id")?.is_some() {
            let day = result.as_mut().ok_or(StorageError::InvalidDay)?;
            if start.is_some() {
                day.add_work_time(decode(row)?)?;
            } else {
                day.restore_legacy(decode(row)?)?;
            }
        }
    }
    Ok(result)
}

pub(super) fn start(
    db: &Connection,
    settings: Settings,
    task: Option<TaskSnapshot>,
    at: DateTime<Local>,
) -> StorageResult<WorkTimeId> {
    if active(db)?.is_some() {
        return Err(WorkDayError::AlreadyRunning.into());
    }
    let span = settings.day(at.to_utc()).ok_or(StorageError::InvalidDay)?;
    let date = span.date.to_string();
    let time = stamp(at.to_utc());
    if db.query_row(
        "SELECT EXISTS(SELECT 1 FROM periods WHERE day=? AND ended>?)",
        params![date, time],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(WorkDayError::OverlappingPeriod.into());
    }
    db.execute(
        "INSERT INTO workdays(day,timezone,starts_at) VALUES (?,?,?)
         ON CONFLICT(day) DO UPDATE SET timezone=excluded.timezone,starts_at=excluded.starts_at
         WHERE NOT EXISTS(SELECT 1 FROM periods WHERE day=excluded.day)",
        params![date, span.zone.name(), stamp(span.start)],
    )?;
    db.execute(
        "INSERT INTO periods(day,task_id,rate,currency,started,confirmed)
         VALUES (?1,?2,?3,?4,?5,?5)",
        params![
            date,
            task.map(|t| t.id.0),
            task.map(|t| t.hourly_rate.amount().to_string()),
            task.map(|t| t.hourly_rate.currency().code()),
            time
        ],
    )?;
    Ok(WorkTimeId(db.last_insert_rowid()))
}

fn end(
    db: &Connection,
    day: &mut WorkDay,
    id: WorkTimeId,
    at: DateTime<Local>,
) -> StorageResult<Option<TaskSnapshot>> {
    let task = day.end_active(at.to_utc())?;
    if day.work_times().last().is_some_and(|p| p.id == id) {
        db.execute(
            "UPDATE periods SET ended=?1, confirmed=?1 WHERE id=?2",
            params![stamp(at.to_utc()), id.0],
        )?;
    } else {
        db.execute("DELETE FROM periods WHERE id=?", [id.0])?;
    }
    Ok(task)
}

pub(super) fn update(
    db: &Connection,
    settings: Settings,
    mut id: WorkTimeId,
    date: NaiveDate,
    stop: Option<DateTime<Local>>,
) -> StorageResult<WorkTimeId> {
    let stored_day: String = db
        .query_row(
            "SELECT day FROM periods WHERE id=? AND ended IS NULL",
            [id.0],
            |r| r.get(0),
        )
        .optional()?
        .ok_or(WorkDayError::NotRunning)?;
    let mut current = stored_day
        .parse::<NaiveDate>()
        .map_err(|_| StorageError::InvalidDay)?;
    if date < current {
        return Err(StorageError::InvalidDay);
    }
    while current < date {
        let mut workday = day(db, current)?.ok_or(StorageError::InvalidDay)?;
        let at = workday.span.end.with_timezone(&Local);
        let next = settings
            .day(at.to_utc())
            .ok_or(StorageError::InvalidDay)?
            .date;
        if next <= workday.date() || next > date {
            return Err(StorageError::InvalidDay);
        }
        let task = end(db, &mut workday, id, at)?;
        if stop == Some(at) {
            return Ok(id);
        }
        id = match start(db, settings, task, at) {
            Err(StorageError::Day(WorkDayError::OverlappingPeriod)) => {
                return Err(StorageError::RolloverConflict(at.to_utc()));
            }
            result => result?,
        };
        current = next;
    }
    if let Some(at) = stop {
        let mut workday = day(db, current)?.ok_or(StorageError::InvalidDay)?;
        end(db, &mut workday, id, at)?;
    }
    Ok(id)
}

// Use only the persisted tick. The clock and even the local time zone may
// have changed since the process exited.
pub(super) fn recover(db: &mut Connection) -> StorageResult<bool> {
    let tx = db.transaction()?;
    let Some((id, date, confirmed)) = tx
        .query_row(
            "SELECT id, day, confirmed FROM periods WHERE ended IS NULL",
            [],
            |row| {
                Ok((
                    WorkTimeId(row.get(0)?),
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            },
        )
        .optional()?
    else {
        return Ok(false);
    };
    let date = date.parse().map_err(|_| StorageError::InvalidDay)?;
    let mut workday = day(&tx, date)?.ok_or(StorageError::InvalidDay)?;
    end(
        &tx,
        &mut workday,
        id,
        parse(&confirmed)?.with_timezone(&Local),
    )?;
    tx.commit()?;
    Ok(true)
}

#[test]
fn periods_keep_subsecond_precision_and_reject_overlaps() {
    let store = super::SqliteStorage::open(":memory:").unwrap();
    let db = &store.db;
    let at = crate::core::calendar::start_of_day(Local::now().date_naive()).unwrap()
        + chrono::Duration::nanoseconds(123456789);
    let id = start(db, store.settings, None, at).unwrap();
    assert_eq!(active(db).unwrap().unwrap().started_at(), at.to_utc());
    let stop = at + chrono::Duration::seconds(3);
    update(db, store.settings, id, stop.date_naive(), Some(stop)).unwrap();
    assert!(active(db).unwrap().is_none());
    assert_eq!(
        start(db, store.settings, None, at),
        Err(StorageError::Day(WorkDayError::OverlappingPeriod))
    );
}
