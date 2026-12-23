use crate::core::storage::{Storage, StorageError, StorageResult};
use crate::model::money::Currency;
use crate::model::workspace::{ItemId, ParamOverride, WorkspaceParams};

pub struct RateSettings {
    pub current: WorkspaceParams,
    pub parent: Option<WorkspaceParams>,
    pub inherited: bool,
}

impl RateSettings {
    pub fn load(storage: &dyn Storage, item: ItemId) -> StorageResult<Self> {
        let (parent, custom) = match item {
            ItemId::Workspace(id) => (
                None,
                Some(
                    storage
                        .workspace(id)?
                        .ok_or(StorageError::MissingWorkspace(id))?
                        .params,
                ),
            ),
            ItemId::Project(id) => {
                let project = storage
                    .project(id)?
                    .ok_or(StorageError::MissingProject(id))?;
                (
                    Some(
                        storage
                            .workspace(project.workspace_id)?
                            .ok_or(StorageError::MissingWorkspace(project.workspace_id))?
                            .params,
                    ),
                    project.params.custom(),
                )
            }
            ItemId::Task(id) => {
                let task = storage.task(id)?.ok_or(StorageError::MissingTask(id))?;
                (
                    Some(
                        storage
                            .project_params(task.project_id)?
                            .ok_or(StorageError::MissingProject(task.project_id))?,
                    ),
                    task.params.custom(),
                )
            }
        };
        let current = custom.or(parent).ok_or(StorageError::InvalidRate)?;
        Ok(Self {
            current,
            parent,
            inherited: custom.is_none(),
        })
    }

    pub fn save(
        storage: &mut dyn Storage,
        item: ItemId,
        inherited: bool,
        amount: &str,
        currency: Currency,
    ) -> StorageResult<()> {
        let params = if inherited {
            ParamOverride::Inherit
        } else {
            ParamOverride::Custom(
                WorkspaceParams::parse_rate(amount, currency).ok_or(StorageError::InvalidRate)?,
            )
        };
        storage.set_params(item, params)
    }
}
