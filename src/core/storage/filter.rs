use crate::model::workspace::{ProjectId, TaskId, WorkspaceId};
use chrono::NaiveDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Reports will expose scopes beyond today's full list"
    )
)]
pub enum WorkTimeScope {
    All,
    Workspace(WorkspaceId),
    Project(ProjectId),
    Task(TaskId),
    Unassigned,
}

/// Both local calendar dates are inclusive.
#[derive(Clone, Copy, Debug)]
pub struct WorkTimeFilter {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub scope: WorkTimeScope,
}

impl WorkTimeFilter {
    pub fn day(date: NaiveDate) -> Self {
        Self {
            from: date,
            to: date,
            scope: WorkTimeScope::All,
        }
    }
}
