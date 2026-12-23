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
    pub status: TaskStatus,

    pub params: ParamOverride<WorkspaceParams>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    Active,
    Completed {
        at: chrono::DateTime<chrono::Utc>,
        day: chrono::NaiveDate,
    },
    /// Archived before the app recorded completion dates.
    LegacyCompleted,
}

impl Task {
    pub fn is_completed(&self) -> bool {
        !matches!(self.status, TaskStatus::Active)
    }
}
