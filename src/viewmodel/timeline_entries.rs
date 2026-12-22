use crate::core::storage::Storage;

#[derive(Default)]
pub struct TimelineEntriesViewModel;

impl TimelineEntriesViewModel {
    pub fn today_titles<'a>(&self, storage: &'a dyn Storage) -> impl Iterator<Item = &'a str> {
        storage
            .today()
            .into_iter()
            .flat_map(|day| day.work_times())
            .map(|period| period.task().title.as_str())
    }
}
