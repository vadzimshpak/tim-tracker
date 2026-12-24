use super::timeline::TimelineViewModel;
use super::timeline_entries::TimelineEntriesViewModel;
use crate::core::storage::{Storage, StorageError};
use crate::model::{Money, TaskId, WorkTime, WorkTimeId};
use crate::viewmodel::LoadState;
use chrono::{DateTime, Local};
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

    ClockChanged,
    RolloverConflict,
}

#[derive(Clone, Copy)]
enum TimerAction {
    Tick,
    Stop,
    Complete(TaskId),
}

struct Timer {
    id: WorkTimeId,
    period: Option<WorkTime>,
    task: Option<TaskId>,
    started: ClockReading,
    last_tick: DateTime<Local>,
    saved_minute: u64,
}

#[derive(Default)]
pub struct TodayViewModel {
    pub timeline: TimelineViewModel,
    pub entries: LoadState<TimelineEntriesViewModel>,
    pub history: Option<chrono::NaiveDate>,
    pub calendar: Option<super::calendar::Calendar>,
    scheduled_day: Option<crate::core::calendar::DaySpan>,
    timer: Option<Timer>,
}

impl TodayViewModel {
    pub fn refresh_entries(&mut self, storage: &dyn Storage, now: DateTime<Local>) {
        self.calendar = None;
        self.entries = self.load_selected_day(storage, now).into();
    }

    fn load_selected_day(
        &mut self,
        storage: &dyn Storage,
        now: DateTime<Local>,
    ) -> crate::core::storage::StorageResult<TimelineEntriesViewModel> {
        let current = storage
            .settings()
            .day(now.to_utc())
            .ok_or(StorageError::InvalidDay)?;
        self.history = self.history.filter(|date| *date < current.date);
        let day = if let Some(date) = self.history {
            match storage.day(date)? {
                Some(saved) => saved.span,
                None => crate::core::calendar::DaySpan::new(date, current.zone)
                    .ok_or(StorageError::InvalidDay)?,
            }
        } else {
            current
        };
        let switched = self.timeline.day.is_none_or(|old| old != day);
        self.timeline.set_day(day);
        let entries = TimelineEntriesViewModel::load_day(storage, day.date, now)?;
        if self.history.is_none() && self.is_timer_running() {
            self.timeline.select_time(day, now.to_utc());
        } else if switched && let Some(first) = entries.items.first() {
            self.timeline
                .select_time(day, first.start.to_utc().max(day.start));
        }
        Ok(entries)
    }

    pub fn tick_entries(&mut self) {
        if let Some(now) = self.last_tick()
            && let LoadState::Ready(entries) = &mut self.entries
        {
            entries.tick(now);
        }
    }

    /// The first poll also needs to schedule the next local midnight.
    pub fn update_day(&mut self, day: crate::core::calendar::DaySpan) -> bool {
        self.scheduled_day.replace(day) != Some(day)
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

    pub fn active_earnings(
        &mut self,
        storage: &dyn Storage,
    ) -> Result<Option<Money>, StorageError> {
        let Some(timer) = &mut self.timer else {
            return Ok(None);
        };
        // The visible entries can belong to a different day. Cache only the running period.
        if timer
            .period
            .as_ref()
            .is_none_or(|period| period.id != timer.id)
        {
            timer.period = storage.active_work_time()?;
        }
        Ok(timer
            .period
            .as_ref()
            .map(|period| period.earnings_at(timer.last_tick.to_utc())))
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
        if self.history.is_some() {
            return Ok(());
        }
        let now = clock.wall;
        let id = storage
            .start_work_time(selected_task, now)
            .map_err(TimerError::Storage)?;
        self.timer = Some(Timer {
            id,
            period: None,
            task: selected_task,
            started: clock,
            last_tick: now,
            saved_minute: 0,
        });
        if let Some(day) = storage.settings().day(now.to_utc()) {
            self.timeline.select_time(day, now.to_utc());
        }
        Ok(())
    }

    pub fn stop_timer(
        &mut self,
        storage: &mut dyn Storage,
        clock: ClockReading,
    ) -> Result<(), TimerError> {
        self.advance(storage, clock, TimerAction::Stop)
    }

    pub fn follow_clock(
        &mut self,
        storage: &mut dyn Storage,
        clock: ClockReading,
    ) -> Result<(), TimerError> {
        self.advance(storage, clock, TimerAction::Tick)
    }

    pub fn complete_task(
        &mut self,
        storage: &mut dyn Storage,
        id: TaskId,
        clock: ClockReading,
    ) -> Result<(), TimerError> {
        if self.running_task() == Some(id) {
            self.advance(storage, clock, TimerAction::Complete(id))
        } else {
            storage
                .complete_task(id, clock.wall)
                .map_err(TimerError::Storage)
        }
    }

    fn advance(
        &mut self,
        storage: &mut dyn Storage,
        clock: ClockReading,
        action: TimerAction,
    ) -> Result<(), TimerError> {
        let result = self.try_advance(storage, clock, action);
        let Err(TimerError::Storage(StorageError::RolloverConflict(boundary))) = result else {
            return result;
        };
        // The failed rollover was rolled back. Close only the uncontested part.
        let Some(timer) = &self.timer else {
            return result;
        };
        let stop = boundary.with_timezone(&Local);
        match action {
            TimerAction::Complete(id) => storage.complete_task_stopping_at(id, clock.wall, stop),
            _ => storage.finish_work_time(timer.id, stop),
        }
        .map_err(TimerError::Storage)?;
        self.timer = None;
        Err(TimerError::RolloverConflict)
    }

    fn try_advance(
        &mut self,
        storage: &mut dyn Storage,
        clock: ClockReading,
        action: TimerAction,
    ) -> Result<(), TimerError> {
        let Some(timer) = &mut self.timer else {
            return Ok(());
        };
        let last = timer.last_tick;
        let day = storage
            .settings()
            .day(last.to_utc())
            .ok_or(TimerError::Storage(StorageError::InvalidDay))?;
        let changed = clock.drift_exceeds_limit(timer.started) || clock.wall.to_utc() < day.start;
        let now = if changed { last } else { clock.wall.max(last) };
        if changed || !matches!(action, TimerAction::Tick) {
            match action {
                TimerAction::Complete(id) => storage.complete_task(id, now),
                _ => storage.finish_work_time(timer.id, now),
            }
            .map_err(TimerError::Storage)?;
            self.timer = None;
        } else {
            // Anchor checkpoints to the start so late ticks do not accumulate drift.
            let minute = clock
                .monotonic
                .duration_since(timer.started.monotonic)
                .as_secs()
                / 60;
            if minute > timer.saved_minute || now.to_utc() >= day.end {
                timer.id = storage
                    .checkpoint_work_time(timer.id, now)
                    .map_err(TimerError::Storage)?;
                timer.saved_minute = minute;
            }
            timer.last_tick = now;
        }
        if self.history.is_none()
            && let Some(day) = storage.settings().day(now.to_utc())
        {
            self.timeline.select_time(day, now.to_utc());
        }
        if changed {
            return Err(TimerError::ClockChanged);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        Currency, ItemId, Money, ParamOverride, ProjectId, WorkspaceId, WorkspaceParams,
    };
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
        let mut storage = MemoryStorage::default();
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
        let mut storage = MemoryStorage::default();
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
        let mut vm = TodayViewModel::default();
        let mut storage = storage_with_task();
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 0, 0).unwrap();
        let clock = simulated_clock(start - Duration::days(1));
        let task = Some(TaskId(1));
        let LoadState::Ready(entries) = &vm.entries else {
            panic!("expected empty entries")
        };
        assert_eq!(entries.summary.duration, Duration::zero());
        assert_eq!(
            entries.summary.earnings(),
            [Money::from_cents(0, Currency::Usd)]
        );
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
            let entries = TimelineEntriesViewModel::load(&storage, now).unwrap();
            assert_eq!(
                entries.summary.duration,
                Duration::minutes(65) + Duration::seconds(seconds)
            );
            let totals = entries.summary.earnings();
            assert_eq!(totals.len(), 2);
            assert_eq!(totals[0], Money::from_cents(2000, Currency::Usd));
            assert_eq!(totals[1], Money::from_cents(seconds as u64, Currency::Eur));
        }
    }

    #[test]
    fn daily_total_sums_rounded_periods_including_the_running_period() {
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
        let mut cached =
            TimelineEntriesViewModel::load(&storage, start + Duration::seconds(2)).unwrap();
        cached.tick(now);
        assert_eq!(
            cached.items[0].end.to_utc(),
            (start + Duration::seconds(1)).to_utc()
        );
        assert_eq!(cached.items[1].end.to_utc(), now.to_utc());
        assert_eq!(cached.items[1].duration, Duration::seconds(1));
        assert_eq!(
            cached.summary.earnings(),
            [Money::from_cents(2, Currency::Usd)]
        );
        for running in [true, false] {
            if !running {
                vm.stop_timer(&mut storage, clock(now)).unwrap();
            }
            let entries = TimelineEntriesViewModel::load(&storage, now).unwrap();
            assert_eq!(entries.items.len(), 2);
            assert!(
                entries
                    .items
                    .iter()
                    .all(|e| e.earnings == Money::from_cents(1, Currency::Usd))
            );
            assert_eq!(
                entries.summary.earnings(),
                [Money::from_cents(2, Currency::Usd)]
            );
        }
    }

    #[test]
    fn zero_rate_keeps_task_currency_without_extra_unassigned_dollars() {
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
        let entries =
            TimelineEntriesViewModel::load(&storage, start + Duration::minutes(3)).unwrap();
        assert_eq!(entries.items[0].earnings, Money::ZERO_USD);
        assert_eq!(
            entries.summary.earnings(),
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

        let live = TimelineEntriesViewModel::load(&storage, start + Duration::minutes(15))
            .unwrap()
            .items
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

        let mut entries = TimelineEntriesViewModel::load(&storage, start + Duration::minutes(90))
            .unwrap()
            .items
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
        let mut storage = MemoryStorage::default();
        let start = Local.with_ymd_and_hms(2026, 2, 10, 9, 15, 20).unwrap();
        let clock = simulated_clock(start);
        vm.toggle_timer(&mut storage, None, clock(start)).unwrap();
        assert!(storage.workspaces().unwrap().is_empty());
        assert_eq!(vm.timeline.selected_minute(), 555);
        vm.follow_clock(&mut storage, clock(start + Duration::minutes(1)))
            .unwrap();
        assert_eq!(vm.timeline.selected_minute(), 556);
        let entry = TimelineEntriesViewModel::load(&storage, start + Duration::minutes(1))
            .unwrap()
            .items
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
    fn stopping_exactly_at_midnight_keeps_only_the_previous_day() {
        let midnight = Local.with_ymd_and_hms(2026, 2, 11, 0, 0, 0).unwrap();
        let start = midnight - Duration::minutes(1);
        let clock = simulated_clock(start);
        let mut vm = TodayViewModel::default();
        let mut storage = MemoryStorage::default();
        vm.toggle_timer(&mut storage, None, clock(start)).unwrap();
        vm.stop_timer(&mut storage, clock(midnight)).unwrap();
        assert!(!vm.is_timer_running());
        assert!(storage.day(midnight.date_naive()).unwrap().is_none());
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
