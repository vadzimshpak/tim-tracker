use crate::model::money::{Currency, Money};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkspaceId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TaskId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemId {
    Workspace(WorkspaceId),
    Project(ProjectId),
    Task(TaskId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkspaceParams {
    pub hourly_rate: Money,
}

impl Default for WorkspaceParams {
    fn default() -> Self {
        Self {
            hourly_rate: Money::from_cents(2000, Currency::Usd),
        }
    }
}

impl WorkspaceParams {
    pub fn parse_rate(input: &str, currency: Currency) -> Option<Self> {
        Some(Self {
            hourly_rate: Money::parse_rate(input, currency)?,
        })
    }
}

#[derive(Clone, Default)]
pub enum ParamOverride<T> {
    #[default]
    Inherit,
    Custom(T),
}

impl<T: Copy> ParamOverride<T> {
    pub fn resolve(&self, parent: T) -> T {
        self.custom().unwrap_or(parent)
    }

    pub fn custom(&self) -> Option<T> {
        match self {
            Self::Inherit => None,
            Self::Custom(value) => Some(*value),
        }
    }
}

#[derive(Clone)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub title: String,
    pub params: WorkspaceParams,
}

#[derive(Clone)]
pub struct Project {
    pub id: ProjectId,
    pub workspace_id: WorkspaceId,
    pub title: String,

    pub params: ParamOverride<WorkspaceParams>,
}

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
