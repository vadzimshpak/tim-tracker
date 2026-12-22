use crate::core::storage::Storage;
use crate::model::workspace::WorkspaceParams;
use chrono::{DateTime, Duration, Local, NaiveTime};

#[derive(Default)]
pub struct TimelineEntriesViewModel;

pub struct TimelineEntry<'a> {
    pub parents: Option<[&'a str; 2]>,
    pub title: &'a str,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub running: bool,
    pub duration: Duration,
    pub hourly_rate: WorkspaceParams,
    pub earnings: f64,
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
