use crate::core::storage::{Storage, StorageResult, WorkTimeFilter, WorkTimeRecord};
use crate::model::money::{Currency, Money};
use crate::model::worktime::{WorkTime, WorkTimeId};
use chrono::{DateTime, Duration, Local, NaiveTime};

#[derive(Default)]
pub struct TimelineEntriesViewModel {
    pub items: Vec<TimelineEntry>,
    active: Option<WorkTime>,
}

pub struct TimelineEntry {
    pub id: WorkTimeId,
    pub parents: Option<[String; 2]>,
    pub title: String,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub running: bool,
    pub duration: Duration,
    pub hourly_rate: Option<Money>,
    pub earnings: Money,
}

pub fn daily_duration(entries: &[TimelineEntry]) -> Duration {
    entries.iter().map(|entry| entry.duration).sum()
}

pub fn daily_totals(entries: &[TimelineEntry]) -> Vec<Money> {
    let earnings = entries
        .iter()
        .filter(|entry| entry.hourly_rate.is_some())
        .map(|entry| entry.earnings);
    let mut totals: Vec<_> = Currency::ALL
        .into_iter()
        .filter_map(|currency| Money::total_for(currency, earnings.clone()))
        .collect();
    if totals.is_empty() {
        totals.push(Money::ZERO_USD);
    }
    totals
}

impl TimelineEntriesViewModel {
    pub fn tick(&mut self, now: DateTime<Local>) {
        if let (Some(period), Some(row)) = (&self.active, self.items.last_mut()) {
            row.end = now.time();
            row.duration = period.duration_at(now.to_utc());
            row.earnings = period.earnings_at(now.to_utc());
        }
    }

    pub fn load(storage: &dyn Storage, now: DateTime<Local>) -> StorageResult<Self> {
        let rows = storage.work_times(WorkTimeFilter::day(now.date_naive()))?;
        let active = rows
            .last()
            .filter(|row| row.period.is_running())
            .map(|r| r.period.clone());
        let items = rows
            .into_iter()
            .map(|WorkTimeRecord { period, path }| {
                let (parents, title) = match period.task_id() {
                    Some(_) => match path {
                        Some([workspace, project, task]) => (Some([workspace, project]), task),
                        None => (None, "Unknown task".into()),
                    },
                    None => (None, "No task".into()),
                };
                TimelineEntry {
                    id: period.id,
                    parents,
                    title,
                    start: period.started_at().with_timezone(&Local).time(),
                    end: period
                        .ended_at()
                        .map_or(now, |end| end.with_timezone(&Local))
                        .time(),
                    running: period.is_running(),
                    duration: period.duration_at(now.to_utc()),
                    hourly_rate: period.hourly_rate(),
                    earnings: period.earnings_at(now.to_utc()),
                }
            })
            .collect();
        Ok(Self { items, active })
    }
}
