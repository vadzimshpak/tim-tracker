use crate::core::storage::{Storage, StorageResult};
use crate::model::workspace::{TaskId, WorkspaceParams};

#[derive(Default)]
pub(crate) struct SelectionState {
    pub task: Option<TaskId>,
    pub path: Option<[String; 3]>,
    pub rate: Option<WorkspaceParams>,
}

impl SelectionState {
    pub fn refresh(&mut self, storage: &dyn Storage) -> StorageResult<()> {
        if let Some(id) = self.task {
            self.path = storage.task_path(id)?;
            self.rate = storage.task_params(id)?;
        } else {
            self.clear_details();
        }
        Ok(())
    }

    pub fn clear_details(&mut self) {
        self.path = None;
        self.rate = None;
    }
}
