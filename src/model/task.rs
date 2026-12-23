use super::{ParamOverride, ProjectId, WorkspaceParams};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub i64);

#[derive(Clone)]
pub struct Task {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub title: String,
    #[expect(dead_code, reason = "Task details are not yet displayed")]
    pub description: String,
    pub completed: bool,

    pub params: ParamOverride<WorkspaceParams>,
}
