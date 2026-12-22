use super::timeline::TimelineViewModel;
use super::timeline_entries::TimelineEntriesViewModel;
use crate::core::storage::{Storage, StorageError};
use crate::model::workspace::{
    Currency, Project, ProjectId, Task, TaskId, Workspace, WorkspaceId, WorkspaceParams,
};
use crate::model::worktime::{WorkTime, WorkTimeError};
use chrono::{DateTime, Local, NaiveDate};

// Reserve zero for the built-in task until the user can choose a project.
const TIMER_TASK: TaskId = TaskId(0);

#[derive(Debug)]
pub enum TimerError {
    Storage(StorageError),
    Period(WorkTimeError),
    InvalidDay,
}

#[derive(Default)]
pub struct TodayViewModel {
    pub timeline: TimelineViewModel,
    pub entries: TimelineEntriesViewModel,
    last_tick: Option<DateTime<Local>>,
}

impl TodayViewModel {
    pub fn is_timer_running(&self) -> bool {
        self.last_tick.is_some()
    }

    pub fn last_tick(&self) -> Option<DateTime<Local>> {
        self.last_tick
    }

    pub fn toggle_timer(
        &mut self,
        storage: &mut dyn Storage,
        now: DateTime<Local>,
    ) -> Result<(), TimerError> {
        if self.is_timer_running() {
            self.follow_clock(storage, now)?;
            self.end_period(storage, now)?;
        } else {
            ensure_timer_task(storage).map_err(TimerError::Storage)?;
            self.start_period(storage, TIMER_TASK, now);
        }
        self.timeline.select_time(now.time());
        Ok(())
    }

    fn start_period(&mut self, storage: &mut dyn Storage, task: TaskId, at: DateTime<Local>) {
        let date = at.date_naive();
        storage
            .day_mut(date)
            .add_work_time(WorkTime::start_at(task, at.to_utc()));
        self.last_tick = Some(at);
    }

    fn end_period(
        &mut self,
        storage: &mut dyn Storage,
        at: DateTime<Local>,
    ) -> Result<TaskId, TimerError> {
        let date = self.last_tick.ok_or(TimerError::InvalidDay)?.date_naive();
        let task = storage
            .day_mut(date)
            .end_active(at.to_utc())
            .map_err(TimerError::Period)?;
        self.last_tick = None;
        Ok(task)
    }

    pub fn follow_clock(
        &mut self,
        storage: &mut dyn Storage,
        now: DateTime<Local>,
    ) -> Result<(), TimerError> {
        let Some(last) = self.last_tick else {
            return Ok(());
        };
        let mut date = last.date_naive();
        if now.date_naive() < date {
            return Err(TimerError::InvalidDay);
        }
        // A sleeping computer can miss several local midnights.
        while date < now.date_naive() {
            date = date.succ_opt().ok_or(TimerError::InvalidDay)?;
            let Some(boundary) = start_of_day(date) else {
                continue;
            };
            let task = self.end_period(storage, boundary)?;
            self.start_period(storage, task, boundary);
        }
        self.timeline.select_time(now.time());
        self.last_tick = Some(now);
        Ok(())
    }
}

fn start_of_day(date: NaiveDate) -> Option<DateTime<Local>> {
    // In some time zones a clock change skips midnight or repeats it.
    (0..1440).find_map(|minute| {
        date.and_hms_opt(minute / 60, minute % 60, 0)?
            .and_local_timezone(Local)
            .earliest()
    })
}

fn ensure_timer_task(storage: &mut dyn Storage) -> Result<(), StorageError> {
    if storage.task(TIMER_TASK).is_some() {
        return Ok(());
    }
    let workspace_id = WorkspaceId(0);
    let project_id = ProjectId(0);
    if storage.workspace(workspace_id).is_none() {
        storage.save_workspace(Workspace {
            id: workspace_id,
            title: "Default".into(),
            params: WorkspaceParams::new(0.0, Currency::USD),
        });
    }
    if storage.project(project_id).is_none() {
        storage.save_project(Project {
            id: project_id,
            workspace_id,
            title: "Default".into(),
            params: Default::default(),
        })?;
    }
    storage.save_task(Task {
        id: TIMER_TASK,
        project_id,
        title: "Без задачи".into(),
        description: String::new(),
        params: Default::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::memory::MemoryStorage;
    use chrono::{Duration, TimeZone};

    #[test]
    fn timer_follows_clock_then_stays_at_stop_and_reuses_task() {
        let mut vm = TodayViewModel::default();
        let mut storage = MemoryStorage::new();
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 15, 20).unwrap();
        vm.toggle_timer(&mut storage, start).unwrap();
        assert_eq!(vm.timeline.selected_minute(), 555);
        vm.follow_clock(&mut storage, start + Duration::minutes(1))
            .unwrap();
        assert_eq!(vm.timeline.selected_minute(), 556);
        let stop = start + Duration::minutes(2);
        vm.toggle_timer(&mut storage, stop).unwrap();
        vm.follow_clock(&mut storage, stop + Duration::minutes(5))
            .unwrap();
        assert_eq!(vm.timeline.selected_minute(), 557);
        vm.toggle_timer(&mut storage, stop + Duration::minutes(6))
            .unwrap();
        let periods = storage.day(start.date_naive()).unwrap().work_times();
        assert_eq!(periods.len(), 2);
        assert_eq!(periods[0].duration(), Duration::minutes(2));
        assert_eq!(periods[0].task_id(), periods[1].task_id());
        assert!(periods[1].is_running());
    }

    #[test]
    fn late_tick_splits_periods_at_every_local_midnight() {
        let mut vm = TodayViewModel::default();
        let mut storage = MemoryStorage::new();
        let start = Local.with_ymd_and_hms(2026, 12, 31, 23, 58, 0).unwrap();
        let midnight = Local.with_ymd_and_hms(2027, 1, 1, 0, 0, 0).unwrap();
        let next = Local.with_ymd_and_hms(2027, 1, 2, 0, 0, 0).unwrap();
        let now = next + Duration::minutes(3);
        vm.toggle_timer(&mut storage, start).unwrap();
        vm.follow_clock(&mut storage, now).unwrap();
        vm.follow_clock(&mut storage, now).unwrap();
        let first = &storage.day(start.date_naive()).unwrap().work_times()[0];
        let middle = &storage.day(midnight.date_naive()).unwrap().work_times()[0];
        let current = storage.day(next.date_naive()).unwrap().work_times();
        assert_eq!(first.ended_at(), Some(midnight.to_utc()));
        assert_eq!(middle.started_at(), midnight.to_utc());
        assert_eq!(middle.ended_at(), Some(next.to_utc()));
        assert_eq!(current.len(), 1);
        assert_eq!(current[0].started_at(), next.to_utc());
        assert!(current[0].is_running());
        assert_eq!(vm.timeline.selected_minute(), 3);
        vm.toggle_timer(&mut storage, now).unwrap();
        assert_eq!(
            storage.day(next.date_naive()).unwrap().work_times()[0].duration(),
            Duration::minutes(3)
        );
    }
}
