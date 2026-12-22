use crate::core::storage::Storage;

#[derive(Default)]
pub struct TimelineEntriesViewModel;

impl TimelineEntriesViewModel {
    pub fn today_titles<'a>(&self, storage: &'a dyn Storage) -> impl Iterator<Item = &'a str> {
        storage
            .today()
            .into_iter()
            .flat_map(|day| day.work_times())
            .map(move |period| {
                storage
                    .task(period.task_id())
                    .map_or("Unknown task", |task| task.title.as_str())
            })
    }
}
