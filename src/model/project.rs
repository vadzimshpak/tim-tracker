use super::{ParamOverride, WorkspaceId, WorkspaceParams};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub i64);

#[derive(Clone)]
pub struct Project {
    pub id: ProjectId,
    pub workspace_id: WorkspaceId,
    pub title: String,

    pub params: ParamOverride<WorkspaceParams>,
}
