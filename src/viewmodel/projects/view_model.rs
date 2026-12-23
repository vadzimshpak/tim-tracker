use super::{ProjectData, ProjectLevel};
use crate::core::storage::{Storage, StorageResult};
use crate::viewmodel::LoadState;

pub struct ProjectsViewModel {
    pub level: ProjectLevel,
    pub data: LoadState<ProjectData>,
}

impl Default for ProjectsViewModel {
    fn default() -> Self {
        Self {
            level: ProjectLevel::Workspaces,
            data: LoadState::Ready(ProjectData::Workspaces(Vec::new())),
        }
    }
}

impl ProjectsViewModel {
    pub fn refresh(&mut self, storage: &dyn Storage) {
        self.data = self.level.load(storage).into();
    }

    pub fn add(&self, storage: &mut dyn Storage) -> StorageResult<()> {
        self.level.add(storage)
    }
}
