use crate::core::storage::{StorageError, StorageResult};
use crate::model::{
    Currency, ItemId, ParamOverride, Project, ProjectId, Task, TaskId, TaskStatus, Workspace,
    WorkspaceId, WorkspaceParams,
};
use crate::storage::title::validated_title;
use rusqlite::{Connection, OptionalExtension, Params, Row, params};

pub(super) fn rate(row: &Row<'_>) -> rusqlite::Result<Option<WorkspaceParams>> {
    let Some(value) = row.get::<_, Option<String>>("rate")? else {
        return Ok(None);
    };
    let code: String = row.get("currency")?;
    let parsed = Currency::ALL
        .into_iter()
        .find(|c| c.code() == code)
        .and_then(|currency| WorkspaceParams::parse_rate(&value, currency))
        .ok_or(rusqlite::Error::InvalidQuery)?;
    Ok(Some(parsed))
}

fn overrides(row: &Row<'_>) -> rusqlite::Result<ParamOverride<WorkspaceParams>> {
    Ok(rate(row)?.map_or(ParamOverride::Inherit, ParamOverride::Custom))
}

pub(super) fn workspace(row: &Row<'_>) -> rusqlite::Result<Workspace> {
    Ok(Workspace {
        id: WorkspaceId(row.get("id")?),
        title: row.get("title")?,
        params: rate(row)?.ok_or(rusqlite::Error::InvalidQuery)?,
    })
}

pub(super) fn project(row: &Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: ProjectId(row.get("id")?),
        title: row.get("title")?,
        workspace_id: WorkspaceId(row.get("workspace_id")?),
        params: overrides(row)?,
    })
}

fn task_status(row: &Row<'_>) -> rusqlite::Result<TaskStatus> {
    let completed: bool = row.get("completed")?;
    let at: Option<String> = row.get("completed_at")?;
    let day: Option<String> = row.get("completed_day")?;
    match (completed, at, day) {
        (false, None, None) => Ok(TaskStatus::Active),
        (true, None, None) => Ok(TaskStatus::LegacyCompleted),
        (true, Some(at), Some(day)) => Ok(TaskStatus::Completed {
            at: at.parse().map_err(|_| rusqlite::Error::InvalidQuery)?,
            day: day.parse().map_err(|_| rusqlite::Error::InvalidQuery)?,
        }),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

pub(super) fn task(row: &Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        id: TaskId(row.get("id")?),
        title: row.get("title")?,
        project_id: ProjectId(row.get("project_id")?),
        params: overrides(row)?,
        description: row.get("description")?,
        status: task_status(row)?,
    })
}

pub(super) fn list<T>(
    db: &Connection,
    sql: &str,
    args: impl Params,
    decode: fn(&Row<'_>) -> rusqlite::Result<T>,
) -> StorageResult<Vec<T>> {
    Ok(db
        .prepare(sql)?
        .query_map(args, decode)?
        .collect::<rusqlite::Result<_>>()?)
}

pub(super) fn create_workspace(db: &Connection, title: &str) -> StorageResult<WorkspaceId> {
    let rate = WorkspaceParams::default().hourly_rate;
    db.execute(
        "INSERT INTO workspaces(title,rate,currency) VALUES(?,?,?)",
        params![
            validated_title(title)?,
            rate.amount().to_string(),
            rate.currency().code()
        ],
    )?;
    Ok(WorkspaceId(db.last_insert_rowid()))
}

pub(super) fn create_project(
    db: &Connection,
    id: WorkspaceId,
    title: &str,
) -> StorageResult<ProjectId> {
    if db.execute(
        "INSERT INTO projects(workspace_id,title) SELECT id,? FROM workspaces WHERE id=?",
        params![validated_title(title)?, id.0],
    )? == 0
    {
        return Err(StorageError::MissingWorkspace(id));
    }
    Ok(ProjectId(db.last_insert_rowid()))
}

pub(super) fn create_task(db: &Connection, id: ProjectId, title: &str) -> StorageResult<TaskId> {
    if db.execute(
        "INSERT INTO tasks(project_id,title) SELECT id,? FROM projects WHERE id=?",
        params![validated_title(title)?, id.0],
    )? == 0
    {
        return Err(StorageError::MissingProject(id));
    }
    Ok(TaskId(db.last_insert_rowid()))
}

fn target(item: ItemId) -> (&'static str, i64, StorageError) {
    match item {
        ItemId::Workspace(id) => ("workspaces", id.0, StorageError::MissingWorkspace(id)),
        ItemId::Project(id) => ("projects", id.0, StorageError::MissingProject(id)),
        ItemId::Task(id) => ("tasks", id.0, StorageError::MissingTask(id)),
    }
}

pub(super) fn rename(db: &Connection, item: ItemId, title: &str) -> StorageResult<()> {
    let (table, id, missing) = target(item);
    if db.execute(
        &format!("UPDATE {table} SET title=? WHERE id=?"),
        params![validated_title(title)?, id],
    )? == 0
    {
        return Err(missing);
    }
    Ok(())
}

pub(super) fn set_params(
    db: &Connection,
    item: ItemId,
    params: ParamOverride<WorkspaceParams>,
) -> StorageResult<()> {
    let (table, id, missing) = target(item);
    let rate = params.custom().map(|p| p.hourly_rate);
    if rate.is_none() && matches!(item, ItemId::Workspace(_)) {
        return Err(StorageError::WorkspaceCannotInherit);
    }
    if db.execute(
        &format!("UPDATE {table} SET rate=?,currency=? WHERE id=?"),
        params![
            rate.map(|r| r.amount().to_string()),
            rate.map(|r| r.currency().code()),
            id
        ],
    )? == 0
    {
        return Err(missing);
    }
    Ok(())
}

pub(super) fn task_by_id(db: &Connection, id: TaskId) -> StorageResult<Option<Task>> {
    Ok(db
        .query_row("SELECT * FROM tasks WHERE id=?", [id.0], task)
        .optional()?)
}

#[test]
fn task_overrides_round_trip_exactly() {
    let store = super::SqliteStorage::open(":memory:").unwrap();
    let db = &store.db;
    let w = create_workspace(db, "Work").unwrap();
    let p = create_project(db, w, "Project").unwrap();
    let t = create_task(db, p, " Task ").unwrap();
    let params = WorkspaceParams::parse_rate("184467440737095516.15", Currency::Pln).unwrap();
    set_params(db, ItemId::Task(t), ParamOverride::Custom(params)).unwrap();
    let saved = task_by_id(db, t).unwrap().unwrap();
    assert_eq!(saved.params.custom(), Some(params));
    assert_eq!(saved.title, "Task");
    set_params(db, ItemId::Task(t), ParamOverride::Inherit).unwrap();
    assert!(
        task_by_id(db, t)
            .unwrap()
            .unwrap()
            .params
            .custom()
            .is_none()
    );
}
