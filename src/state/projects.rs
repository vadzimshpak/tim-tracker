use super::{State, rate::RateDraft};
use crate::core::storage::StorageError;
use crate::model::{ItemId, TaskId};
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectLevel;

impl State {
    pub(crate) fn open_task(&mut self, id: TaskId) {
        let task = match self
            .storage
            .task(id)
            .and_then(|task| task.ok_or(StorageError::MissingTask(id)))
        {
            Ok(task) => task,
            Err(error) => {
                self.report_storage_error(&error);
                return;
            }
        };
        self.today.calendar = None;
        self.today.history = None;
        self.navigation.page = Page::Projects;
        self.navigation.linked_task = Some(id);
        self.projects.level = if task.is_completed() {
            ProjectLevel::Archive(task.project_id)
        } else {
            ProjectLevel::Tasks(task.project_id)
        };
        self.refresh();
    }

    pub(crate) fn open_project_level(&mut self, level: ProjectLevel) {
        self.navigation.linked_task = None;
        self.projects.level = level;
        self.refresh();
    }

    pub(crate) fn add_project_item(&mut self) -> bool {
        if let Err(error) = self.projects.add(self.storage.as_mut()) {
            self.report_storage_error(&error);
            return false;
        }
        self.refresh();
        true
    }

    pub(crate) fn save_rename(&mut self) {
        let Some(draft) = &self.editors.rename else {
            return;
        };
        if draft.editor.text.trim().is_empty() {
            return;
        }
        if let Err(error) = self.storage.rename(draft.item, &draft.editor.text) {
            self.report_storage_error(&error);
            return;
        }
        self.editors.rename = None;
        self.refresh();
    }

    pub(crate) fn open_rate(&mut self, item: ItemId) {
        match RateDraft::open(self.storage.as_ref(), item) {
            Ok(draft) => self.editors.rate = Some(draft),
            Err(error) => self.report_storage_error(&error),
        }
    }

    pub(crate) fn save_rate(&mut self) {
        let Some(draft) = &mut self.editors.rate else {
            return;
        };
        match draft.save(self.storage.as_mut()) {
            Ok(()) => {
                self.editors.rate = None;
                self.refresh();
            }
            Err(StorageError::InvalidRate) => {
                draft.error = Some("Enter a nonnegative rate with up to 2 decimal places.")
            }
            Err(_) => draft.error = Some("Could not save this rate."),
        }
    }
}
