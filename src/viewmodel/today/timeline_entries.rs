use crate::core::statistics::WorkSummary;
use crate::core::storage::{Storage, StorageResult, WorkTimeFilter, WorkTimeRecord};
use crate::model::{Money, TaskId, WorkTime, WorkTimeId};
use chrono::{DateTime, Duration, Local};

#[derive(Default)]
pub struct TimelineEntriesViewModel {
    pub items: Vec<TimelineEntry>,
    active: Option<(WorkTime, chrono_tz::Tz)>,
    finished: WorkSummary,
    pub summary: WorkSummary,
}

pub struct TimelineEntry {
    pub id: WorkTimeId,
    pub task_id: Option<TaskId>,
    pub parents: Option<[String; 2]>,
    pub title: String,
    pub start: DateTime<chrono_tz::Tz>,
    pub end: DateTime<chrono_tz::Tz>,
    pub running: bool,
    pub duration: Duration,
    pub hourly_rate: Option<Money>,
    pub earnings: Money,
}

impl TimelineEntriesViewModel {
    pub fn tick(&mut self, now: DateTime<Local>) {
        if let (Some((period, zone)), Some(row)) = (&self.active, self.items.last_mut()) {
            self.summary.clone_from(&self.finished);
            self.summary.include(period, now.to_utc());
            row.end = now.with_timezone(zone);
            row.duration = period.duration_at(now.to_utc());
            row.earnings = period.earnings_at(now.to_utc());
        }
    }

    #[cfg(test)]
    pub fn load(storage: &dyn Storage, now: DateTime<Local>) -> StorageResult<Self> {
        let today = storage
            .settings()
            .day(now.to_utc())
            .ok_or(crate::core::storage::StorageError::InvalidDay)?
            .date;
        Self::load_day(storage, today, now)
    }

    pub fn load_day(
        storage: &dyn Storage,
        date: chrono::NaiveDate,
        now: DateTime<Local>,
    ) -> StorageResult<Self> {
        let rows = storage.work_times(WorkTimeFilter::day(date))?;
        let mut active = None;
        let mut finished = WorkSummary::default();
        let items = rows
            .into_iter()
            .map(|row| {
                debug_assert_eq!(row.day, date);
                let WorkTimeRecord {
                    period, path, zone, ..
                } = row;
                let (parents, title) = match period.task_id() {
                    Some(_) => match path {
                        Some([workspace, project, task]) => (Some([workspace, project]), task),
                        None => (None, "Unknown task".into()),
                    },
                    None => (None, "No task".into()),
                };
                let entry = TimelineEntry {
                    id: period.id,
                    task_id: period.task_id(),
                    parents,
                    title,
                    start: period.started_at().with_timezone(&zone),
                    end: period
                        .ended_at()
                        .unwrap_or(now.to_utc())
                        .with_timezone(&zone),
                    running: period.is_running(),
                    duration: period.duration_at(now.to_utc()),
                    hourly_rate: period.hourly_rate(),
                    earnings: period.earnings_at(now.to_utc()),
                };
                if period.is_running() {
                    active = Some((period, zone))
                } else {
                    finished.include(&period, now.to_utc());
                }
                entry
            })
            .collect();
        let mut summary = finished.clone();
        if let Some((period, _)) = &active {
            summary.include(period, now.to_utc());
        }
        Ok(Self {
            items,
            active,
            finished,
            summary,
        })
    }
}
