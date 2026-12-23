use super::WorkspaceParams;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkspaceId(pub i64);

#[derive(Clone)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub title: String,
    pub params: WorkspaceParams,
}
