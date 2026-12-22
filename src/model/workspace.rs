#![expect(
    dead_code,
    reason = "Workspace settings and task details await UI support"
)]

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkspaceId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub u64);

impl TaskId {
    pub const UNASSIGNED: Self = Self(0);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemId {
    Workspace(WorkspaceId),
    Project(ProjectId),
    Task(TaskId),
}

pub enum Currency {
    Usd,
}

pub struct WorkspaceParams {
    rate: f64,
    currency: Currency,
}

impl WorkspaceParams {
    pub fn new(rate: f64, currency: Currency) -> Self {
        Self { rate, currency }
    }

    pub fn rate(&self) -> f64 {
        self.rate
    }

    pub fn currency(&self) -> &Currency {
        &self.currency
    }
}

#[derive(Default)]
pub enum ParamOverride<T> {
    #[default]
    Inherit,
    Custom(T),
}

pub struct Workspace {
    pub id: WorkspaceId,
    pub title: String,
    pub params: WorkspaceParams,
}

pub struct Project {
    pub id: ProjectId,
    pub workspace_id: WorkspaceId,
    pub title: String,

    pub params: ParamOverride<WorkspaceParams>,
}

pub struct Task {
    pub id: TaskId,
    pub project_id: ProjectId,
    pub title: String,
    pub description: String,

    pub params: ParamOverride<WorkspaceParams>,
}
