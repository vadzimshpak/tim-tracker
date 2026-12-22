use crate::model::workspace::{Project, ProjectId, Task, TaskId, Workspace, WorkspaceId};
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

    fn save_workspace(&mut self, workspace: Workspace);
    fn save_project(&mut self, project: Project) -> Result<(), StorageError>;
    fn save_task(&mut self, task: Task) -> Result<(), StorageError>;

    /// Reads the current local day without creating an empty record.
    fn today(&self) -> Option<&WorkDay>;

    /// Creates the current local day on first write.
    fn today_mut(&mut self) -> &mut WorkDay;
}
