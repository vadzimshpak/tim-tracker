use super::periods;
use crate::core::storage::{
    StorageError, StorageResult, WorkTimeFilter, WorkTimeRecord, WorkTimeScope,
};
use chrono::NaiveDate;
use rusqlite::{Connection, params};
use std::collections::BTreeMap;

fn working_day(value: String) -> StorageResult<NaiveDate> {
    value.parse().map_err(|_| StorageError::InvalidDay)
}

pub(super) fn activity_days(
    db: &Connection,
    from: NaiveDate,
    to: NaiveDate,
) -> StorageResult<std::collections::BTreeSet<NaiveDate>> {
    if from > to {
        return Err(StorageError::InvalidDateRange);
    }
    let mut statement = db.prepare_cached(
        "SELECT day FROM periods WHERE day BETWEEN ?1 AND ?2
         UNION
         SELECT completed_day FROM tasks WHERE completed_day BETWEEN ?1 AND ?2",
    )?;
    let mut rows = statement.query([from.to_string(), to.to_string()])?;
    let mut days = std::collections::BTreeSet::new();
    while let Some(row) = rows.next()? {
        days.insert(working_day(row.get(0)?)?);
    }
    Ok(days)
}

pub(super) fn completed_tasks_by_day(
    db: &Connection,
    filter: WorkTimeFilter,
) -> StorageResult<BTreeMap<NaiveDate, u32>> {
    filter.validate()?;
    let (condition, id) = match filter.scope {
        WorkTimeScope::All => ("1", None),
        WorkTimeScope::Workspace(id) => (
            "project_id IN (SELECT id FROM projects WHERE workspace_id=?3)",
            Some(id.0),
        ),
        WorkTimeScope::Project(id) => ("project_id=?3", Some(id.0)),
        WorkTimeScope::Task(id) => ("id=?3", Some(id.0)),
        WorkTimeScope::Unassigned => return Ok(BTreeMap::new()),
    };
    let sql = format!(
        "SELECT completed_day, COUNT(*) FROM tasks
        WHERE completed_day BETWEEN ?1 AND ?2 AND {condition}
        GROUP BY completed_day"
    );
    let mut statement = db.prepare_cached(&sql)?;
    let mut rows = query_range(&mut statement, filter, id)?;
    let mut counts = BTreeMap::new();
    while let Some(row) = rows.next()? {
        counts.insert(working_day(row.get(0)?)?, row.get(1)?);
    }
    Ok(counts)
}

fn query_range<'s>(
    statement: &'s mut rusqlite::Statement<'_>,
    filter: WorkTimeFilter,
    id: Option<i64>,
) -> rusqlite::Result<rusqlite::Rows<'s>> {
    let from = filter.from.to_string();
    let to = filter.to.to_string();
    match id {
        Some(id) => statement.query(params![from, to, id]),
        None => statement.query([from, to]),
    }
}

fn period_condition(scope: WorkTimeScope) -> (&'static str, Option<i64>) {
    match scope {
        WorkTimeScope::All => ("1", None),
        WorkTimeScope::Workspace(id) => (
            "e.task_id IN (SELECT t.id FROM tasks t JOIN projects p ON t.project_id=p.id WHERE p.workspace_id=?3)",
            Some(id.0),
        ),
        WorkTimeScope::Project(id) => (
            "e.task_id IN (SELECT id FROM tasks WHERE project_id=?3)",
            Some(id.0),
        ),
        WorkTimeScope::Task(id) => ("e.task_id=?3", Some(id.0)),
        WorkTimeScope::Unassigned => ("e.task_id IS NULL", None),
    }
}

pub(super) fn visit_periods(
    db: &Connection,
    filter: WorkTimeFilter,
    visit: &mut dyn FnMut(NaiveDate, crate::model::WorkTime) -> StorageResult<()>,
) -> StorageResult<()> {
    filter.validate()?;
    let (condition, id) = period_condition(filter.scope);
    let sql = format!(
        "SELECT e.* FROM periods e WHERE e.day BETWEEN ?1 AND ?2 AND {condition} ORDER BY e.day,e.started"
    );
    let mut statement = db.prepare_cached(&sql)?;
    let mut rows = query_range(&mut statement, filter, id)?;
    while let Some(row) = rows.next()? {
        visit(working_day(row.get("day")?)?, periods::decode(row)?)?;
    }
    Ok(())
}

pub(super) fn work_times(
    db: &Connection,
    filter: WorkTimeFilter,
) -> StorageResult<Vec<WorkTimeRecord>> {
    filter.validate()?;
    let (condition, id) = period_condition(filter.scope);
    let sql = format!(
        "SELECT e.*,d.timezone,w.title AS workspace,p.title AS project,t.title AS task
        FROM periods e JOIN workdays d ON d.day=e.day
        LEFT JOIN tasks t ON e.task_id=t.id
        LEFT JOIN projects p ON t.project_id=p.id
        LEFT JOIN workspaces w ON p.workspace_id=w.id
        WHERE e.day BETWEEN ?1 AND ?2 AND {condition}
        ORDER BY e.day,e.started"
    );
    let mut statement = db.prepare_cached(&sql)?;
    let mut rows = query_range(&mut statement, filter, id)?;
    let mut records = Vec::new();
    while let Some(row) = rows.next()? {
        let period = periods::decode(row)?;
        let path = if period.task_id().is_some() {
            Some([row.get("workspace")?, row.get("project")?, row.get("task")?])
        } else {
            None
        };
        records.push(WorkTimeRecord {
            day: working_day(row.get("day")?)?,
            period,
            path,
            zone: periods::zone(row)?,
        });
    }
    Ok(records)
}

#[test]
fn filtered_periods_provide_exact_earnings_for_daily_totals() {
    use super::catalog;
    use crate::model::{Currency, Money, TaskSnapshot};
    use chrono::{Duration, Local};
    let store = super::SqliteStorage::open(":memory:").unwrap();
    let db = &store.db;
    let w = catalog::create_workspace(db, "W").unwrap();
    let p = catalog::create_project(db, w, "P").unwrap();
    let t = catalog::create_task(db, p, "T").unwrap();
    let at = crate::core::calendar::start_of_day(Local::now().date_naive()).unwrap();
    let task = TaskSnapshot {
        id: t,
        hourly_rate: Money::from_cents(2000, Currency::Eur),
    };
    let id = periods::start(db, store.settings, Some(task), at).unwrap();
    let end = at + Duration::seconds(32);
    periods::update(db, store.settings, id, end.date_naive(), Some(end)).unwrap();
    periods::start(db, store.settings, None, end).unwrap();
    let rows = work_times(
        db,
        WorkTimeFilter {
            scope: WorkTimeScope::Workspace(w),
            ..WorkTimeFilter::day(at.date_naive())
        },
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].period.earnings_at(end.to_utc()),
        Money::from_cents(18, Currency::Eur)
    );
}
