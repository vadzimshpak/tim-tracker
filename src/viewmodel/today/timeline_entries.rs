use crate::core::storage::Storage;
use chrono::{DateTime, Duration, Local, NaiveTime};

#[derive(Default)]
pub struct TimelineEntriesViewModel;

pub struct TimelineEntry<'a> {
    pub title: &'a str,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub running: bool,
    pub duration: Duration,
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
            .map(move |period| TimelineEntry {
                title: match period.task_id() {
                    Some(id) => storage
                        .task(id)
                        .map_or("Unknown task", |task| task.title.as_str()),
                    None => "No task",
                },
                start: period.started_at().with_timezone(&Local).time(),
                end: period
                    .ended_at()
                    .map_or(now, |end| end.with_timezone(&Local))
                    .time(),
                running: period.is_running(),
                duration: period.duration_at(now.to_utc()),
            })
    }
}
