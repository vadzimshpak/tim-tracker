use crate::core::storage::{Storage, StorageResult};
use crate::model::workspace::{ProjectId, WorkspaceId};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectLevel {
    #[default]
    Workspaces,
    Projects(WorkspaceId),
    Tasks(ProjectId),
    Archive(ProjectId),
}

impl ProjectLevel {
    pub fn add(self, storage: &mut dyn Storage) -> StorageResult<()> {
        match self {
            Self::Workspaces => {
                let items = storage.workspaces()?;
                let title = next_title("Workspace", items.iter().map(|w| w.title.as_str()));
                storage.create_workspace(&title)?;
            }
            Self::Projects(id) => {
                let items = storage.projects_by_workspace(id)?;
                let title = next_title("Project", items.iter().map(|p| p.title.as_str()));
                storage.create_project(id, &title)?;
            }
            Self::Tasks(id) | Self::Archive(id) => {
                let items = storage.tasks_by_project(id)?;
                let title = next_title("Task", items.iter().map(|t| t.title.as_str()));
                storage.create_task(id, &title)?;
            }
        }
        Ok(())
    }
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
    use crate::model::workspace::TaskId;
    use crate::storage::memory::MemoryStorage;
    use crate::viewmodel::today::TodayViewModel;

    #[test]
    fn new_items_have_unique_ids_and_numbering_local_to_each_parent() {
        let mut storage = MemoryStorage::default();
        let mut today = TodayViewModel::default();
        today
            .toggle_timer(
                &mut storage,
                None,
                crate::viewmodel::today::ClockReading::now(),
            )
            .unwrap();
        for n in 1..=2 {
            ProjectLevel::Workspaces.add(&mut storage).unwrap();
            let workspace = WorkspaceId(n);
            ProjectLevel::Projects(workspace).add(&mut storage).unwrap();
            let project = storage.project(ProjectId(n)).unwrap().unwrap();
            assert_eq!(project.workspace_id, workspace);
            assert_eq!(project.title, "Project 1");
            ProjectLevel::Tasks(ProjectId(n)).add(&mut storage).unwrap();
            let tasks = storage.tasks_by_workspace(workspace).unwrap();
            assert_eq!(tasks.len(), 1);
            assert_eq!(tasks[0].title, "Task 1");
        }
        let level = ProjectLevel::Tasks(ProjectId(1));
        level.add(&mut storage).unwrap();
        assert_eq!(storage.task(TaskId(3)).unwrap().unwrap().title, "Task 2");
        assert_eq!(storage.workspaces().unwrap().len(), 2);
    }
}
