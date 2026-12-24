use super::title::validated_title;
use crate::core::exchange::ExchangeRates;
use crate::core::storage::{
    Storage, StorageError, StorageResult, WorkTimeFilter, WorkTimeRecord, WorkTimeScope,
};
use crate::model::{
    ItemId, ParamOverride, Project, ProjectId, Task, TaskId, TaskStatus, WorkDay, WorkDayError,
    WorkTime, WorkTimeId, Workspace, WorkspaceId, WorkspaceParams,
};
use chrono::NaiveDate;
use chrono::{DateTime, Local};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

#[derive(Default)]
pub struct MemoryStorage {
    settings: crate::model::Settings,
    rates: Option<Arc<ExchangeRates>>,
    fail_entries_once: std::cell::Cell<bool>,
    fail_stop_once: bool,
    last_workspace: i64,
    last_project: i64,
    last_task: i64,
    last_period: i64,
    workspaces: HashMap<WorkspaceId, Workspace>,
    projects: HashMap<ProjectId, Project>,
    tasks: HashMap<TaskId, Task>,
    days: BTreeMap<NaiveDate, WorkDay>,
}

fn allocate(last: &mut i64) -> StorageResult<i64> {
    *last = last.checked_add(1).ok_or(StorageError::IdExhausted)?;
    Ok(*last)
}

impl MemoryStorage {
    pub fn failing_next_entries_load() -> Self {
        Self {
            fail_entries_once: std::cell::Cell::new(true),
            ..Self::default()
        }
    }

    pub fn failing_next_stop() -> Self {
        Self {
            fail_stop_once: true,
            ..Self::default()
        }
    }

    fn update_period(
        &mut self,
        id: WorkTimeId,
        date: NaiveDate,
        end: Option<DateTime<Local>>,
    ) -> StorageResult<WorkTimeId> {
        let mut day = self
            .days
            .values()
            .find(|day| {
                day.work_times()
                    .last()
                    .is_some_and(|p| p.id == id && p.is_running())
            })
            .cloned()
            .ok_or(WorkDayError::NotRunning)?;
        if date < day.date() {
            return Err(StorageError::InvalidDay);
        }
        let mut last_id = self.last_period;
        let mut current = id;
        let mut changes = Vec::new();
        // Validate the entire rollover, including a possible stop, before publishing any day.
        while day.date() < date {
            let at = day.span.end;
            let task = day.end_active(at.to_utc())?;
            if end.is_some_and(|stop| stop.to_utc() == at) {
                break;
            }
            changes.push(day);
            let span = self.settings.day(at).ok_or(StorageError::InvalidDay)?;
            day = self.day(span.date)?.unwrap_or_else(|| WorkDay::new(span));
            if !day.work_times().is_empty() {
                return Err(StorageError::RolloverConflict(at));
            }
            current = WorkTimeId(allocate(&mut last_id)?);
            day.add_work_time(WorkTime::start_at(current, task, at.to_utc()))?;
        }
        if let Some(at) = end
            && day.date() == date
        {
            day.end_active(at.to_utc())?;
        }
        changes.push(day);
        for day in changes {
            self.days.insert(day.date(), day);
        }
        self.last_period = last_id;
        Ok(current)
    }
}

impl Storage for MemoryStorage {
    fn clear_database(&mut self) -> StorageResult<()> {
        *self = Self::default();
        Ok(())
    }

    fn set_currency_display(
        &mut self,
        display: crate::model::CurrencyDisplay,
    ) -> StorageResult<()> {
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
        self.rates = Some(Arc::new(rates));
        Ok(())
    }

    fn change_timezone(
        &mut self,
        zone: chrono_tz::Tz,
        now: DateTime<chrono::Utc>,
    ) -> StorageResult<()> {
        self.settings = self.plan_timezone(zone, now)?;
        Ok(())
    }

    fn settings(&self) -> crate::model::Settings {
        self.settings
    }

    fn workspace(&self, id: WorkspaceId) -> StorageResult<Option<Workspace>> {
        Ok(self.workspaces.get(&id).cloned())
    }

    fn project(&self, id: ProjectId) -> StorageResult<Option<Project>> {
        Ok(self.projects.get(&id).cloned())
    }

    fn task(&self, id: TaskId) -> StorageResult<Option<Task>> {
        Ok(self.tasks.get(&id).cloned())
    }

    fn workspaces(&self) -> StorageResult<Vec<Workspace>> {
        Ok(self.workspaces.values().cloned().collect())
    }

    fn projects_by_workspace(&self, id: WorkspaceId) -> StorageResult<Vec<Project>> {
        Ok(self
            .projects
            .values()
            .filter(|project| project.workspace_id == id)
            .cloned()
            .collect())
    }

    fn tasks_by_project(&self, id: ProjectId) -> StorageResult<Vec<Task>> {
        Ok(self
            .tasks
            .values()
            .filter(|task| task.project_id == id)
            .cloned()
            .collect())
    }

    fn tasks_by_workspace(&self, id: WorkspaceId) -> StorageResult<Vec<Task>> {
        Ok(self
            .tasks
            .values()
            .filter(|task| {
                self.projects
                    .get(&task.project_id)
                    .is_some_and(|project| project.workspace_id == id)
            })
            .cloned()
            .collect())
    }

    fn set_params(
        &mut self,
        item: ItemId,
        params: ParamOverride<WorkspaceParams>,
    ) -> StorageResult<()> {
        match item {
            ItemId::Workspace(id) => {
                let ParamOverride::Custom(value) = params else {
                    return Err(StorageError::WorkspaceCannotInherit);
                };
                self.workspaces
                    .get_mut(&id)
                    .ok_or(StorageError::MissingWorkspace(id))?
                    .params = value;
            }
            ItemId::Project(id) => {
                self.projects
                    .get_mut(&id)
                    .ok_or(StorageError::MissingProject(id))?
                    .params = params
            }
            ItemId::Task(id) => {
                self.tasks
                    .get_mut(&id)
                    .ok_or(StorageError::MissingTask(id))?
                    .params = params
            }
        }
        Ok(())
    }

    fn rename(&mut self, item: ItemId, title: &str) -> StorageResult<()> {
        let title = validated_title(title)?;
        let current = match item {
            ItemId::Workspace(id) => {
                &mut self
                    .workspaces
                    .get_mut(&id)
                    .ok_or(StorageError::MissingWorkspace(id))?
                    .title
            }
            ItemId::Project(id) => {
                &mut self
                    .projects
                    .get_mut(&id)
                    .ok_or(StorageError::MissingProject(id))?
                    .title
            }
            ItemId::Task(id) => {
                &mut self
                    .tasks
                    .get_mut(&id)
                    .ok_or(StorageError::MissingTask(id))?
                    .title
            }
        };
        title.clone_into(current);
        Ok(())
    }

    fn create_workspace(&mut self, title: &str) -> StorageResult<WorkspaceId> {
        let title = validated_title(title)?.to_owned();
        let id = WorkspaceId(allocate(&mut self.last_workspace)?);
        self.workspaces.insert(
            id,
            Workspace {
                id,
                title,
                params: Default::default(),
            },
        );
        Ok(id)
    }

    fn create_project(
        &mut self,
        workspace_id: WorkspaceId,
        title: &str,
    ) -> StorageResult<ProjectId> {
        if !self.workspaces.contains_key(&workspace_id) {
            return Err(StorageError::MissingWorkspace(workspace_id));
        }
        let title = validated_title(title)?.to_owned();
        let id = ProjectId(allocate(&mut self.last_project)?);
        self.projects.insert(
            id,
            Project {
                id,
                title,
                workspace_id,
                params: Default::default(),
            },
        );
        Ok(id)
    }

    fn complete_task_stopping_at(
        &mut self,
        id: TaskId,
        at: DateTime<Local>,
        stop: DateTime<Local>,
    ) -> StorageResult<()> {
        let mut task = self.task(id)?.ok_or(StorageError::MissingTask(id))?;
        if task.is_completed() {
            return Ok(());
        }
        let day = self
            .settings
            .day(at.to_utc())
            .ok_or(StorageError::InvalidDay)?
            .date;
        if let Some(period) = self.active_work_time()?.filter(|p| p.task_id() == Some(id)) {
            self.finish_work_time(period.id, stop)?;
        }
        task.status = TaskStatus::Completed {
            at: at.to_utc(),
            day,
        };
        self.tasks.insert(id, task);
        Ok(())
    }

    fn create_task(&mut self, project_id: ProjectId, title: &str) -> StorageResult<TaskId> {
        if !self.projects.contains_key(&project_id) {
            return Err(StorageError::MissingProject(project_id));
        }
        let title = validated_title(title)?.to_owned();
        let id = TaskId(allocate(&mut self.last_task)?);
        self.tasks.insert(
            id,
            Task {
                id,
                title,
                project_id,
                description: String::new(),
                status: TaskStatus::Active,
                params: Default::default(),
            },
        );
        Ok(id)
    }

    fn work_times(&self, filter: WorkTimeFilter) -> StorageResult<Vec<WorkTimeRecord>> {
        if self.fail_entries_once.replace(false) {
            return Err(StorageError::Database("Read failed".into()));
        }
        filter.validate()?;
        let mut rows = Vec::new();
        for (span, period) in self
            .days
            .range(filter.from..=filter.to)
            .flat_map(|(_, day)| day.work_times().iter().map(|p| (day.span, p)))
        {
            let task = period.task_id().and_then(|id| self.tasks.get(&id));
            let project = task.and_then(|t| self.projects.get(&t.project_id));
            let workspace = project.and_then(|p| self.workspaces.get(&p.workspace_id));
            let matches = match filter.scope {
                WorkTimeScope::All => true,
                WorkTimeScope::Task(id) => period.task_id() == Some(id),
                WorkTimeScope::Project(id) => project.is_some_and(|p| p.id == id),
                WorkTimeScope::Workspace(id) => workspace.is_some_and(|w| w.id == id),
                WorkTimeScope::Unassigned => period.task_id().is_none(),
            };
            if matches {
                let path = match (workspace, project, task) {
                    (Some(w), Some(p), Some(t)) => {
                        Some([w.title.clone(), p.title.clone(), t.title.clone()])
                    }
                    _ => None,
                };
                rows.push(WorkTimeRecord {
                    day: span.date,
                    zone: span.zone,
                    period: period.clone(),
                    path,
                });
            }
        }
        Ok(rows)
    }

    fn activity_days(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> StorageResult<std::collections::BTreeSet<NaiveDate>> {
        if from > to {
            return Err(StorageError::InvalidDateRange);
        }
        let periods = self
            .days
            .range(from..=to)
            .filter(|(_, day)| !day.work_times().is_empty())
            .map(|(&date, _)| date);
        let completions = self.tasks.values().filter_map(|task| match task.status {
            TaskStatus::Completed { day, .. } if (from..=to).contains(&day) => Some(day),
            _ => None,
        });
        Ok(periods.chain(completions).collect())
    }

    fn completed_tasks_by_day(
        &self,
        filter: WorkTimeFilter,
    ) -> StorageResult<BTreeMap<NaiveDate, u32>> {
        filter.validate()?;
        let mut counts = BTreeMap::new();
        for task in self.tasks.values() {
            let TaskStatus::Completed { day, .. } = task.status else {
                continue;
            };
            if !(filter.from..=filter.to).contains(&day) {
                continue;
            }
            let matches = match filter.scope {
                WorkTimeScope::All => true,
                WorkTimeScope::Workspace(id) => self
                    .projects
                    .get(&task.project_id)
                    .is_some_and(|p| p.workspace_id == id),
                WorkTimeScope::Project(id) => task.project_id == id,
                WorkTimeScope::Task(id) => task.id == id,
                WorkTimeScope::Unassigned => false,
            };
            if matches {
                *counts.entry(day).or_default() += 1;
            }
        }
        Ok(counts)
    }

    fn active_work_time(&self) -> StorageResult<Option<WorkTime>> {
        Ok(self.days.values().rev().find_map(|day| {
            day.work_times()
                .last()
                .filter(|period| period.is_running())
                .cloned()
        }))
    }

    fn start_work_time(
        &mut self,
        task: Option<TaskId>,
        at: DateTime<Local>,
    ) -> StorageResult<WorkTimeId> {
        if self.active_work_time()?.is_some() {
            return Err(WorkDayError::AlreadyRunning.into());
        }
        let snapshot = task.map(|id| self.snapshot(id)).transpose()?;
        let span = self
            .settings
            .day(at.to_utc())
            .ok_or(StorageError::InvalidDay)?;
        let date = span.date;
        let mut last_id = self.last_period;
        let id = WorkTimeId(allocate(&mut last_id)?);
        self.days
            .entry(date)
            .and_modify(|day| {
                if day.work_times().is_empty() {
                    *day = WorkDay::new(span)
                }
            })
            .or_insert_with(|| WorkDay::new(span))
            .add_work_time(WorkTime::start_at(id, snapshot, at.to_utc()))?;
        self.last_period = last_id;
        Ok(id)
    }
    fn finish_work_time(&mut self, id: WorkTimeId, at: DateTime<Local>) -> StorageResult<()> {
        if std::mem::take(&mut self.fail_stop_once) {
            return Err(StorageError::Database("Stop failed".into()));
        }
        self.update_period(
            id,
            self.settings
                .day(at.to_utc())
                .ok_or(StorageError::InvalidDay)?
                .date,
            Some(at),
        )
        .map(|_| ())
    }
    fn checkpoint_work_time(
        &mut self,
        id: WorkTimeId,
        at: DateTime<Local>,
    ) -> StorageResult<WorkTimeId> {
        self.update_period(
            id,
            self.settings
                .day(at.to_utc())
                .ok_or(StorageError::InvalidDay)?
                .date,
            None,
        )
    }

    fn day(&self, date: NaiveDate) -> StorageResult<Option<WorkDay>> {
        Ok(self.days.get(&date).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Currency, ParamOverride, WorkspaceParams};
    use crate::viewmodel::today::TimelineEntriesViewModel;
    use chrono::Local;

    const WORKSPACE: WorkspaceId = WorkspaceId(1);
    const PROJECT: ProjectId = ProjectId(1);
    const FIRST: TaskId = TaskId(1);
    const SECOND: TaskId = TaskId(2);

    fn add_two_periods(storage: &mut dyn Storage, first: TaskId, second: TaskId) {
        let start = crate::core::calendar::start_of_day(Local::now().date_naive()).unwrap();
        let boundary = start + chrono::Duration::minutes(1);
        let id = storage.start_work_time(Some(first), start).unwrap();
        storage.finish_work_time(id, boundary).unwrap();
        storage.start_work_time(Some(second), boundary).unwrap();
    }

    fn storage_with_project() -> MemoryStorage {
        let mut storage = MemoryStorage::default();
        assert_eq!(storage.create_workspace("Test").unwrap(), WORKSPACE);
        storage
            .set_params(
                ItemId::Workspace(WORKSPACE),
                ParamOverride::Custom(WorkspaceParams::parse_rate("10", Currency::Usd).unwrap()),
            )
            .unwrap();
        assert_eq!(
            storage.create_project(WORKSPACE, "Project").unwrap(),
            PROJECT
        );
        storage
    }

    #[test]
    fn collection_queries_return_empty_lists_for_missing_parents() {
        let storage = MemoryStorage::default();
        assert!(storage.workspaces().unwrap().is_empty());
        assert!(storage.projects_by_workspace(WORKSPACE).unwrap().is_empty());
        assert!(storage.tasks_by_workspace(WORKSPACE).unwrap().is_empty());
        assert!(storage.tasks_by_project(PROJECT).unwrap().is_empty());
    }

    #[test]
    fn hourly_rate_overrides_can_return_to_live_inheritance() {
        let mut storage = storage_with_project();
        storage.create_task(PROJECT, "Task").unwrap();
        let workspace = ItemId::Workspace(WORKSPACE);
        let project = ItemId::Project(PROJECT);
        let task = ItemId::Task(FIRST);
        let custom = WorkspaceParams::parse_rate("25.5", Currency::Eur).unwrap();
        let base = WorkspaceParams::parse_rate("60", Currency::Pln).unwrap();
        storage
            .set_params(task, ParamOverride::Custom(custom))
            .unwrap();
        storage
            .set_params(project, ParamOverride::Custom(base))
            .unwrap();
        assert_eq!(storage.task_params(FIRST).unwrap(), Some(custom));
        storage.set_params(task, ParamOverride::Inherit).unwrap();
        assert_eq!(storage.task_params(FIRST).unwrap(), Some(base));
        storage.set_params(project, ParamOverride::Inherit).unwrap();
        storage
            .set_params(workspace, ParamOverride::Custom(custom))
            .unwrap();
        assert_eq!(storage.task_params(FIRST).unwrap(), Some(custom));
        assert_eq!(
            storage.set_params(workspace, ParamOverride::Inherit),
            Err(StorageError::WorkspaceCannotInherit)
        );
        assert_eq!(storage.task_params(FIRST).unwrap(), Some(custom));
    }

    #[test]
    fn inherited_task_follows_workspace_changes() {
        let mut storage = storage_with_project();
        let store: &mut dyn Storage = &mut storage;
        store.create_task(PROJECT, "First").unwrap();
        assert_eq!(
            store
                .task_params(FIRST)
                .unwrap()
                .unwrap()
                .hourly_rate
                .amount(),
            rust_decimal::Decimal::from(10)
        );
        store
            .set_params(
                ItemId::Workspace(WORKSPACE),
                ParamOverride::Custom(WorkspaceParams::parse_rate("15", Currency::Usd).unwrap()),
            )
            .unwrap();
        assert_eq!(
            store
                .task_params(FIRST)
                .unwrap()
                .unwrap()
                .hourly_rate
                .amount(),
            rust_decimal::Decimal::from(15)
        );
    }

    #[test]
    fn task_can_override_project_settings_and_return_to_inheritance() {
        let mut storage = storage_with_project();
        storage
            .set_params(
                ItemId::Project(PROJECT),
                ParamOverride::Custom(WorkspaceParams::default()),
            )
            .unwrap();
        storage.create_task(PROJECT, "First").unwrap();
        storage
            .set_params(
                ItemId::Task(FIRST),
                ParamOverride::Custom(WorkspaceParams::parse_rate("0", Currency::Usd).unwrap()),
            )
            .unwrap();
        assert_eq!(
            storage
                .task_params(FIRST)
                .unwrap()
                .unwrap()
                .hourly_rate
                .amount(),
            rust_decimal::Decimal::from(0)
        );
        assert_eq!(
            storage
                .project_params(PROJECT)
                .unwrap()
                .unwrap()
                .hourly_rate
                .amount(),
            rust_decimal::Decimal::from(20)
        );

        storage
            .set_params(ItemId::Task(FIRST), ParamOverride::Inherit)
            .unwrap();
        assert_eq!(
            storage
                .task_params(FIRST)
                .unwrap()
                .unwrap()
                .hourly_rate
                .amount(),
            rust_decimal::Decimal::from(20)
        );
    }

    #[test]
    fn unknown_entities_have_no_effective_params() {
        let storage = MemoryStorage::default();
        assert!(storage.project_params(PROJECT).unwrap().is_none());
        assert!(storage.task_params(FIRST).unwrap().is_none());
    }

    #[test]
    fn missing_parents_are_rejected() {
        let mut storage = MemoryStorage::default();
        assert_eq!(
            storage.create_project(WORKSPACE, "Project"),
            Err(StorageError::MissingWorkspace(WORKSPACE))
        );
        assert_eq!(
            storage.create_task(PROJECT, "First"),
            Err(StorageError::MissingProject(PROJECT))
        );
        assert!(storage.project(PROJECT).unwrap().is_none());
        assert!(storage.task(FIRST).unwrap().is_none());
    }

    #[test]
    fn periods_share_the_current_task_and_its_parents() {
        let mut storage = storage_with_project();
        storage.create_task(PROJECT, "Original").unwrap();
        add_two_periods(&mut storage, FIRST, FIRST);
        storage.rename(ItemId::Task(FIRST), "Renamed").unwrap();
        assert!(
            TimelineEntriesViewModel::load(&storage, Local::now())
                .unwrap()
                .items
                .into_iter()
                .map(|entry| (entry.parents, entry.title))
                .eq(std::iter::repeat_n(
                    (
                        Some(["Test", "Project"].map(String::from)),
                        "Renamed".to_owned()
                    ),
                    2
                ))
        );
        let task = storage.task(FIRST).unwrap().unwrap();
        let project = storage.project(task.project_id).unwrap().unwrap();
        assert_eq!(
            storage
                .workspace(project.workspace_id)
                .unwrap()
                .unwrap()
                .title,
            "Test"
        );
    }

    #[test]
    fn missing_task_does_not_hide_a_period() {
        let mut storage = storage_with_project();
        let task = storage.create_task(PROJECT, "Missing").unwrap();
        storage.start_work_time(Some(task), Local::now()).unwrap();
        storage.tasks.remove(&task);
        assert!(
            TimelineEntriesViewModel::load(&storage, Local::now())
                .unwrap()
                .items
                .into_iter()
                .map(|entry| entry.title)
                .eq(["Unknown task"])
        );
    }

    #[test]
    fn reading_today_does_not_create_a_day() {
        let storage = MemoryStorage::default();
        assert!(storage.today().unwrap().is_none());
        assert_eq!(
            TimelineEntriesViewModel::load(&storage, Local::now())
                .unwrap()
                .items
                .len(),
            0
        );
        assert!(storage.days.is_empty());
    }

    #[test]
    fn days_are_unique_and_chronological_across_years() {
        let mut storage = MemoryStorage::default();
        let december = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let january = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        for (date, minute) in [(january, 0), (december, 0), (january, 1)] {
            let at = crate::core::calendar::start_of_day(date).unwrap()
                + chrono::Duration::minutes(minute);
            let id = storage.start_work_time(None, at).unwrap();
            storage
                .finish_work_time(id, at + chrono::Duration::seconds(1))
                .unwrap();
        }

        assert!(
            storage
                .days
                .values()
                .map(WorkDay::date)
                .eq([december, january])
        );
    }

    #[test]
    fn today_reuses_one_day_and_keeps_periods_in_order() {
        let mut storage = storage_with_project();
        storage.create_task(PROJECT, "First").unwrap();
        storage.create_task(PROJECT, "Second").unwrap();
        let today = Local::now().date_naive();
        let yesterday = today.pred_opt().unwrap();
        let yesterday_noon = yesterday
            .and_hms_opt(12, 0, 0)
            .unwrap()
            .and_local_timezone(Local)
            .earliest()
            .unwrap()
            .to_utc();
        let at = yesterday_noon.with_timezone(&Local);
        let id = storage.start_work_time(Some(SECOND), at).unwrap();
        storage
            .finish_work_time(id, at + chrono::Duration::minutes(1))
            .unwrap();
        assert!(storage.today().unwrap().is_none());

        add_two_periods(&mut storage, FIRST, SECOND);
        let store: &mut dyn Storage = &mut storage;
        assert_eq!(store.today().unwrap().unwrap().date(), today);
        assert!(
            TimelineEntriesViewModel::load(store, Local::now())
                .unwrap()
                .items
                .into_iter()
                .map(|entry| entry.title)
                .eq(["First", "Second"])
        );
        assert_eq!(storage.days.len(), 2);
        assert_eq!(
            storage.days[&yesterday].work_times()[0].task_id(),
            Some(SECOND)
        );
    }
}
