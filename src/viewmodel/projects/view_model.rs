use super::{ProjectData, ProjectLevel};
use crate::core::storage::{Storage, StorageResult};

pub struct ProjectsViewModel {
    pub level: ProjectLevel,
    pub data: ProjectData,
}

impl Default for ProjectsViewModel {
    fn default() -> Self {
        Self {
            level: ProjectLevel::Workspaces,
            data: ProjectData::Workspaces(Vec::new()),
        }
    }
}

impl ProjectsViewModel {
    pub fn clear_data(&mut self) {
        self.data = ProjectData::Workspaces(Vec::new());
    }

    pub fn refresh(&mut self, storage: &dyn Storage) -> StorageResult<()> {
        self.data = self.level.load(storage)?;
        Ok(())
    }

    pub fn add(&self, storage: &mut dyn Storage) -> StorageResult<()> {
        self.level.add(storage)
    }
}
