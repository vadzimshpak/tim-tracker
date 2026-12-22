use crate::core::storage::{Storage, StorageError};
use crate::model::workspace::{
    Project, ProjectId, Task, TaskId, Workspace, WorkspaceId, WorkspaceParams,
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectLevel {
    #[default]
    Workspaces,
    Projects(WorkspaceId),
    Tasks(ProjectId),
    Archive(ProjectId),
}

impl ProjectLevel {
    pub fn add(self, storage: &mut dyn Storage) -> Result<(), StorageError> {
        match self {
            Self::Workspaces => {
                let id = next_id(|id| storage.workspace(WorkspaceId(id)).is_some())?;
                storage.save_workspace(Workspace {
                    id: WorkspaceId(id),
                    title: next_title(
                        "Workspace",
                        storage.workspaces().iter().map(|w| w.title.as_str()),
                    ),
                    params: WorkspaceParams::default(),
                });
                Ok(())
            }
            Self::Projects(workspace_id) => {
                let id = next_id(|id| storage.project(ProjectId(id)).is_some())?;
                let projects = storage.projects_by_workspace(workspace_id);
                let title = next_title("Project", projects.iter().map(|p| p.title.as_str()));
                storage.save_project(Project {
                    id: ProjectId(id),
                    workspace_id,
                    title,
                    params: Default::default(),
                })
            }
            Self::Tasks(project_id) | Self::Archive(project_id) => {
                let id = next_id(|id| storage.task(TaskId(id)).is_some())?;
                let tasks = storage.tasks_by_project(project_id);
                let title = next_title("Task", tasks.iter().map(|t| t.title.as_str()));
                storage.save_task(Task {
                    id: TaskId(id),
                    project_id,
                    title,
                    description: String::new(),
                    completed: false,
                    params: Default::default(),
                })
            }
        }
    }
}

// Zero belongs to the built-in timer hierarchy.
fn next_id(in_use: impl Fn(u64) -> bool) -> Result<u64, StorageError> {
    (1..=u64::MAX)
        .find(|&id| !in_use(id))
        .ok_or(StorageError::IdExhausted)
}

fn next_title<'a>(prefix: &str, titles: impl Iterator<Item = &'a str>) -> String {
    let used: std::collections::HashSet<_> = titles.collect();
    let mut index = 1;
    loop {
        let title = format!("{prefix} {index}");
        if !used.contains(title.as_str()) {
            return title;
        }
        index += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::memory::MemoryStorage;
    use crate::viewmodel::today::TodayViewModel;

    #[test]
    fn new_items_have_unique_ids_and_numbering_local_to_each_parent() {
        let mut storage = MemoryStorage::default();
        let mut today = TodayViewModel::default();
        today
            .toggle_timer(&mut storage, TaskId::UNASSIGNED, chrono::Local::now())
            .unwrap();
        for n in 1..=2 {
            ProjectLevel::Workspaces.add(&mut storage).unwrap();
            let workspace = WorkspaceId(n);
            ProjectLevel::Projects(workspace).add(&mut storage).unwrap();
            let project = storage.project(ProjectId(n)).unwrap();
            assert_eq!(project.workspace_id, workspace);
            assert_eq!(project.title, "Project 1");
            ProjectLevel::Tasks(ProjectId(n)).add(&mut storage).unwrap();
            let tasks = storage.tasks_by_workspace(workspace);
            assert_eq!(tasks.len(), 1);
            assert_eq!(tasks[0].title, "Task 1");
        }
        let level = ProjectLevel::Tasks(ProjectId(1));
        level.add(&mut storage).unwrap();
        assert_eq!(storage.task(TaskId(3)).unwrap().title, "Task 2");
        assert_eq!(storage.workspaces().len(), 3);
        assert_eq!(
            storage.task_path(TaskId::UNASSIGNED),
            Some(["Default", "Default", "Unassigned"])
        );
    }
}
