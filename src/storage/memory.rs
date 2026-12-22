use crate::core::storage::{Storage, StorageError};
use crate::model::workspace::{Project, ProjectId, Task, TaskId, Workspace, WorkspaceId};
use crate::model::worktime::WorkDay;
use chrono::{Local, NaiveDate};
use std::collections::HashMap;

#[derive(Default)]
pub struct MemoryStorage {
    workspaces: HashMap<WorkspaceId, Workspace>,
    projects: HashMap<ProjectId, Project>,
    tasks: HashMap<TaskId, Task>,
    days: Vec<WorkDay>,
}

impl MemoryStorage {
    fn day_mut(&mut self, date: NaiveDate) -> &mut WorkDay {
        if let Some(index) = self.days.iter().position(|day| day.date() == date) {
            return &mut self.days[index];
        }
        self.days.push(WorkDay::new(date));
        self.days.last_mut().unwrap()
    }
}

impl Storage for MemoryStorage {
    fn new() -> Self {
        Self::default()
    }

    fn workspace(&self, id: WorkspaceId) -> Option<&Workspace> {
        self.workspaces.get(&id)
    }

    fn project(&self, id: ProjectId) -> Option<&Project> {
        self.projects.get(&id)
    }

    fn task(&self, id: TaskId) -> Option<&Task> {
        self.tasks.get(&id)
    }

    fn save_workspace(&mut self, workspace: Workspace) {
        self.workspaces.insert(workspace.id, workspace);
    }

    fn save_project(&mut self, project: Project) -> Result<(), StorageError> {
        if !self.workspaces.contains_key(&project.workspace_id) {
            return Err(StorageError::MissingWorkspace(project.workspace_id));
        }
        self.projects.insert(project.id, project);
        Ok(())
    }

    fn save_task(&mut self, task: Task) -> Result<(), StorageError> {
        if !self.projects.contains_key(&task.project_id) {
            return Err(StorageError::MissingProject(task.project_id));
        }
        self.tasks.insert(task.id, task);
        Ok(())
    }

    fn today(&self) -> Option<&WorkDay> {
        let date = Local::now().date_naive();
        self.days.iter().find(|day| day.date() == date)
    }

    fn today_mut(&mut self) -> &mut WorkDay {
        self.day_mut(Local::now().date_naive())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::workspace::{Currency, WorkspaceParams, WorkspaceParamsMode};
    use crate::model::worktime::WorkTime;
    use crate::viewmodel::timeline_entries::TimelineEntriesViewModel;

    const WORKSPACE: WorkspaceId = WorkspaceId(1);
    const PROJECT: ProjectId = ProjectId(2);
    const FIRST: TaskId = TaskId(3);
    const SECOND: TaskId = TaskId(4);

    fn project() -> Project {
        Project {
            id: PROJECT,
            workspace_id: WORKSPACE,
            title: "Project".into(),
            params: WorkspaceParams::new(0.0, Currency::USD),
            params_mode: WorkspaceParamsMode::Inherit,
        }
    }

    fn task(id: TaskId, title: &str) -> Task {
        Task {
            id,
            project_id: PROJECT,
            title: title.into(),
            description: String::new(),
            params: WorkspaceParams::new(0.0, Currency::USD),
            params_mode: WorkspaceParamsMode::Inherit,
        }
    }

    fn storage_with_project() -> MemoryStorage {
        let mut storage = MemoryStorage::new();
        storage.save_workspace(Workspace {
            id: WORKSPACE,
            title: "Test".into(),
            params: WorkspaceParams::new(0.0, Currency::USD),
        });
        storage.save_project(project()).unwrap();
        storage
    }

    #[test]
    fn missing_parents_are_rejected() {
        let mut storage = MemoryStorage::new();
        assert_eq!(
            storage.save_project(project()),
            Err(StorageError::MissingWorkspace(WORKSPACE))
        );
        assert_eq!(
            storage.save_task(task(FIRST, "First")),
            Err(StorageError::MissingProject(PROJECT))
        );
        assert!(storage.project(PROJECT).is_none());
        assert!(storage.task(FIRST).is_none());
    }

    #[test]
    fn periods_share_the_current_task_and_its_parents() {
        let mut storage = storage_with_project();
        storage.save_task(task(FIRST, "Original")).unwrap();
        storage.today_mut().add_work_time(WorkTime::new(FIRST));
        storage.today_mut().add_work_time(WorkTime::new(FIRST));
        storage.save_task(task(FIRST, "Renamed")).unwrap();
        assert!(
            TimelineEntriesViewModel
                .today_titles(&storage)
                .eq(["Renamed", "Renamed"])
        );
        let task = storage.task(FIRST).unwrap();
        let project = storage.project(task.project_id).unwrap();
        assert_eq!(
            storage.workspace(project.workspace_id).unwrap().title,
            "Test"
        );
    }

    #[test]
    fn missing_task_does_not_hide_a_period() {
        let mut storage = MemoryStorage::new();
        storage.today_mut().add_work_time(WorkTime::new(FIRST));
        assert!(
            TimelineEntriesViewModel
                .today_titles(&storage)
                .eq(["Unknown task"])
        );
    }

    #[test]
    fn reading_today_does_not_create_a_day() {
        let storage = MemoryStorage::new();
        assert!(storage.today().is_none());
        assert_eq!(TimelineEntriesViewModel.today_titles(&storage).count(), 0);
        assert!(storage.days.is_empty());
    }

    #[test]
    fn today_reuses_one_day_and_keeps_periods_in_order() {
        let mut storage = storage_with_project();
        storage.save_task(task(FIRST, "First")).unwrap();
        storage.save_task(task(SECOND, "Second")).unwrap();
        let today = Local::now().date_naive();
        let yesterday = today.pred_opt().unwrap();
        storage
            .day_mut(yesterday)
            .add_work_time(WorkTime::new(SECOND));
        assert!(storage.today().is_none());

        let store: &mut dyn Storage = &mut storage;
        store.today_mut().add_work_time(WorkTime::new(FIRST));
        store.today_mut().add_work_time(WorkTime::new(SECOND));
        assert_eq!(store.today().unwrap().date(), today);
        assert!(
            TimelineEntriesViewModel
                .today_titles(store)
                .eq(["First", "Second"])
        );
        assert_eq!(storage.days.len(), 2);
        assert_eq!(storage.day_mut(yesterday).work_times()[0].task_id(), SECOND);
    }
}
