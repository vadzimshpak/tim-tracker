use crate::core::storage::Storage;
use crate::model::worktime::WorkDay;
use chrono::{Local, NaiveDate};

#[derive(Default)]
pub struct MemoryStorage {
    work_day_array: Vec<WorkDay>,
}

impl MemoryStorage {
    fn day_mut(&mut self, date: NaiveDate) -> &mut WorkDay {
        if let Some(index) = self
            .work_day_array
            .iter()
            .position(|day| day.date() == date)
        {
            return &mut self.work_day_array[index];
        }
        self.work_day_array.push(WorkDay::new(date));
        self.work_day_array.last_mut().unwrap()
    }
}

impl Storage for MemoryStorage {
    fn new() -> MemoryStorage {
        Self::default()
    }

    fn today(&self) -> Option<&WorkDay> {
        let date = Local::now().date_naive();
        self.work_day_array.iter().find(|day| day.date() == date)
    }

    fn today_mut(&mut self) -> &mut WorkDay {
        self.day_mut(Local::now().date_naive())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::workspace::{
        Currency, Project, Task, Workspace, WorkspaceParams, WorkspaceParamsMode,
    };
    use crate::model::worktime::WorkTime;
    use crate::viewmodel::timeline_entries::TimelineEntriesViewModel;

    fn period(title: &str) -> WorkTime {
        let params = || WorkspaceParams::new(0.0, Currency::USD);
        let workspace = Workspace {
            title: "Test".into(),
            projects: vec![],
            params: params(),
        };
        let project = Project {
            workspace: Box::new(workspace),
            title: "Project".into(),
            tasks: vec![],
            params: params(),
            params_mode: WorkspaceParamsMode::Inherit,
        };
        WorkTime::new(Task {
            project: Box::new(project),
            title: title.into(),
            description: String::new(),
            params: params(),
            params_mode: WorkspaceParamsMode::Inherit,
        })
    }

    #[test]
    fn reading_today_does_not_create_a_day() {
        let storage = MemoryStorage::new();
        assert!(storage.today().is_none());
        assert_eq!(TimelineEntriesViewModel.today_titles(&storage).count(), 0);
        assert!(storage.work_day_array.is_empty());
    }

    #[test]
    fn today_reuses_one_day_and_keeps_periods_in_order() {
        let mut storage = MemoryStorage::new();
        let today = Local::now().date_naive();
        let yesterday = today.pred_opt().unwrap();
        storage.day_mut(yesterday).add_work_time(period("Old"));
        assert!(storage.today().is_none());

        let store: &mut dyn Storage = &mut storage;
        store.today_mut().add_work_time(period("First"));
        store.today_mut().add_work_time(period("Second"));
        assert_eq!(store.today().unwrap().date(), today);
        assert!(
            TimelineEntriesViewModel
                .today_titles(store)
                .eq(["First", "Second"])
        );
        assert_eq!(storage.work_day_array.len(), 2);
        assert_eq!(
            storage.day_mut(yesterday).work_times()[0].task().title,
            "Old"
        );
    }
}
