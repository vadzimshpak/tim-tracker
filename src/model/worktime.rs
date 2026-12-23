use crate::core::calendar::next_day_start;
use crate::model::money::Money;
use crate::model::workspace::TaskId;
use chrono::{DateTime, Duration, Local, NaiveDate, Utc};

#[derive(Debug, PartialEq, Eq)]
pub enum WorkTimeError {
    TooShort,
    AlreadyEnded,
    EndBeforeStart,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskSnapshot {
    pub id: TaskId,
    pub hourly_rate: Money,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorkTimeId(pub i64);

#[derive(Clone)]
pub struct WorkTime {
    pub id: WorkTimeId,
    task: Option<TaskSnapshot>,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
}

#[expect(
    dead_code,
    reason = "The timer supplies its own timestamps instead of using the clock helpers"
)]
impl WorkTime {
    pub fn start(id: WorkTimeId, task: Option<TaskSnapshot>) -> Self {
        Self::start_at(id, task, Utc::now())
    }

    pub fn start_at(id: WorkTimeId, task: Option<TaskSnapshot>, started_at: DateTime<Utc>) -> Self {
        Self {
            id,
            task,
            started_at,
            ended_at: None,
        }
    }

    pub fn task_id(&self) -> Option<TaskId> {
        self.task.map(|task| task.id)
    }

    pub fn hourly_rate(&self) -> Option<Money> {
        self.task.map(|task| task.hourly_rate)
    }

    pub fn earnings_at(&self, now: DateTime<Utc>) -> Money {
        self.hourly_rate()
            .map_or(Money::ZERO_USD, |rate| rate.earnings(self.duration_at(now)))
    }

    pub fn started_at(&self) -> DateTime<Utc> {
        self.started_at
    }

    pub fn ended_at(&self) -> Option<DateTime<Utc>> {
        self.ended_at
    }

    fn overlaps(&self, other: &Self) -> bool {
        self.ended_at.is_none_or(|end| other.started_at < end)
            && other.ended_at.is_none_or(|end| self.started_at < end)
    }

    pub fn is_running(&self) -> bool {
        self.ended_at.is_none()
    }

    pub fn end(&mut self) -> Result<(), WorkTimeError> {
        self.end_at(Utc::now())
    }

    pub fn end_at(&mut self, ended_at: DateTime<Utc>) -> Result<(), WorkTimeError> {
        if self.ended_at.is_some() {
            return Err(WorkTimeError::AlreadyEnded);
        }
        if ended_at < self.started_at {
            return Err(WorkTimeError::EndBeforeStart);
        }
        if ended_at - self.started_at < Duration::seconds(1) {
            return Err(WorkTimeError::TooShort);
        }
        self.ended_at = Some(ended_at);
        Ok(())
    }

    pub fn duration(&self) -> Duration {
        self.duration_at(Utc::now())
    }

    /// A clock adjustment must not produce negative elapsed time.
    pub fn duration_at(&self, now: DateTime<Utc>) -> Duration {
        (self.ended_at.unwrap_or(now) - self.started_at).max(Duration::zero())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum WorkDayError {
    WrongDate,
    OutsideDay,
    AlreadyRunning,
    NotRunning,
    OverlappingPeriod,
    Period(WorkTimeError),
}

#[derive(Clone)]
pub struct WorkDay {
    date: NaiveDate,
    work_times: Vec<WorkTime>,
}

impl Default for WorkDay {
    fn default() -> Self {
        Self::new(Local::now().date_naive())
    }
}

impl WorkDay {
    pub fn new(date: NaiveDate) -> Self {
        Self {
            date,
            work_times: Vec::new(),
        }
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn work_times(&self) -> &[WorkTime] {
        &self.work_times
    }

    pub fn add_work_time(&mut self, period: WorkTime) -> Result<(), WorkDayError> {
        if period.started_at.with_timezone(&Local).date_naive() != self.date() {
            return Err(WorkDayError::WrongDate);
        }
        if let Some(end) = period.ended_at {
            self.validate_end(end)?;
        } else if self.work_times.last().is_some_and(WorkTime::is_running) {
            return Err(WorkDayError::AlreadyRunning);
        }

        // Sorted, disjoint periods can only overlap their immediate neighbours.
        let index = self
            .work_times
            .partition_point(|p| p.started_at < period.started_at);
        if self.work_times[..index]
            .last()
            .is_some_and(|prev| prev.overlaps(&period))
            || self
                .work_times
                .get(index)
                .is_some_and(|next| period.overlaps(next))
        {
            return Err(WorkDayError::OverlappingPeriod);
        }
        self.work_times.insert(index, period);
        Ok(())
    }

    fn validate_end(&self, end: DateTime<Utc>) -> Result<(), WorkDayError> {
        if next_day_start(self.date()).is_none_or(|boundary| end > boundary) {
            return Err(WorkDayError::OutsideDay);
        }
        Ok(())
    }

    pub fn end_active(&mut self, at: DateTime<Utc>) -> Result<Option<TaskSnapshot>, WorkDayError> {
        self.validate_end(at)?;
        let period = self
            .work_times
            .last_mut()
            .filter(|p| p.is_running())
            .ok_or(WorkDayError::NotRunning)?;
        let task = period.task;
        match period.end_at(at) {
            Ok(()) => {}
            Err(WorkTimeError::TooShort) => {
                self.work_times.pop();
            }
            Err(error) => return Err(WorkDayError::Period(error)),
        }
        Ok(task)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn finished(start: DateTime<Utc>, end: DateTime<Utc>) -> WorkTime {
        let mut period = WorkTime::start_at(WorkTimeId(1), None, start);
        period.end_at(end).unwrap();
        period
    }

    #[test]
    fn short_periods_are_removed_but_exactly_one_second_is_kept() {
        let start = start_time();
        let mut day = WorkDay::new(start.with_timezone(&Local).date_naive());
        for millis in [0, 999, 1000] {
            day.add_work_time(WorkTime::start_at(WorkTimeId(1), None, start))
                .unwrap();
            day.end_active(start + Duration::milliseconds(millis))
                .unwrap();
            assert_eq!(day.work_times().len(), usize::from(millis == 1000));
        }
        assert_eq!(day.work_times()[0].duration(), Duration::seconds(1));
    }

    #[test]
    fn only_disjoint_periods_are_inserted_in_order() {
        let start = start_time();
        let at = |sec| start + Duration::seconds(sec);
        let mut day = WorkDay::new(start.with_timezone(&Local).date_naive());
        day.add_work_time(WorkTime::start_at(WorkTimeId(1), None, at(30)))
            .unwrap();
        assert_eq!(
            day.add_work_time(WorkTime::start_at(WorkTimeId(1), None, at(40))),
            Err(WorkDayError::AlreadyRunning)
        );
        day.add_work_time(finished(at(10), at(20))).unwrap();
        for (from, to) in [(0, 11), (11, 12), (10, 20), (5, 25), (19, 21), (29, 31)] {
            assert_eq!(
                day.add_work_time(finished(at(from), at(to))),
                Err(WorkDayError::OverlappingPeriod)
            );
        }
        day.add_work_time(finished(at(20), at(30))).unwrap();
        assert!(
            day.work_times()
                .iter()
                .map(WorkTime::started_at)
                .eq([at(10), at(20), at(30)])
        );
        day.end_active(at(40)).unwrap();
        assert_eq!(
            day.add_work_time(WorkTime::start_at(WorkTimeId(1), None, at(0))),
            Err(WorkDayError::OverlappingPeriod)
        );
    }

    #[test]
    fn day_accepts_an_end_but_not_a_start_at_next_midnight() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let mut day = WorkDay::new(date);
        let midnight = next_day_start(date).unwrap().to_utc();
        let start = midnight - Duration::minutes(1);
        let late = midnight + Duration::seconds(1);
        assert_eq!(
            day.add_work_time(WorkTime::start_at(WorkTimeId(1), None, midnight)),
            Err(WorkDayError::WrongDate)
        );
        assert_eq!(
            day.add_work_time(finished(start, late)),
            Err(WorkDayError::OutsideDay)
        );
        day.add_work_time(WorkTime::start_at(WorkTimeId(1), None, start))
            .unwrap();
        assert_eq!(day.end_active(late), Err(WorkDayError::OutsideDay));
        assert!(day.work_times()[0].is_running());
        day.end_active(midnight).unwrap();
        assert_eq!(day.work_times()[0].ended_at(), Some(midnight));
    }

    fn start_time() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 31, 23, 50, 0).unwrap()
    }

    #[test]
    fn running_period_tracks_elapsed_time() {
        let start = start_time();
        let period = WorkTime::start_at(WorkTimeId(1), None, start);
        assert!(period.is_running());
        assert_eq!(period.started_at(), start);
        assert_eq!(
            period.duration_at(start + Duration::seconds(90)),
            Duration::seconds(90)
        );
    }

    #[test]
    fn invalid_end_leaves_period_running() {
        let start = start_time();
        let mut period = WorkTime::start_at(WorkTimeId(1), None, start);
        let earlier = start - Duration::seconds(1);
        assert_eq!(period.end_at(earlier), Err(WorkTimeError::EndBeforeStart));
        assert!(period.is_running());
        assert_eq!(period.duration_at(earlier), Duration::zero());
        assert_eq!(period.end_at(start), Err(WorkTimeError::TooShort));
        assert!(period.is_running());
    }

    #[test]
    fn repeated_end_preserves_original_timestamp() {
        let start = start_time();
        let mut period = WorkTime::start_at(WorkTimeId(1), None, start);
        let end = start + Duration::minutes(5);
        period.end_at(end).unwrap();
        assert_eq!(
            period.end_at(end + Duration::seconds(1)),
            Err(WorkTimeError::AlreadyEnded)
        );
        assert_eq!(period.ended_at(), Some(end));
    }

    #[test]
    fn finished_period_keeps_duration_across_midnight() {
        let mut period = WorkTime::start_at(WorkTimeId(1), None, start_time());
        period
            .end_at(Utc.with_ymd_and_hms(2027, 1, 1, 0, 10, 0).unwrap())
            .unwrap();
        assert!(!period.is_running());
        assert_eq!(period.duration(), Duration::minutes(20));
    }
}
