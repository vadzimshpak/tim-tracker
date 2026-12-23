use crate::core::storage::Storage;
use crate::model::money::{Currency, Money};
use crate::model::worktime::WorkTimeId;
use chrono::{DateTime, Duration, Local, NaiveTime};

#[derive(Default)]
pub struct TimelineEntriesViewModel;

pub struct TimelineEntry<'a> {
    pub id: WorkTimeId,
    pub parents: Option<[&'a str; 2]>,
    pub title: &'a str,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub running: bool,
    pub duration: Duration,
    pub hourly_rate: Option<Money>,
    pub earnings: Money,
}

pub fn daily_duration(entries: &[TimelineEntry<'_>]) -> Duration {
    entries.iter().map(|entry| entry.duration).sum()
}

pub fn daily_totals(entries: &[TimelineEntry<'_>]) -> Vec<Money> {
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
    pub fn entries_at<'a>(
        &self,
        storage: &'a dyn Storage,
        now: DateTime<Local>,
    ) -> impl Iterator<Item = TimelineEntry<'a>> {
        storage
            .day(now.date_naive())
            .into_iter()
            .flat_map(|day| day.work_times())
            .map(move |period| {
                let (parents, title) = match period.task_id() {
                    Some(id) => match storage.task_path(id) {
                        Some([workspace, project, task]) => (Some([workspace, project]), task),
                        None => (None, "Unknown task"),
                    },
                    None => (None, "No task"),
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
    }
}
