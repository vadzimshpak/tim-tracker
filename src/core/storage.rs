use crate::core::exchange::ExchangeRates;
use std::sync::Arc;
mod filter;
pub use filter::{WorkTimeFilter, WorkTimeScope};

use crate::model::{
    ItemId, ParamOverride, Project, ProjectId, Task, TaskId, TaskSnapshot, WorkDay, WorkDayError,
    WorkTime, WorkTimeId, Workspace, WorkspaceId, WorkspaceParams,
};
use chrono::{DateTime, Local, NaiveDate};

pub struct WorkTimeRecord {
    /// Persisted working day, including days that span a time zone change.
    pub day: NaiveDate,
    pub zone: chrono_tz::Tz,
    pub period: WorkTime,
    pub path: Option<[String; 3]>,
}

pub type StorageResult<T> = Result<T, StorageError>;

#[derive(Debug, PartialEq, Eq)]
pub enum StorageError {
    MissingWorkspace(WorkspaceId),
    MissingProject(ProjectId),
    MissingTask(TaskId),
    CompletedTask(TaskId),
    EmptyTitle,
    WorkspaceCannotInherit,
    InvalidRate,
    OlderExchangeRates,
    #[cfg(test)]
    IdExhausted,
    Database(String),
    InvalidDay,
    TimerRunning,
    RolloverConflict(DateTime<chrono::Utc>),
    InvalidDateRange,
    Day(WorkDayError),
}

impl From<WorkDayError> for StorageError {
    fn from(error: WorkDayError) -> Self {
        Self::Day(error)
    }
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Database(message) => message,
            Self::InvalidDateRange => "End date must not precede start date.",
            Self::TimerRunning => "Stop the timer before changing the time zone.",
            Self::RolloverConflict(_) => "The next working day already contains time entries.",
            Self::InvalidDay => "The workday is unavailable.",
            Self::Day(error) => match error {
                WorkDayError::AlreadyRunning => "A timer is already running.",
                WorkDayError::OverlappingPeriod => "This period overlaps an existing entry.",
                WorkDayError::WrongDate | WorkDayError::OutsideDay => {
                    "The period falls outside the workday."
                }
                WorkDayError::NotRunning => "There is no active period to stop.",
                WorkDayError::Period(_) => "The end time is invalid.",
            },
            Self::MissingWorkspace(_) => "Workspace not found.",
            Self::MissingProject(_) => "Project not found.",
            Self::MissingTask(_) => "Task not found.",
            Self::CompletedTask(_) => "This task is already completed.",
            Self::EmptyTitle => "Enter a name.",
            Self::WorkspaceCannotInherit => "A workspace needs its own rate.",
            Self::OlderExchangeRates => {
                "Older exchange rates received. Keeping the last saved rates."
            }
            Self::InvalidRate => "Enter a nonnegative rate with up to 2 decimal places.",
            #[cfg(test)]
            Self::IdExhausted => "No more identifiers are available.",
        })
    }
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Some storage queries are currently only exercised by tests"
    )
)]
pub trait Storage {
    /// Clear all user data atomically, retaining a usable storage schema.
    fn clear_database(&mut self) -> StorageResult<()>;
    fn settings(&self) -> crate::model::Settings;

    fn set_currency_display(&mut self, display: crate::model::CurrencyDisplay)
    -> StorageResult<()>;
    fn exchange_rates(&self) -> Option<&Arc<ExchangeRates>>;
    fn save_exchange_rates(&mut self, rates: ExchangeRates) -> StorageResult<()>;

    fn change_timezone(
        &mut self,
        zone: chrono_tz::Tz,
        now: DateTime<chrono::Utc>,
    ) -> StorageResult<()>;

    fn plan_timezone(
        &self,
        zone: chrono_tz::Tz,
        now: DateTime<chrono::Utc>,
    ) -> StorageResult<crate::model::Settings> {
        if self.active_work_time()?.is_some() {
            return Err(StorageError::TimerRunning);
        }
        let settings = self.settings();
        if settings.timezone == zone {
            return Ok(settings);
        }
        let today = settings.day(now).ok_or(StorageError::InvalidDay)?;
        let target = now.with_timezone(&zone).date_naive();
        let occupied = |date| self.activity_days(date, date).map(|days| !days.is_empty());
        let defer = occupied(today.date)? || (target < today.date && occupied(target)?);
        Ok(crate::model::Settings {
            timezone: zone,
            previous_day: defer.then_some(today),
            ..settings
        })
    }

    fn workspace(&self, id: WorkspaceId) -> StorageResult<Option<Workspace>>;
    fn project(&self, id: ProjectId) -> StorageResult<Option<Project>>;
    fn task(&self, id: TaskId) -> StorageResult<Option<Task>>;

    fn snapshot(&self, id: TaskId) -> StorageResult<TaskSnapshot> {
        let task = self.task(id)?.ok_or(StorageError::MissingTask(id))?;
        if task.is_completed() {
            return Err(StorageError::CompletedTask(id));
        }
        let params = self
            .task_params(id)?
            .ok_or(StorageError::MissingProject(task.project_id))?;
        Ok(TaskSnapshot {
            id,
            hourly_rate: params.hourly_rate,
        })
    }

    fn task_path(&self, id: TaskId) -> StorageResult<Option<[String; 3]>> {
        let Some(task) = self.task(id)? else {
            return Ok(None);
        };
        let project = self
            .project(task.project_id)?
            .ok_or(StorageError::MissingProject(task.project_id))?;
        let workspace = self
            .workspace(project.workspace_id)?
            .ok_or(StorageError::MissingWorkspace(project.workspace_id))?;
        Ok(Some([workspace.title, project.title, task.title]))
    }

    // Collection order is unspecified. Unknown parents yield empty collections.
    fn workspaces(&self) -> StorageResult<Vec<Workspace>>;
    fn projects_by_workspace(&self, id: WorkspaceId) -> StorageResult<Vec<Project>>;
    fn tasks_by_project(&self, id: ProjectId) -> StorageResult<Vec<Task>>;
    fn tasks_by_workspace(&self, id: WorkspaceId) -> StorageResult<Vec<Task>>;

    /// Resolve on read so inherited settings follow changes to the workspace.
    fn project_params(&self, id: ProjectId) -> StorageResult<Option<WorkspaceParams>> {
        let Some(project) = self.project(id)? else {
            return Ok(None);
        };
        match project.params {
            ParamOverride::Custom(params) => Ok(Some(params)),
            ParamOverride::Inherit => Ok(self.workspace(project.workspace_id)?.map(|w| w.params)),
        }
    }

    fn task_params(&self, id: TaskId) -> StorageResult<Option<WorkspaceParams>> {
        let Some(task) = self.task(id)? else {
            return Ok(None);
        };
        match task.params {
            ParamOverride::Custom(params) => Ok(Some(params)),
            ParamOverride::Inherit => self.project_params(task.project_id),
        }
    }

    fn set_params(
        &mut self,
        item: ItemId,
        params: ParamOverride<WorkspaceParams>,
    ) -> StorageResult<()>;

    fn rename(&mut self, item: ItemId, title: &str) -> StorageResult<()>;

    fn create_workspace(&mut self, title: &str) -> StorageResult<WorkspaceId>;
    fn create_project(
        &mut self,
        workspace_id: WorkspaceId,
        title: &str,
    ) -> StorageResult<ProjectId>;
    /// Close this task's active period and archive it in a single transaction.
    /// Repeating completion preserves the original timestamp and working day.
    fn complete_task(&mut self, id: TaskId, at: DateTime<Local>) -> StorageResult<()> {
        self.complete_task_stopping_at(id, at, at)
    }

    /// A rollover conflict may require stopping before the actual completion time.
    fn complete_task_stopping_at(
        &mut self,
        id: TaskId,
        at: DateTime<Local>,
        stop: DateTime<Local>,
    ) -> StorageResult<()>;
    fn create_task(&mut self, project_id: ProjectId, title: &str) -> StorageResult<TaskId>;

    /// Includes archived tasks. Return rows in day and start-time order.
    fn work_times(&self, filter: WorkTimeFilter) -> StorageResult<Vec<WorkTimeRecord>>;

    /// Visit periods chronologically without retaining the whole history for a report.
    fn visit_periods(
        &self,
        filter: WorkTimeFilter,
        visit: &mut dyn FnMut(NaiveDate, WorkTime) -> StorageResult<()>,
    ) -> StorageResult<()> {
        for row in self.work_times(filter)? {
            visit(row.day, row.period)?;
        }
        Ok(())
    }

    /// Dates with work periods or dated task completions, inclusive.
    fn activity_days(
        &self,
        from: NaiveDate,
        to: NaiveDate,
    ) -> StorageResult<std::collections::BTreeSet<NaiveDate>>;

    /// Counts by recorded working day, inclusive. Omits zero counts and undated archives.
    fn completed_tasks_by_day(
        &self,
        filter: WorkTimeFilter,
    ) -> StorageResult<std::collections::BTreeMap<NaiveDate, u32>>;
    fn active_work_time(&self) -> StorageResult<Option<WorkTime>>;
    /// There can be only one open period across all dates, including unassigned work.
    fn start_work_time(
        &mut self,
        task: Option<TaskId>,
        at: DateTime<Local>,
    ) -> StorageResult<WorkTimeId>;
    fn finish_work_time(&mut self, id: WorkTimeId, at: DateTime<Local>) -> StorageResult<()>;
    /// Save a confirmed timer tick, splitting at local midnight and returning the current ID.
    fn checkpoint_work_time(
        &mut self,
        id: WorkTimeId,
        at: DateTime<Local>,
    ) -> StorageResult<WorkTimeId>;

    fn day(&self, date: NaiveDate) -> StorageResult<Option<WorkDay>>;

    fn today(&self) -> StorageResult<Option<WorkDay>> {
        self.day(
            self.settings()
                .day(chrono::Utc::now())
                .ok_or(StorageError::InvalidDay)?
                .date,
        )
    }
}
