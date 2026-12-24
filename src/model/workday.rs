use super::{TaskSnapshot, WorkTime, WorkTimeError};
use crate::core::calendar::DaySpan;
use chrono::{DateTime, NaiveDate, Utc};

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
    pub(crate) span: DaySpan,
    work_times: Vec<WorkTime>,
}

impl WorkDay {
    pub fn new(span: DaySpan) -> Self {
        Self {
            span,
            work_times: Vec::new(),
        }
    }

    pub fn date(&self) -> NaiveDate {
        self.span.date
    }

    pub fn work_times(&self) -> &[WorkTime] {
        &self.work_times
    }

    pub fn add_work_time(&mut self, period: WorkTime) -> Result<(), WorkDayError> {
        if period.started_at() < self.span.start || period.started_at() >= self.span.end {
            return Err(WorkDayError::WrongDate);
        }
        if let Some(end) = period.ended_at() {
            self.validate_end(end)?;
        } else if self.work_times.last().is_some_and(WorkTime::is_running) {
            return Err(WorkDayError::AlreadyRunning);
        }

        self.insert(period)
    }

    // Pre-timezone records have a stored date but no reliable local offset.
    pub(crate) fn restore_legacy(&mut self, period: WorkTime) -> Result<(), WorkDayError> {
        self.insert(period)
    }

    fn insert(&mut self, period: WorkTime) -> Result<(), WorkDayError> {
        // Sorted, disjoint periods can only overlap their immediate neighbours.
        let index = self
            .work_times
            .partition_point(|p| p.started_at() < period.started_at());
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
        if end > self.span.end {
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
        let task = period.snapshot();
        // A short fragment at either boundary can belong to a longer session.
        let touches_boundary = period.started_at() == self.span.start || at == self.span.end;
        match period.end_at(at) {
            Ok(()) if touches_boundary || period.duration() >= chrono::Duration::seconds(1) => {}
            Ok(()) | Err(WorkTimeError::TooShort) => {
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
    use crate::model::WorkTimeId;
    use chrono::{Duration, Local, TimeZone};

    fn finished(start: DateTime<Utc>, end: DateTime<Utc>) -> WorkTime {
        let mut period = WorkTime::start_at(WorkTimeId(1), None, start);
        period.end_at(end).unwrap();
        period
    }

    #[test]
    fn short_periods_are_removed_but_exactly_one_second_is_kept() {
        let start = start_time();
        let mut day = WorkDay::new(crate::model::Settings::default().day(start).unwrap());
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
        let mut day = WorkDay::new(crate::model::Settings::default().day(start).unwrap());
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
        let mut day =
            WorkDay::new(DaySpan::new(date, crate::model::Settings::default().timezone).unwrap());
        let midnight = day.span.end;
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
        Local
            .with_ymd_and_hms(2026, 12, 31, 12, 0, 0)
            .unwrap()
            .to_utc()
    }
}
