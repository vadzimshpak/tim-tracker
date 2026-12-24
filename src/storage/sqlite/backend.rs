use super::{SqliteStorage, catalog, periods, query};
use crate::core::exchange::ExchangeRates;
use crate::core::storage::{Storage, StorageError, StorageResult, WorkTimeFilter, WorkTimeRecord};
use crate::model::{
    ItemId, ParamOverride, Project, ProjectId, Task, TaskId, WorkDay, WorkTime, WorkTimeId,
    Workspace, WorkspaceId, WorkspaceParams,
};
use chrono::{DateTime, Local, NaiveDate};
use rusqlite::OptionalExtension;
use std::sync::Arc;

impl Storage for SqliteStorage {
    fn clear_database(&mut self) -> StorageResult<()> {
        let defaults = crate::model::Settings::default();
        let tx = self.db.transaction()?;
        tx.execute_batch(
            "DELETE FROM periods;
             DELETE FROM workdays;
             DELETE FROM tasks;
             DELETE FROM projects;
             DELETE FROM workspaces;
             DELETE FROM settings;
             DELETE FROM sqlite_sequence WHERE name='periods';",
        )?;
        tx.execute(
            "INSERT INTO settings(key,value) VALUES ('timezone',?)",
            [defaults.timezone.name()],
        )?;
        tx.commit()?;
        self.settings = defaults;
        self.rates = None;
        self.recovered_timer = false;
        Ok(())
    }

    fn set_currency_display(
        &mut self,
        display: crate::model::CurrencyDisplay,
    ) -> StorageResult<()> {
        super::exchange::save_display(&mut self.db, display)?;
        self.settings.currency_display = display;
        Ok(())
    }

    fn exchange_rates(&self) -> Option<&Arc<ExchangeRates>> {
        self.rates.as_ref()
    }

    fn save_exchange_rates(&mut self, rates: ExchangeRates) -> StorageResult<()> {
        if self
            .rates
            .as_ref()
            .is_some_and(|last| !rates.supersedes(last))
        {
            return Err(StorageError::OlderExchangeRates);
        }
        super::exchange::save(&mut self.db, &rates)?;
        self.rates = Some(Arc::new(rates));
        Ok(())
    }

    fn change_timezone(
        &mut self,
        zone: chrono_tz::Tz,
        now: DateTime<chrono::Utc>,
    ) -> StorageResult<()> {
        let settings = self.plan_timezone(zone, now)?;
        super::settings::save(&mut self.db, settings)?;
        self.settings = settings;
        Ok(())
    }

    fn settings(&self) -> crate::model::Settings {
        self.settings
    }

    fn workspace(&self, id: WorkspaceId) -> StorageResult<Option<Workspace>> {
        Ok(self
            .db
            .query_row(
                "SELECT * FROM workspaces WHERE id=?",
                [id.0],
                catalog::workspace,
            )
            .optional()?)
    }

    fn project(&self, id: ProjectId) -> StorageResult<Option<Project>> {
        Ok(self
            .db
            .query_row(
                "SELECT * FROM projects WHERE id=?",
                [id.0],
                catalog::project,
            )
            .optional()?)
    }

    fn task(&self, id: TaskId) -> StorageResult<Option<Task>> {
        catalog::task_by_id(&self.db, id)
    }

    fn workspaces(&self) -> StorageResult<Vec<Workspace>> {
        catalog::list(&self.db, "SELECT * FROM workspaces", [], catalog::workspace)
    }

    fn projects_by_workspace(&self, id: WorkspaceId) -> StorageResult<Vec<Project>> {
        catalog::list(
            &self.db,
            "SELECT * FROM projects WHERE workspace_id=?",
            [id.0],
            catalog::project,
        )
    }

    fn tasks_by_project(&self, id: ProjectId) -> StorageResult<Vec<Task>> {
        catalog::list(
            &self.db,
            "SELECT * FROM tasks WHERE project_id=?",
            [id.0],
            catalog::task,
        )
    }

    fn tasks_by_workspace(&self, id: WorkspaceId) -> StorageResult<Vec<Task>> {
        catalog::list(
            &self.db,
            "SELECT t.* FROM tasks t JOIN projects p ON t.project_id=p.id WHERE p.workspace_id=?",
            [id.0],
            catalog::task,
        )
    }

    fn create_workspace(&mut self, title: &str) -> StorageResult<WorkspaceId> {
        catalog::create_workspace(&self.db, title)
    }

    fn create_project(&mut self, id: WorkspaceId, title: &str) -> StorageResult<ProjectId> {
        catalog::create_project(&self.db, id, title)
    }

    fn create_task(&mut self, id: ProjectId, title: &str) -> StorageResult<TaskId> {
        catalog::create_task(&self.db, id, title)
    }

    fn set_params(
        &mut self,
        item: ItemId,
        params: ParamOverride<WorkspaceParams>,
    ) -> StorageResult<()> {
        catalog::set_params(&self.db, item, params)
    }

    fn rename(&mut self, item: ItemId, title: &str) -> StorageResult<()> {
        catalog::rename(&self.db, item, title)
    }

    fn complete_task_stopping_at(
        &mut self,
        id: TaskId,
        at: DateTime<Local>,
        stop: DateTime<Local>,
    ) -> StorageResult<()> {
        let tx = self.db.transaction()?;
        let day = self
            .settings
            .day(at.to_utc())
            .ok_or(StorageError::InvalidDay)?
            .date;
        if let Some(period) = periods::active(&tx)?.filter(|p| p.task_id() == Some(id)) {
            let stop_day = self
                .settings
                .day(stop.to_utc())
                .ok_or(StorageError::InvalidDay)?
                .date;
            periods::update(&tx, self.settings, period.id, stop_day, Some(stop))?;
        }
        let changed = tx.execute(
            "UPDATE tasks SET completed=1, completed_at=?1, completed_day=?2
             WHERE id=?3 AND completed=0",
            rusqlite::params![periods::stamp(at.to_utc()), day.to_string(), id.0],
        )?;
        if changed == 0 {
            return match catalog::task_by_id(&tx, id)? {
                Some(_) => Ok(()),
                None => Err(StorageError::MissingTask(id)),
            };
        }
        tx.commit()?;
        Ok(())
    }

    fn work_times(&self, filter: WorkTimeFilter) -> StorageResult<Vec<WorkTimeRecord>> {
        query::work_times(&self.db, filter)
    }

    fn visit_periods(
        &self,
        filter: WorkTimeFilter,
        visit: &mut dyn FnMut(NaiveDate, WorkTime) -> StorageResult<()>,
    ) -> StorageResult<()> {
        query::visit_periods(&self.db, filter, visit)
    }

    fn activity_days(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> StorageResult<std::collections::BTreeSet<NaiveDate>> {
        query::activity_days(&self.db, from, to)
    }

    fn completed_tasks_by_day(
        &self,
        filter: WorkTimeFilter,
    ) -> StorageResult<std::collections::BTreeMap<NaiveDate, u32>> {
        query::completed_tasks_by_day(&self.db, filter)
    }

    fn active_work_time(&self) -> StorageResult<Option<WorkTime>> {
        periods::active(&self.db)
    }

    fn day(&self, date: NaiveDate) -> StorageResult<Option<WorkDay>> {
        periods::day(&self.db, date)
    }

    fn start_work_time(
        &mut self,
        task: Option<TaskId>,
        at: DateTime<Local>,
    ) -> StorageResult<WorkTimeId> {
        let tx = self.db.unchecked_transaction()?;
        let snapshot = task.map(|id| self.snapshot(id)).transpose()?;
        let id = periods::start(&tx, self.settings, snapshot, at)?;
        tx.commit()?;
        Ok(id)
    }

    fn finish_work_time(&mut self, id: WorkTimeId, at: DateTime<Local>) -> StorageResult<()> {
        let tx = self.db.transaction()?;
        periods::update(
            &tx,
            self.settings,
            id,
            self.settings
                .day(at.to_utc())
                .ok_or(StorageError::InvalidDay)?
                .date,
            Some(at),
        )?;
        tx.commit()?;
        Ok(())
    }

    fn checkpoint_work_time(
        &mut self,
        id: WorkTimeId,
        at: DateTime<Local>,
    ) -> StorageResult<WorkTimeId> {
        let tx = self.db.transaction()?;
        let stamp = periods::stamp(at.to_utc());
        let date = self
            .settings
            .day(at.to_utc())
            .ok_or(StorageError::InvalidDay)?
            .date;
        let updated = tx
            .prepare_cached(
                "UPDATE periods SET confirmed=?1
             WHERE id=?2 AND day=?3 AND ended IS NULL AND confirmed<=?1",
            )?
            .execute(rusqlite::params![stamp, id.0, date.to_string()])?;
        let next = if updated == 1 {
            id
        } else {
            let next = periods::update(&tx, self.settings, id, date, None)?;
            if next == id {
                return Err(StorageError::InvalidDay);
            }
            tx.execute(
                "UPDATE periods SET confirmed=? WHERE id=?",
                rusqlite::params![stamp, next.0],
            )?;
            next
        };
        tx.commit()?;
        Ok(next)
    }
}

#[test]
fn failed_archive_rolls_back_even_after_a_midnight_split() {
    use chrono::{Duration, TimeZone};
    let mut store = SqliteStorage::open(":memory:").unwrap();
    let w = store.create_workspace("W").unwrap();
    let p = store.create_project(w, "P").unwrap();
    let t = store.create_task(p, "T").unwrap();
    let at = Local.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap();
    let id = store.start_work_time(Some(t), at).unwrap();
    store
        .db
        .execute_batch(
            "CREATE TRIGGER fail_archive BEFORE UPDATE ON tasks
        BEGIN SELECT RAISE(ABORT,'test'); END;",
        )
        .unwrap();
    let tomorrow = at + Duration::days(1);
    assert!(store.complete_task(t, tomorrow).is_err());
    assert_eq!(store.active_work_time().unwrap().unwrap().id, id);
    assert!(store.day(tomorrow.date_naive()).unwrap().is_none());
    assert!(!store.task(t).unwrap().unwrap().is_completed());
}
