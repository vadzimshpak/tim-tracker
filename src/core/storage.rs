use crate::model::workspace::{
    ParamOverride, Project, ProjectId, Task, TaskId, Workspace, WorkspaceId, WorkspaceParams,
};
use crate::model::worktime::WorkDay;

#[derive(Debug, PartialEq, Eq)]
pub enum StorageError {
    MissingWorkspace(WorkspaceId),
    MissingProject(ProjectId),
}

pub trait Storage {
    /// Storage initialization
    fn new() -> Self
    where
        Self: Sized;

    fn workspace(&self, id: WorkspaceId) -> Option<&Workspace>;
    fn project(&self, id: ProjectId) -> Option<&Project>;
    fn task(&self, id: TaskId) -> Option<&Task>;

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

    fn save_workspace(&mut self, workspace: Workspace);
    fn save_project(&mut self, project: Project) -> Result<(), StorageError>;
    fn save_task(&mut self, task: Task) -> Result<(), StorageError>;

    /// Reads the current local day without creating an empty record.
    fn today(&self) -> Option<&WorkDay>;

    /// Creates the current local day on first write.
    fn today_mut(&mut self) -> &mut WorkDay;
}
