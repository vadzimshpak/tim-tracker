use crate::model::workspace::{
    ItemId, ParamOverride, Project, ProjectId, Task, TaskId, Workspace, WorkspaceId,
    WorkspaceParams,
};
use crate::model::worktime::WorkDay;
use chrono::{Local, NaiveDate};

#[derive(Debug, PartialEq, Eq)]
pub enum StorageError {
    MissingWorkspace(WorkspaceId),
    MissingProject(ProjectId),
    MissingTask(TaskId),
    CompletedTask(TaskId),
    UnassignedTask,
    EmptyTitle,
    WorkspaceCannotInherit,
    InvalidRate,
    IdExhausted,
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
    ) -> Result<(), StorageError>;

    fn rename(&mut self, item: ItemId, title: &str) -> Result<(), StorageError>;

    fn save_workspace(&mut self, workspace: Workspace);
    fn save_project(&mut self, project: Project) -> Result<(), StorageError>;
    fn complete_task(&mut self, id: TaskId) -> Result<(), StorageError>;
    fn save_task(&mut self, task: Task) -> Result<(), StorageError>;

    fn day(&self, date: NaiveDate) -> Option<&WorkDay>;
    fn day_mut(&mut self, date: NaiveDate) -> &mut WorkDay;

    fn today(&self) -> Option<&WorkDay> {
        self.day(Local::now().date_naive())
    }

    fn today_mut(&mut self) -> &mut WorkDay {
        self.day_mut(Local::now().date_naive())
    }
}
