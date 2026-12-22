use super::timeline::TimelineViewModel;
use super::timeline_entries::TimelineEntriesViewModel;
use crate::core::storage::{Storage, StorageError};
use crate::model::workspace::{
    Project, ProjectId, Task, TaskId, Workspace, WorkspaceId, WorkspaceParams,
};
use crate::model::worktime::{WorkTime, WorkTimeError};
use chrono::{DateTime, Local, NaiveDate};

#[derive(Debug)]
#[expect(
    dead_code,
    reason = "The UI currently logs the inner errors through Debug"
)]
pub enum TimerError {
    Storage(StorageError),
    Period(WorkTimeError),
    InvalidDay,
}

struct Timer {
    started: DateTime<Local>,
    last_tick: DateTime<Local>,
}

#[derive(Default)]
pub struct TodayViewModel {
    pub timeline: TimelineViewModel,
    pub entries: TimelineEntriesViewModel,
    timer: Option<Timer>,
}

impl TodayViewModel {
    pub fn is_timer_running(&self) -> bool {
        self.timer.is_some()
    }

    pub fn last_tick(&self) -> Option<DateTime<Local>> {
        self.timer.as_ref().map(|timer| timer.last_tick)
    }

    pub fn running_task(&self, storage: &dyn Storage) -> Option<TaskId> {
        let day = storage.day(self.last_tick()?.date_naive())?;
        day.work_times()
            .iter()
            .rev()
            .find(|period| period.is_running())
            .map(WorkTime::task_id)
    }

    pub fn elapsed(&self) -> Option<chrono::Duration> {
        self.timer
            .as_ref()
            .map(|timer| (timer.last_tick - timer.started).max(chrono::Duration::zero()))
    }

    pub fn toggle_timer(
        &mut self,
        storage: &mut dyn Storage,
        selected_task: TaskId,
        now: DateTime<Local>,
    ) -> Result<(), TimerError> {
        if self.is_timer_running() {
            return self.stop_timer(storage, now);
        }
        if selected_task == TaskId::UNASSIGNED {
            ensure_unassigned_task(storage).map_err(TimerError::Storage)?;
        } else {
            let task = storage.task(selected_task).ok_or(TimerError::Storage(
                StorageError::MissingTask(selected_task),
            ))?;
            if task.completed {
                return Err(TimerError::Storage(StorageError::CompletedTask(
                    selected_task,
                )));
            }
        }
        Self::start_period(storage, selected_task, now);
        self.timer = Some(Timer {
            started: now,
            last_tick: now,
        });
        self.timeline.select_time(now.time());
        Ok(())
    }

    pub fn stop_timer(
        &mut self,
        storage: &mut dyn Storage,
        now: DateTime<Local>,
    ) -> Result<(), TimerError> {
        if self.is_timer_running() {
            self.follow_clock(storage, now)?;
            Self::end_period(storage, now.date_naive(), now)?;
            self.timer = None;
        }
        Ok(())
    }

    fn start_period(storage: &mut dyn Storage, task: TaskId, at: DateTime<Local>) {
        let date = at.date_naive();
        storage
            .day_mut(date)
            .add_work_time(WorkTime::start_at(task, at.to_utc()));
    }

    fn end_period(
        storage: &mut dyn Storage,
        date: NaiveDate,
        at: DateTime<Local>,
    ) -> Result<TaskId, TimerError> {
        storage
            .day_mut(date)
            .end_active(at.to_utc())
            .map_err(TimerError::Period)
    }

    pub fn follow_clock(
        &mut self,
        storage: &mut dyn Storage,
        now: DateTime<Local>,
    ) -> Result<(), TimerError> {
        let Some(timer) = &mut self.timer else {
            return Ok(());
        };
        let mut date = timer.last_tick.date_naive();
        if now.date_naive() < date {
            return Err(TimerError::InvalidDay);
        }
        // A sleeping computer can miss several local midnights.
        while date < now.date_naive() {
            date = date.succ_opt().ok_or(TimerError::InvalidDay)?;
            let Some(boundary) = start_of_day(date) else {
                continue;
            };
            let task = Self::end_period(storage, timer.last_tick.date_naive(), boundary)?;
            Self::start_period(storage, task, boundary);
            timer.last_tick = boundary;
        }
        self.timeline.select_time(now.time());
        timer.last_tick = now;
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

pub(crate) fn ensure_unassigned_task(storage: &mut dyn Storage) -> Result<(), StorageError> {
    if storage.task(TaskId::UNASSIGNED).is_some() {
        return Ok(());
    }
    let workspace_id = WorkspaceId(0);
    let project_id = ProjectId(0);
    if storage.workspace(workspace_id).is_none() {
        storage.save_workspace(Workspace {
            id: workspace_id,
            title: "Default".into(),
            params: WorkspaceParams::default(),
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
        id: TaskId::UNASSIGNED,
        project_id,
        title: "Unassigned".into(),
        description: String::new(),
        completed: false,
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
        assert_eq!(storage.task_path(TaskId::UNASSIGNED), None);
        vm.toggle_timer(&mut storage, TaskId::UNASSIGNED, start)
            .unwrap();
        assert_eq!(
            storage.task_path(TaskId::UNASSIGNED),
            Some(["Default", "Default", "Unassigned"])
        );
        assert_eq!(vm.timeline.selected_minute(), 555);
        assert_eq!(
            storage.task_params(TaskId::UNASSIGNED),
            Some(&WorkspaceParams::default())
        );
        vm.follow_clock(&mut storage, start + Duration::minutes(1))
            .unwrap();
        assert_eq!(vm.timeline.selected_minute(), 556);
        let stop = start + Duration::minutes(2);
        vm.toggle_timer(&mut storage, TaskId::UNASSIGNED, stop)
            .unwrap();
        assert_eq!(
            storage.task_path(TaskId::UNASSIGNED),
            Some(["Default", "Default", "Unassigned"])
        );
        vm.follow_clock(&mut storage, stop + Duration::minutes(5))
            .unwrap();
        assert_eq!(vm.timeline.selected_minute(), 557);
        vm.toggle_timer(
            &mut storage,
            TaskId::UNASSIGNED,
            stop + Duration::minutes(6),
        )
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
        vm.toggle_timer(&mut storage, TaskId::UNASSIGNED, start)
            .unwrap();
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
        assert_eq!(vm.elapsed(), Some(now - start));
        vm.toggle_timer(&mut storage, TaskId::UNASSIGNED, now)
            .unwrap();
        assert_eq!(
            storage.day(next.date_naive()).unwrap().work_times()[0].duration(),
            Duration::minutes(3)
        );
    }
}
