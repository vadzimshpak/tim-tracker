use crate::model::{Money, TaskId};
use chrono::{DateTime, Duration, Utc};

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

    pub(super) fn snapshot(&self) -> Option<TaskSnapshot> {
        self.task
    }

    pub(super) fn overlaps(&self, other: &Self) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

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
