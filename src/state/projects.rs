use super::{State, rate::RateDraft};
use crate::core::storage::StorageError;
use crate::model::workspace::ItemId;
use crate::viewmodel::projects::ProjectLevel;

impl State {
    pub(crate) fn open_project_level(&mut self, level: ProjectLevel) {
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
