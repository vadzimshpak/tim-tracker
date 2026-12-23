use crate::core::storage::{Storage, StorageError};
use crate::model::workspace::{Currency, ItemId, ParamOverride, WorkspaceParams};
use rune::TextEdit;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Mode,
    Currency,
}

pub struct RateDraft {
    pub item: ItemId,
    pub rate: TextEdit,
    pub currency: Currency,
    pub parent: Option<WorkspaceParams>,
    pub inherited: bool,
    pub menu: Option<Menu>,
    pub error: Option<&'static str>,
}

impl RateDraft {
    pub fn open(storage: &dyn Storage, item: ItemId) -> Option<Self> {
        let (parent, custom) = match item {
            ItemId::Workspace(id) => (None, Some(storage.workspace(id)?.params)),
            ItemId::Project(id) => {
                let project = storage.project(id)?;
                (
                    Some(storage.workspace(project.workspace_id)?.params),
                    project.params.custom(),
                )
            }
            ItemId::Task(id) => {
                let task = storage.task(id)?;
                (
                    Some(*storage.project_params(task.project_id)?),
                    task.params.custom(),
                )
            }
        };
        let current = custom.or(parent)?;
        let mut rate = TextEdit::new(current.rate().to_string());
        rate.set_selection(0, rate.text.len());
        Some(Self {
            item,
            rate,
            currency: current.currency(),
            parent,
            inherited: custom.is_none(),
            menu: None,
            error: None,
        })
    }

    pub fn save(&self, storage: &mut dyn Storage) -> Result<(), StorageError> {
        let params = if self.inherited {
            ParamOverride::Inherit
        } else {
            let rate = self
                .rate
                .text
                .trim()
                .replace(',', ".")
                .parse()
                .map_err(|_| StorageError::InvalidRate)?;
            ParamOverride::Custom(
                WorkspaceParams::new(rate, self.currency).ok_or(StorageError::InvalidRate)?,
            )
        };
        storage.set_params(self.item, params)
    }
}
