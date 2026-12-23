use crate::core::storage::{Storage, StorageError, StorageResult};
use crate::model::workspace::{
    ItemId, ParamOverride, Project, ProjectId, Task, TaskId, Workspace, WorkspaceId,
    WorkspaceParams,
};
use crate::model::worktime::WorkDay;
use chrono::NaiveDate;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub struct MemoryStorage {
    workspaces: HashMap<WorkspaceId, Workspace>,
    projects: HashMap<ProjectId, Project>,
    tasks: HashMap<TaskId, Task>,
    days: BTreeMap<NaiveDate, WorkDay>,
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

    fn workspaces(&self) -> Vec<&Workspace> {
        self.workspaces.values().collect()
    }

    fn projects_by_workspace(&self, id: WorkspaceId) -> Vec<&Project> {
        self.projects
            .values()
            .filter(|project| project.workspace_id == id)
            .collect()
    }

    fn tasks_by_project(&self, id: ProjectId) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| task.project_id == id)
            .collect()
    }

    fn tasks_by_workspace(&self, id: WorkspaceId) -> Vec<&Task> {
        self.tasks
            .values()
            .filter(|task| {
                self.project(task.project_id)
                    .is_some_and(|project| project.workspace_id == id)
            })
            .collect()
    }

    fn set_params(
        &mut self,
        item: ItemId,
        params: ParamOverride<WorkspaceParams>,
    ) -> StorageResult<()> {
        match item {
            ItemId::Workspace(id) => {
                let ParamOverride::Custom(value) = params else {
                    return Err(StorageError::WorkspaceCannotInherit);
                };
                self.workspaces
                    .get_mut(&id)
                    .ok_or(StorageError::MissingWorkspace(id))?
                    .params = value;
            }
            ItemId::Project(id) => {
                self.projects
                    .get_mut(&id)
                    .ok_or(StorageError::MissingProject(id))?
                    .params = params
            }
            ItemId::Task(id) => {
                self.tasks
                    .get_mut(&id)
                    .ok_or(StorageError::MissingTask(id))?
                    .params = params
            }
        }
        Ok(())
    }

    fn rename(&mut self, item: ItemId, title: &str) -> StorageResult<()> {
        let title = title.trim();
        if title.is_empty() {
            return Err(StorageError::EmptyTitle);
        }
        let current = match item {
            ItemId::Workspace(id) => {
                &mut self
                    .workspaces
                    .get_mut(&id)
                    .ok_or(StorageError::MissingWorkspace(id))?
                    .title
            }
            ItemId::Project(id) => {
                &mut self
                    .projects
                    .get_mut(&id)
                    .ok_or(StorageError::MissingProject(id))?
                    .title
            }
            ItemId::Task(id) => {
                &mut self
                    .tasks
                    .get_mut(&id)
                    .ok_or(StorageError::MissingTask(id))?
                    .title
            }
        };
        title.clone_into(current);
        Ok(())
    }

    fn save_workspace(&mut self, workspace: Workspace) -> StorageResult<()> {
        self.workspaces.insert(workspace.id, workspace);
        Ok(())
    }

    fn save_project(&mut self, project: Project) -> StorageResult<()> {
        if !self.workspaces.contains_key(&project.workspace_id) {
            return Err(StorageError::MissingWorkspace(project.workspace_id));
        }
        self.projects.insert(project.id, project);
        Ok(())
    }

    fn complete_task(&mut self, id: TaskId) -> StorageResult<()> {
        let task = self
            .tasks
            .get_mut(&id)
            .ok_or(StorageError::MissingTask(id))?;
        task.completed = true;
        Ok(())
    }

    fn save_task(&mut self, task: Task) -> StorageResult<()> {
        if !self.projects.contains_key(&task.project_id) {
            return Err(StorageError::MissingProject(task.project_id));
        }
        self.tasks.insert(task.id, task);
        Ok(())
    }

    fn day(&self, date: NaiveDate) -> Option<&WorkDay> {
        self.days.get(&date)
    }

    fn day_mut(&mut self, date: NaiveDate) -> &mut WorkDay {
        self.days.entry(date).or_insert_with(|| WorkDay::new(date))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::money::Currency;
    use crate::model::workspace::{ParamOverride, WorkspaceParams};
    use crate::model::worktime::{TaskSnapshot, WorkTime};
    use crate::viewmodel::today::TimelineEntriesViewModel;
    use chrono::Local;

    const WORKSPACE: WorkspaceId = WorkspaceId(1);
    const PROJECT: ProjectId = ProjectId(2);
    const FIRST: TaskId = TaskId(3);
    const SECOND: TaskId = TaskId(4);

    fn add_two_periods(day: &mut WorkDay, first: TaskId, second: TaskId) {
        let start = crate::core::calendar::start_of_day(day.date())
            .unwrap()
            .to_utc();
        let boundary = start + chrono::Duration::minutes(1);
        day.add_work_time(WorkTime::start_at(Some(snapshot(first)), start))
            .unwrap();
        day.end_active(boundary).unwrap();
        day.add_work_time(WorkTime::start_at(Some(snapshot(second)), boundary))
            .unwrap();
    }

    fn snapshot(id: TaskId) -> TaskSnapshot {
        TaskSnapshot {
            id,
            hourly_rate: crate::model::money::Money::from_cents(1000, Currency::Usd),
        }
    }

    fn project() -> Project {
        Project {
            id: PROJECT,
            workspace_id: WORKSPACE,
            title: "Project".into(),
            params: ParamOverride::default(),
        }
    }

    fn task(id: TaskId, title: &str) -> Task {
        Task {
            id,
            project_id: PROJECT,
            title: title.into(),
            description: String::new(),
            completed: false,
            params: ParamOverride::default(),
        }
    }

    fn workspace(rate: &str) -> Workspace {
        Workspace {
            id: WORKSPACE,
            title: "Test".into(),
            params: WorkspaceParams::parse_rate(rate, Currency::Usd).unwrap(),
        }
    }

    fn storage_with_project() -> MemoryStorage {
        let mut storage = MemoryStorage::new();
        storage.save_workspace(workspace("10")).unwrap();
        storage.save_project(project()).unwrap();
        storage
    }

    #[test]
    fn workspace_queries_include_all_child_projects_and_only_their_tasks() {
        use std::collections::HashSet;

        let mut storage = storage_with_project();
        let store: &mut dyn Storage = &mut storage;
        let other = WorkspaceId(2);
        let sibling = ProjectId(3);
        let outside = ProjectId(4);
        store
            .save_workspace(Workspace {
                id: other,
                ..workspace("20")
            })
            .unwrap();
        store
            .save_project(Project {
                id: sibling,
                ..project()
            })
            .unwrap();
        store
            .save_project(Project {
                id: outside,
                workspace_id: other,
                ..project()
            })
            .unwrap();
        store.save_task(task(FIRST, "First")).unwrap();
        store
            .save_task(Task {
                project_id: sibling,
                ..task(SECOND, "Second")
            })
            .unwrap();
        store
            .save_task(Task {
                project_id: outside,
                ..task(TaskId(5), "Outside")
            })
            .unwrap();

        let workspaces: HashSet<_> = store.workspaces().iter().map(|w| w.id).collect();
        assert_eq!(workspaces, HashSet::from([WORKSPACE, other]));
        let projects: HashSet<_> = store
            .projects_by_workspace(WORKSPACE)
            .iter()
            .map(|p| p.id)
            .collect();
        assert_eq!(projects, HashSet::from([PROJECT, sibling]));
        let tasks: HashSet<_> = store
            .tasks_by_workspace(WORKSPACE)
            .iter()
            .map(|t| t.id)
            .collect();
        assert_eq!(tasks, HashSet::from([FIRST, SECOND]));
        assert!(
            store
                .tasks_by_project(PROJECT)
                .iter()
                .map(|t| t.id)
                .eq([FIRST])
        );
    }

    #[test]
    fn completing_a_task_keeps_its_history_and_project_link() {
        let mut storage = storage_with_project();
        storage.save_task(task(FIRST, "Review")).unwrap();
        storage
            .today_mut()
            .add_work_time(WorkTime::start(Some(snapshot(FIRST))))
            .unwrap();
        storage.complete_task(FIRST).unwrap();
        let period = &storage.today().unwrap().work_times()[0];
        let archived = period.task_id().and_then(|id| storage.task(id)).unwrap();
        assert!(archived.completed);
        assert_eq!(archived.title, "Review");
        assert_eq!(archived.project_id, PROJECT);
        assert_eq!(
            storage.task_params(FIRST).unwrap().hourly_rate.amount(),
            rust_decimal::Decimal::from(10)
        );
        assert_eq!(
            storage.complete_task(SECOND),
            Err(StorageError::MissingTask(SECOND))
        );
    }

    #[test]
    fn collection_queries_return_empty_lists_for_missing_parents() {
        let storage = MemoryStorage::new();
        assert!(storage.workspaces().is_empty());
        assert!(storage.projects_by_workspace(WORKSPACE).is_empty());
        assert!(storage.tasks_by_workspace(WORKSPACE).is_empty());
        assert!(storage.tasks_by_project(PROJECT).is_empty());
    }

    #[test]
    fn hourly_rate_overrides_can_return_to_live_inheritance() {
        let mut storage = storage_with_project();
        storage.save_task(task(FIRST, "Task")).unwrap();
        let workspace = ItemId::Workspace(WORKSPACE);
        let project = ItemId::Project(PROJECT);
        let task = ItemId::Task(FIRST);
        let custom = WorkspaceParams::parse_rate("25.5", Currency::Eur).unwrap();
        let base = WorkspaceParams::parse_rate("60", Currency::Pln).unwrap();
        storage
            .set_params(task, ParamOverride::Custom(custom))
            .unwrap();
        storage
            .set_params(project, ParamOverride::Custom(base))
            .unwrap();
        assert_eq!(storage.task_params(FIRST), Some(&custom));
        storage.set_params(task, ParamOverride::Inherit).unwrap();
        assert_eq!(storage.task_params(FIRST), Some(&base));
        storage.set_params(project, ParamOverride::Inherit).unwrap();
        storage
            .set_params(workspace, ParamOverride::Custom(custom))
            .unwrap();
        assert_eq!(storage.task_params(FIRST), Some(&custom));
        assert_eq!(
            storage.set_params(workspace, ParamOverride::Inherit),
            Err(StorageError::WorkspaceCannotInherit)
        );
        assert_eq!(storage.task_params(FIRST), Some(&custom));
    }

    #[test]
    fn inherited_task_follows_workspace_changes() {
        let mut storage = storage_with_project();
        let store: &mut dyn Storage = &mut storage;
        store.save_task(task(FIRST, "First")).unwrap();
        assert_eq!(
            store.task_params(FIRST).unwrap().hourly_rate.amount(),
            rust_decimal::Decimal::from(10)
        );
        store.save_workspace(workspace("15")).unwrap();
        assert_eq!(
            store.task_params(FIRST).unwrap().hourly_rate.amount(),
            rust_decimal::Decimal::from(15)
        );
    }

    #[test]
    fn task_can_override_project_settings_and_return_to_inheritance() {
        let mut storage = storage_with_project();
        let mut project = project();
        project.params =
            ParamOverride::Custom(WorkspaceParams::parse_rate("20", Currency::Usd).unwrap());
        storage.save_project(project).unwrap();
        let mut custom = task(FIRST, "First");
        custom.params =
            ParamOverride::Custom(WorkspaceParams::parse_rate("0", Currency::Usd).unwrap());
        storage.save_task(custom).unwrap();
        assert_eq!(
            storage.task_params(FIRST).unwrap().hourly_rate.amount(),
            rust_decimal::Decimal::from(0)
        );
        assert_eq!(
            storage
                .project_params(PROJECT)
                .unwrap()
                .hourly_rate
                .amount(),
            rust_decimal::Decimal::from(20)
        );

        storage.save_task(task(FIRST, "First")).unwrap();
        assert_eq!(
            storage.task_params(FIRST).unwrap().hourly_rate.amount(),
            rust_decimal::Decimal::from(20)
        );
    }

    #[test]
    fn unknown_entities_have_no_effective_params() {
        let storage = MemoryStorage::new();
        assert!(storage.project_params(PROJECT).is_none());
        assert!(storage.task_params(FIRST).is_none());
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
        add_two_periods(storage.today_mut(), FIRST, FIRST);
        storage.rename(ItemId::Task(FIRST), "Renamed").unwrap();
        assert!(
            TimelineEntriesViewModel
                .entries_at(&storage, Local::now())
                .map(|entry| (entry.parents, entry.title))
                .eq([(Some(["Test", "Project"]), "Renamed"); 2])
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
        storage
            .today_mut()
            .add_work_time(WorkTime::start(Some(snapshot(FIRST))))
            .unwrap();
        assert!(
            TimelineEntriesViewModel
                .entries_at(&storage, Local::now())
                .map(|entry| entry.title)
                .eq(["Unknown task"])
        );
    }

    #[test]
    fn reading_today_does_not_create_a_day() {
        let storage = MemoryStorage::new();
        assert!(storage.today().is_none());
        assert_eq!(
            TimelineEntriesViewModel
                .entries_at(&storage, Local::now())
                .count(),
            0
        );
        assert!(storage.days.is_empty());
    }

    #[test]
    fn days_are_unique_and_chronological_across_years() {
        let mut storage = MemoryStorage::new();
        let december = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let january = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        storage.day_mut(january);
        storage.day_mut(december);
        storage.day_mut(january);

        assert!(
            storage
                .days
                .values()
                .map(WorkDay::date)
                .eq([december, january])
        );
    }

    #[test]
    fn today_reuses_one_day_and_keeps_periods_in_order() {
        let mut storage = storage_with_project();
        storage.save_task(task(FIRST, "First")).unwrap();
        storage.save_task(task(SECOND, "Second")).unwrap();
        let today = Local::now().date_naive();
        let yesterday = today.pred_opt().unwrap();
        let yesterday_noon = yesterday
            .and_hms_opt(12, 0, 0)
            .unwrap()
            .and_local_timezone(Local)
            .earliest()
            .unwrap()
            .to_utc();
        storage
            .day_mut(yesterday)
            .add_work_time(WorkTime::start_at(Some(snapshot(SECOND)), yesterday_noon))
            .unwrap();
        assert!(storage.today().is_none());

        let store: &mut dyn Storage = &mut storage;
        add_two_periods(store.today_mut(), FIRST, SECOND);
        assert_eq!(store.today().unwrap().date(), today);
        assert!(
            TimelineEntriesViewModel
                .entries_at(store, Local::now())
                .map(|entry| entry.title)
                .eq(["First", "Second"])
        );
        assert_eq!(storage.days.len(), 2);
        assert_eq!(
            storage.days[&yesterday].work_times()[0].task_id(),
            Some(SECOND)
        );
    }
}
