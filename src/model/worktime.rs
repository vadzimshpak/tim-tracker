use crate::model::workspace::{Currency, TaskId, WorkspaceParams};
use chrono::{DateTime, Duration, Local, NaiveDate, Utc};

#[derive(Debug, PartialEq, Eq)]
pub enum WorkTimeError {
    NotRunning,
    AlreadyEnded,
    EndBeforeStart,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TaskSnapshot {
    pub id: TaskId,
    pub hourly_rate: WorkspaceParams,
}

pub struct WorkTime {
    task: Option<TaskSnapshot>,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
}

#[expect(
    dead_code,
    reason = "The timer supplies its own timestamps instead of using the clock helpers"
)]
impl WorkTime {
    pub fn start(task: Option<TaskSnapshot>) -> Self {
        Self::start_at(task, Utc::now())
    }

    pub fn start_at(task: Option<TaskSnapshot>, started_at: DateTime<Utc>) -> Self {
        Self {
            task,
            started_at,
            ended_at: None,
        }
    }

    pub fn task_id(&self) -> Option<TaskId> {
        self.task.map(|task| task.id)
    }

    pub fn hourly_rate(&self) -> WorkspaceParams {
        self.task
            .map_or(WorkspaceParams::new(0.0, Currency::Usd), |task| {
                task.hourly_rate
            })
    }

    pub fn earnings_at(&self, now: DateTime<Utc>) -> f64 {
        let hours = self.duration_at(now).as_seconds_f64() / 3600.0;
        self.hourly_rate().rate() * hours
    }

    pub fn started_at(&self) -> DateTime<Utc> {
        self.started_at
    }

    pub fn ended_at(&self) -> Option<DateTime<Utc>> {
        self.ended_at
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

pub struct WorkDay {
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "The calendar date is currently read only in tests"
        )
    )]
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

    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "The calendar date is currently read only in tests"
        )
    )]
    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn work_times(&self) -> &[WorkTime] {
        &self.work_times
    }

    pub fn add_work_time(&mut self, work_time: WorkTime) {
        self.work_times.push(work_time);
    }

    pub fn end_active(&mut self, at: DateTime<Utc>) -> Result<Option<TaskSnapshot>, WorkTimeError> {
        let period = self
            .work_times
            .iter_mut()
            .rev()
            .find(|p| p.is_running())
            .ok_or(WorkTimeError::NotRunning)?;
        period.end_at(at)?;
        Ok(period.task)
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
        let period = WorkTime::start_at(None, start);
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
        let mut period = WorkTime::start_at(None, start);
        let earlier = start - Duration::seconds(1);
        assert_eq!(period.end_at(earlier), Err(WorkTimeError::EndBeforeStart));
        assert!(period.is_running());
        assert_eq!(period.duration_at(earlier), Duration::zero());
        assert_eq!(period.end_at(start), Ok(()));
    }

    #[test]
    fn repeated_end_preserves_original_timestamp() {
        let start = start_time();
        let mut period = WorkTime::start_at(None, start);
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
        let mut period = WorkTime::start_at(None, start_time());
        period
            .end_at(Utc.with_ymd_and_hms(2027, 1, 1, 0, 10, 0).unwrap())
            .unwrap();
        assert!(!period.is_running());
        assert_eq!(period.duration(), Duration::minutes(20));
    }
}
