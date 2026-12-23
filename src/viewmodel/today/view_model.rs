use super::timeline::TimelineViewModel;
use super::timeline_entries::TimelineEntriesViewModel;
use crate::core::calendar::next_day_start;
use crate::core::storage::{Storage, StorageError};
use crate::model::workspace::TaskId;
use crate::model::worktime::{TaskSnapshot, WorkDay, WorkDayError, WorkTime};
use chrono::{DateTime, Local, NaiveDate};
use std::time::Instant;

#[derive(Clone, Copy)]
pub(crate) struct ClockReading {
    pub wall: DateTime<Local>,
    pub monotonic: Instant,
}

impl ClockReading {
    pub fn now() -> Self {
        Self {
            wall: Local::now(),
            monotonic: Instant::now(),
        }
    }

    fn drift_exceeds_limit(self, start: Self) -> bool {
        const LIMIT: chrono::Duration = chrono::Duration::seconds(5);
        let elapsed = self.monotonic.duration_since(start.monotonic);
        let Ok(elapsed) = chrono::Duration::from_std(elapsed) else {
            return true;
        };
        ((self.wall - start.wall) - elapsed).abs() > LIMIT
    }
}

#[derive(Debug)]
pub enum TimerError {
    Storage(StorageError),
    Day(WorkDayError),
    InvalidDay,
    ClockChanged,
}

struct Timer {
    task: Option<TaskId>,
    started: ClockReading,
    last_tick: DateTime<Local>,
}

#[derive(Default)]
pub struct TodayViewModel {
    pub timeline: TimelineViewModel,
    pub entries: TimelineEntriesViewModel,
    current_date: Option<NaiveDate>,
    timer: Option<Timer>,
}

impl TodayViewModel {
    /// The first poll also needs to schedule the next local midnight.
    pub fn update_date(&mut self, date: NaiveDate) -> bool {
        self.current_date.replace(date) != Some(date)
    }

    pub fn is_timer_running(&self) -> bool {
        self.timer.is_some()
    }

    pub fn last_tick(&self) -> Option<DateTime<Local>> {
        self.timer.as_ref().map(|timer| timer.last_tick)
    }

    pub fn running_task(&self) -> Option<TaskId> {
        self.timer.as_ref()?.task
    }

    pub fn elapsed(&self) -> Option<chrono::Duration> {
        self.timer
            .as_ref()
            .map(|timer| (timer.last_tick - timer.started.wall).max(chrono::Duration::zero()))
    }

    pub fn toggle_timer(
        &mut self,
        storage: &mut dyn Storage,
        selected_task: Option<TaskId>,
        clock: ClockReading,
    ) -> Result<(), TimerError> {
        if self.is_timer_running() {
            return self.stop_timer(storage, clock);
        }
        let snapshot = if let Some(id) = selected_task {
            let task = storage
                .task(id)
                .map_err(TimerError::Storage)?
                .ok_or(TimerError::Storage(StorageError::MissingTask(id)))?;
            if task.completed {
                return Err(TimerError::Storage(StorageError::CompletedTask(id)));
            }
            let params = storage
                .task_params(id)
                .map_err(TimerError::Storage)?
                .ok_or(TimerError::Storage(StorageError::MissingProject(
                    task.project_id,
                )))?;
            Some(TaskSnapshot {
                id,
                hourly_rate: params.hourly_rate,
            })
        } else {
            None
        };
        let now = clock.wall;
        let id = storage.next_work_time_id().map_err(TimerError::Storage)?;
        storage
            .day_mut(now.date_naive())
            .add_work_time(WorkTime::start_at(id, snapshot, now.to_utc()))
            .map_err(TimerError::Day)?;
        self.timer = Some(Timer {
            task: selected_task,
            started: clock,
            last_tick: now,
        });
        self.timeline.select_time(now.time());
        Ok(())
    }

    pub fn stop_timer(
        &mut self,
        storage: &mut dyn Storage,
        clock: ClockReading,
    ) -> Result<(), TimerError> {
        self.follow_clock(storage, clock)?;
        self.finish_at_last_tick(storage)
    }

    fn finish_at_last_tick(&mut self, storage: &mut dyn Storage) -> Result<(), TimerError> {
        if let Some(last) = self.last_tick() {
            storage
                .day_mut(last.date_naive())
                .end_active(last.to_utc())
                .map_err(TimerError::Day)?;
            self.timer = None;
        }
        Ok(())
    }

    fn split_days(
        storage: &mut dyn Storage,
        from: NaiveDate,
        to: NaiveDate,
    ) -> Result<(), TimerError> {
        // Validate every affected day before committing any changes to storage.
        let mut day = storage
            .day(from)
            .map_err(TimerError::Storage)?
            .ok_or(TimerError::InvalidDay)?;
        let mut finished = Vec::new();
        while day.date() < to {
            let boundary = next_day_start(day.date()).ok_or(TimerError::InvalidDay)?;
            let task = day.end_active(boundary.to_utc()).map_err(TimerError::Day)?;
            finished.push(day);
            let date = boundary.date_naive();
            day = storage
                .day(date)
                .map_err(TimerError::Storage)?
                .unwrap_or_else(|| WorkDay::new(date));
            day.add_work_time(WorkTime::start_at(
                storage.next_work_time_id().map_err(TimerError::Storage)?,
                task,
                boundary.to_utc(),
            ))
            .map_err(TimerError::Day)?;
        }
        finished.push(day);
        for day in finished {
            let date = day.date();
            *storage.day_mut(date) = day;
        }
        Ok(())
    }

    pub fn follow_clock(
        &mut self,
        storage: &mut dyn Storage,
        clock: ClockReading,
    ) -> Result<(), TimerError> {
        let Some(timer) = &mut self.timer else {
            return Ok(());
        };
        let now = clock.wall;
        let date = timer.last_tick.date_naive();
        // Validate before splitting days so a clock jump cannot create phantom periods.
        if clock.drift_exceeds_limit(timer.started) || now.date_naive() < date {
            self.finish_at_last_tick(storage)?;
            return Err(TimerError::ClockChanged);
        }
        // Small backwards corrections must never shorten an accepted period.
        if now < timer.last_tick {
            return Ok(());
        }
        if date < now.date_naive() {
            Self::split_days(storage, date, now.date_naive())?;
        }
        self.timeline.select_time(now.time());
        timer.last_tick = now;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::money::{Currency, Money};
    use crate::model::workspace::{ItemId, ParamOverride, ProjectId, WorkspaceId, WorkspaceParams};
    use crate::storage::memory::MemoryStorage;
    use crate::viewmodel::projects::ProjectLevel;
    use chrono::{Duration, TimeZone};

    fn simulated_clock(origin: DateTime<Local>) -> impl Fn(DateTime<Local>) -> ClockReading {
        let base = Instant::now();
        move |wall| ClockReading {
            wall,
            monotonic: base + (wall - origin).to_std().unwrap(),
        }
    }

    #[test]
    fn clock_jump_stops_at_last_tick_before_splitting_days() {
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 0, 0).unwrap();
        let clock = simulated_clock(start);
        let mut vm = TodayViewModel::default();
        let mut storage = storage_with_task();
        vm.toggle_timer(&mut storage, Some(TaskId(1)), clock(start))
            .unwrap();
        let last = start + Duration::minutes(30);
        vm.follow_clock(&mut storage, clock(last)).unwrap();
        let jump = ClockReading {
            wall: last + Duration::days(2),
            ..clock(last + Duration::seconds(1))
        };
        assert!(matches!(
            vm.follow_clock(&mut storage, jump),
            Err(TimerError::ClockChanged)
        ));
        assert!(!vm.is_timer_running());
        assert_eq!(vm.timeline.selected_minute(), 570);
        assert!(
            storage
                .day(start.date_naive().succ_opt().unwrap())
                .unwrap()
                .is_none()
        );
        let period_day = storage.day(start.date_naive()).unwrap().unwrap();
        let period = &period_day.work_times()[0];
        assert_eq!(period.ended_at(), Some(last.to_utc()));
        assert_eq!(
            period.earnings_at(jump.wall.to_utc()),
            Money::from_cents(1000, Currency::Usd)
        );
        vm.toggle_timer(&mut storage, None, jump).unwrap();
        assert!(vm.is_timer_running());
    }

    #[test]
    fn manual_stop_checks_backward_jumps_and_tolerates_five_seconds() {
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 0, 0).unwrap();
        let clock = simulated_clock(start);
        let mut vm = TodayViewModel::default();
        let mut storage = MemoryStorage::new();
        vm.toggle_timer(&mut storage, None, clock(start)).unwrap();
        let last = start + Duration::seconds(30);
        vm.follow_clock(
            &mut storage,
            ClockReading {
                wall: last,
                ..clock(last + Duration::seconds(5))
            },
        )
        .unwrap();
        let jump = ClockReading {
            wall: start - Duration::hours(1),
            ..clock(last + Duration::seconds(6))
        };
        assert!(matches!(
            vm.toggle_timer(&mut storage, None, jump),
            Err(TimerError::ClockChanged)
        ));
        assert!(!vm.is_timer_running());
        assert_eq!(
            storage
                .day(start.date_naive())
                .unwrap()
                .unwrap()
                .work_times()[0]
                .duration(),
            Duration::seconds(30)
        );
    }

    fn storage_with_task() -> MemoryStorage {
        let mut storage = MemoryStorage::new();
        for level in [
            ProjectLevel::Workspaces,
            ProjectLevel::Projects(WorkspaceId(1)),
            ProjectLevel::Tasks(ProjectId(1)),
        ] {
            level.add(&mut storage).unwrap();
        }
        storage
    }

    #[test]
    fn totals_include_live_and_finished_periods_only_for_today_by_currency() {
        use crate::viewmodel::today::{daily_duration, daily_totals};

        let mut vm = TodayViewModel::default();
        let mut storage = storage_with_task();
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 0, 0).unwrap();
        let clock = simulated_clock(start - Duration::days(1));
        let task = Some(TaskId(1));
        assert_eq!(daily_duration(&[]), Duration::zero());
        assert_eq!(daily_totals(&[]), [Money::from_cents(0, Currency::Usd)]);
        for at in [start - Duration::days(1), start, start + Duration::hours(1)] {
            vm.toggle_timer(&mut storage, task, clock(at)).unwrap();
            vm.stop_timer(&mut storage, clock(at + Duration::minutes(30)))
                .unwrap();
        }
        storage
            .set_params(
                ItemId::Task(TaskId(1)),
                ParamOverride::Custom(WorkspaceParams::parse_rate("36", Currency::Eur).unwrap()),
            )
            .unwrap();
        vm.toggle_timer(&mut storage, None, clock(start + Duration::minutes(95)))
            .unwrap();
        vm.stop_timer(&mut storage, clock(start + Duration::minutes(100)))
            .unwrap();
        let live = start + Duration::hours(2);
        vm.toggle_timer(&mut storage, task, clock(live)).unwrap();
        for seconds in [1, 2] {
            let now = live + Duration::seconds(seconds);
            let entries: Vec<_> = vm.entries.entries_at(&storage, now).unwrap();
            assert_eq!(
                daily_duration(&entries),
                Duration::minutes(65) + Duration::seconds(seconds)
            );
            let totals = daily_totals(&entries);
            assert_eq!(totals.len(), 2);
            assert_eq!(totals[0], Money::from_cents(2000, Currency::Usd));
            assert_eq!(totals[1], Money::from_cents(seconds as u64, Currency::Eur));
        }
    }

    #[test]
    fn daily_total_sums_rounded_periods_including_the_running_period() {
        use crate::viewmodel::today::daily_totals;
        let mut vm = TodayViewModel::default();
        let mut storage = storage_with_task();
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 0, 0).unwrap();
        let clock = simulated_clock(start);
        let task = Some(TaskId(1));
        vm.toggle_timer(&mut storage, task, clock(start)).unwrap();
        vm.stop_timer(&mut storage, clock(start + Duration::seconds(1)))
            .unwrap();
        vm.toggle_timer(&mut storage, task, clock(start + Duration::seconds(2)))
            .unwrap();
        let now = start + Duration::seconds(3);
        for running in [true, false] {
            if !running {
                vm.stop_timer(&mut storage, clock(now)).unwrap();
            }
            let entries: Vec<_> = vm.entries.entries_at(&storage, now).unwrap();
            assert_eq!(entries.len(), 2);
            assert!(
                entries
                    .iter()
                    .all(|e| e.earnings == Money::from_cents(1, Currency::Usd))
            );
            assert_eq!(
                daily_totals(&entries),
                [Money::from_cents(2, Currency::Usd)]
            );
        }
    }

    #[test]
    fn zero_rate_keeps_task_currency_without_extra_unassigned_dollars() {
        use crate::viewmodel::today::daily_totals;
        let mut vm = TodayViewModel::default();
        let mut storage = storage_with_task();
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 0, 0).unwrap();
        let clock = simulated_clock(start);
        vm.toggle_timer(&mut storage, None, clock(start)).unwrap();
        vm.stop_timer(&mut storage, clock(start + Duration::minutes(1)))
            .unwrap();
        storage
            .set_params(
                ItemId::Workspace(WorkspaceId(1)),
                ParamOverride::Custom(WorkspaceParams::parse_rate("0", Currency::Eur).unwrap()),
            )
            .unwrap();
        vm.toggle_timer(
            &mut storage,
            Some(TaskId(1)),
            clock(start + Duration::minutes(2)),
        )
        .unwrap();
        let entries: Vec<_> = vm
            .entries
            .entries_at(&storage, start + Duration::minutes(3))
            .unwrap();
        assert_eq!(entries[0].earnings, Money::ZERO_USD);
        assert_eq!(
            daily_totals(&entries),
            [Money::from_cents(0, Currency::Eur)]
        );
    }

    #[test]
    fn inherited_rate_and_currency_are_fixed_at_start() {
        let mut vm = TodayViewModel::default();
        let mut storage = storage_with_task();
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 0, 0).unwrap();
        let clock = simulated_clock(start);
        let task = Some(TaskId(1));
        vm.toggle_timer(&mut storage, task, clock(start)).unwrap();
        let new_rate = WorkspaceParams::parse_rate("42.5", Currency::Eur).unwrap();
        storage
            .set_params(
                ItemId::Workspace(WorkspaceId(1)),
                ParamOverride::Custom(new_rate),
            )
            .unwrap();

        let live = vm
            .entries
            .entries_at(&storage, start + Duration::minutes(15))
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        assert_eq!(
            live.parents,
            Some(["Workspace 1", "Project 1"].map(String::from))
        );
        assert_eq!(live.title, "Task 1");
        assert_eq!(
            live.hourly_rate,
            Some(Money::from_cents(2000, Currency::Usd))
        );
        assert_eq!(live.earnings, Money::from_cents(500, Currency::Usd));
        vm.stop_timer(&mut storage, clock(start + Duration::minutes(30)))
            .unwrap();
        vm.toggle_timer(&mut storage, task, clock(start + Duration::hours(1)))
            .unwrap();

        let mut entries = vm
            .entries
            .entries_at(&storage, start + Duration::minutes(90))
            .unwrap()
            .into_iter();
        let stopped = entries.next().unwrap();
        assert_eq!(
            stopped.hourly_rate,
            Some(WorkspaceParams::default().hourly_rate)
        );
        assert_eq!(stopped.earnings, Money::from_cents(1000, Currency::Usd));
        let restarted = entries.next().unwrap();
        assert_eq!(restarted.hourly_rate, Some(new_rate.hourly_rate));
        assert_eq!(restarted.earnings, Money::from_cents(2125, Currency::Eur));
    }

    #[test]
    fn timer_without_task_follows_clock_and_creates_no_workspace() {
        let mut vm = TodayViewModel::default();
        let mut storage = MemoryStorage::new();
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 15, 20).unwrap();
        let clock = simulated_clock(start);
        vm.toggle_timer(&mut storage, None, clock(start)).unwrap();
        assert!(storage.workspaces().unwrap().is_empty());
        assert_eq!(vm.timeline.selected_minute(), 555);
        vm.follow_clock(&mut storage, clock(start + Duration::minutes(1)))
            .unwrap();
        assert_eq!(vm.timeline.selected_minute(), 556);
        let entry = vm
            .entries
            .entries_at(&storage, start + Duration::minutes(1))
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        assert_eq!(entry.title, "No task");
        assert_eq!(entry.parents, None);
        assert_eq!(entry.hourly_rate, None);
        assert_eq!(entry.earnings, Money::from_cents(0, Currency::Usd));
        let stop = start + Duration::minutes(2);
        vm.toggle_timer(&mut storage, None, clock(stop)).unwrap();
        assert!(storage.workspaces().unwrap().is_empty());
        vm.follow_clock(&mut storage, clock(stop + Duration::minutes(5)))
            .unwrap();
        assert_eq!(vm.timeline.selected_minute(), 557);
        vm.toggle_timer(&mut storage, None, clock(stop + Duration::minutes(6)))
            .unwrap();
        let periods_day = storage.day(start.date_naive()).unwrap().unwrap();
        let periods = periods_day.work_times();
        assert_eq!(periods.len(), 2);
        assert_eq!(periods[0].duration(), Duration::minutes(2));
        assert!(periods.iter().all(|period| period.task_id().is_none()));
        assert!(periods[1].is_running());
    }

    #[test]
    fn conflicting_rollover_leaves_all_days_and_timer_unchanged() {
        let start = Local.with_ymd_and_hms(2026, 2, 10, 12, 0, 0).unwrap();
        let clock = simulated_clock(start);
        let later = start + Duration::days(2);
        let mut vm = TodayViewModel::default();
        let mut storage = MemoryStorage::new();
        vm.toggle_timer(&mut storage, None, clock(start)).unwrap();
        let id = storage.next_work_time_id().unwrap();
        let day = storage.day_mut(later.date_naive());
        day.add_work_time(WorkTime::start_at(id, None, later.to_utc()))
            .unwrap();
        day.end_active(later.to_utc() + Duration::minutes(1))
            .unwrap();
        assert!(matches!(
            vm.follow_clock(&mut storage, clock(later)),
            Err(TimerError::Day(WorkDayError::OverlappingPeriod))
        ));
        assert_eq!(vm.last_tick(), Some(start));
        assert!(
            storage
                .day(start.date_naive())
                .unwrap()
                .unwrap()
                .work_times()[0]
                .is_running()
        );
        assert!(
            storage
                .day(start.date_naive().succ_opt().unwrap())
                .unwrap()
                .is_none()
        );
        assert_eq!(
            storage
                .day(later.date_naive())
                .unwrap()
                .unwrap()
                .work_times()
                .len(),
            1
        );
    }

    #[test]
    fn stopping_exactly_at_midnight_keeps_only_the_previous_day() {
        let midnight = Local.with_ymd_and_hms(2026, 2, 11, 0, 0, 0).unwrap();
        let start = midnight - Duration::minutes(1);
        let clock = simulated_clock(start);
        let mut vm = TodayViewModel::default();
        let mut storage = MemoryStorage::new();
        vm.toggle_timer(&mut storage, None, clock(start)).unwrap();
        vm.stop_timer(&mut storage, clock(midnight)).unwrap();
        assert!(!vm.is_timer_running());
        assert!(
            storage
                .day(midnight.date_naive())
                .unwrap()
                .unwrap()
                .work_times()
                .is_empty()
        );
        assert_eq!(
            storage
                .day(start.date_naive())
                .unwrap()
                .unwrap()
                .work_times()[0]
                .duration(),
            Duration::minutes(1)
        );
    }

    #[test]
    fn late_tick_splits_periods_at_every_local_midnight() {
        let mut vm = TodayViewModel::default();
        let mut storage = storage_with_task();
        let start = Local.with_ymd_and_hms(2026, 12, 31, 23, 58, 0).unwrap();
        let clock = simulated_clock(start);
        let midnight = Local.with_ymd_and_hms(2027, 1, 1, 0, 0, 0).unwrap();
        let next = Local.with_ymd_and_hms(2027, 1, 2, 0, 0, 0).unwrap();
        let now = next + Duration::minutes(3);
        vm.toggle_timer(&mut storage, Some(TaskId(1)), clock(start))
            .unwrap();
        storage
            .set_params(
                ItemId::Task(TaskId(1)),
                ParamOverride::Custom(WorkspaceParams::parse_rate("12", Currency::Gbp).unwrap()),
            )
            .unwrap();
        vm.follow_clock(&mut storage, clock(now)).unwrap();
        vm.follow_clock(&mut storage, clock(now)).unwrap();
        let first_day = storage.day(start.date_naive()).unwrap().unwrap();
        let first = &first_day.work_times()[0];
        let middle_day = storage.day(midnight.date_naive()).unwrap().unwrap();
        let middle = &middle_day.work_times()[0];
        let current_day = storage.day(next.date_naive()).unwrap().unwrap();
        let current = current_day.work_times();
        for period in [first, middle, &current[0]] {
            assert_eq!(period.task_id(), Some(TaskId(1)));
            assert_eq!(
                period.hourly_rate(),
                Some(WorkspaceParams::default().hourly_rate)
            );
        }
        assert_eq!(first.ended_at(), Some(midnight.to_utc()));
        assert_ne!(first.id, middle.id);
        assert_ne!(middle.id, current[0].id);
        assert_eq!(middle.started_at(), midnight.to_utc());
        assert_eq!(middle.ended_at(), Some(next.to_utc()));
        assert_eq!(current.len(), 1);
        assert_eq!(current[0].started_at(), next.to_utc());
        assert!(current[0].is_running());
        assert_eq!(vm.timeline.selected_minute(), 3);
        assert_eq!(vm.elapsed(), Some(now - start));
        vm.toggle_timer(&mut storage, None, clock(now)).unwrap();
        assert_eq!(
            storage
                .day(next.date_naive())
                .unwrap()
                .unwrap()
                .work_times()[0]
                .duration(),
            Duration::minutes(3)
        );
    }
}
