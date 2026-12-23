use crate::model::workspace::{
    ItemId, ParamOverride, Project, ProjectId, Task, TaskId, Workspace, WorkspaceId,
    WorkspaceParams,
};
use crate::model::worktime::{WorkDay, WorkTimeId};
use chrono::{Local, NaiveDate};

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
    IdExhausted,
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::MissingWorkspace(_) => "Workspace not found.",
            Self::MissingProject(_) => "Project not found.",
            Self::MissingTask(_) => "Task not found.",
            Self::CompletedTask(_) => "This task is already completed.",
            Self::EmptyTitle => "Enter a name.",
            Self::WorkspaceCannotInherit => "A workspace needs its own rate.",
            Self::InvalidRate => "Enter a nonnegative rate with up to 2 decimal places.",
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
    /// Storage initialization
    fn new() -> Self
    where
        Self: Sized;

    fn workspace(&self, id: WorkspaceId) -> Option<&Workspace>;
    fn project(&self, id: ProjectId) -> Option<&Project>;
    fn task(&self, id: TaskId) -> Option<&Task>;

    fn task_path(&self, id: TaskId) -> Option<[&str; 3]> {
        let task = self.task(id)?;
        let project = self.project(task.project_id)?;
        let workspace = self.workspace(project.workspace_id)?;
        Some([&workspace.title, &project.title, &task.title])
    }

    // Collection order is unspecified. Unknown parents yield empty collections.
    fn workspaces(&self) -> Vec<&Workspace>;
    fn projects_by_workspace(&self, id: WorkspaceId) -> Vec<&Project>;
    fn tasks_by_project(&self, id: ProjectId) -> Vec<&Task>;
    fn tasks_by_workspace(&self, id: WorkspaceId) -> Vec<&Task>;

    /// Resolve on read so inherited settings follow changes to the workspace.
    fn project_params(&self, id: ProjectId) -> Option<&WorkspaceParams> {
        let project = self.project(id)?;
        match &project.params {
            ParamOverride::Custom(params) => Some(params),
            ParamOverride::Inherit => Some(&self.workspace(project.workspace_id)?.params),
        }
    }

    fn task_params(&self, id: TaskId) -> Option<&WorkspaceParams> {
        let task = self.task(id)?;
        match &task.params {
            ParamOverride::Custom(params) => Some(params),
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
    fn complete_task(&mut self, id: TaskId) -> StorageResult<()>;
    fn create_task(&mut self, project_id: ProjectId, title: &str) -> StorageResult<TaskId>;

    fn next_work_time_id(&mut self) -> StorageResult<WorkTimeId>;

    fn day(&self, date: NaiveDate) -> Option<&WorkDay>;
    fn day_mut(&mut self, date: NaiveDate) -> &mut WorkDay;

    fn today(&self) -> Option<&WorkDay> {
        self.day(Local::now().date_naive())
    }

    fn today_mut(&mut self) -> &mut WorkDay {
        self.day_mut(Local::now().date_naive())
    }
}
