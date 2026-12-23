use super::{ProjectId, TaskId, WorkspaceId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemId {
    Workspace(WorkspaceId),
    Project(ProjectId),
    Task(TaskId),
}
