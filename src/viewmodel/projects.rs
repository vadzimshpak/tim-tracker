use crate::core::storage::{Storage, StorageError, StorageResult};
use crate::model::workspace::{Project, ProjectId, Task, Workspace, WorkspaceId};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectLevel {
    #[default]
    Workspaces,
    Projects(WorkspaceId),
    Tasks(ProjectId),
    Archive(ProjectId),
}

pub enum ProjectData {
    Workspaces(Vec<Workspace>),
    Projects {
        workspace: Workspace,
        projects: Vec<Project>,
    },
    Tasks {
        workspace: Workspace,
        project: Project,
        tasks: Vec<Task>,
    },
}

impl ProjectData {
    pub fn path(&self) -> Option<(&Workspace, Option<&Project>)> {
        match self {
            Self::Workspaces(_) => None,
            Self::Projects { workspace, .. } => Some((workspace, None)),
            Self::Tasks {
                workspace, project, ..
            } => Some((workspace, Some(project))),
        }
    }
}

impl ProjectLevel {
    pub fn load(self, storage: &dyn Storage) -> StorageResult<ProjectData> {
        let workspace = |id| {
            storage
                .workspace(id)?
                .ok_or(StorageError::MissingWorkspace(id))
        };
        Ok(match self {
            Self::Workspaces => {
                let mut spaces = storage.workspaces()?;
                spaces.sort_unstable_by_key(|w| w.id.0);
                ProjectData::Workspaces(spaces)
            }
            Self::Projects(id) => {
                let mut projects = storage.projects_by_workspace(id)?;
                projects.sort_unstable_by_key(|p| p.id.0);
                ProjectData::Projects {
                    workspace: workspace(id)?,
                    projects,
                }
            }
            Self::Tasks(id) | Self::Archive(id) => {
                let project = storage
                    .project(id)?
                    .ok_or(StorageError::MissingProject(id))?;
                let mut tasks = storage.tasks_by_project(id)?;
                tasks.retain(|t| t.completed == matches!(self, Self::Archive(_)));
                tasks.sort_unstable_by_key(|t| t.id.0);
                ProjectData::Tasks {
                    workspace: workspace(project.workspace_id)?,
                    project,
                    tasks,
                }
            }
        })
    }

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
