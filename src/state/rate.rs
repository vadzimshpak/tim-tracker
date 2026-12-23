use crate::core::storage::{Storage, StorageResult};
use crate::model::money::Currency;
use crate::model::workspace::{ItemId, WorkspaceParams};
use crate::viewmodel::projects::RateSettings;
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
    pub fn open(storage: &dyn Storage, item: ItemId) -> StorageResult<Self> {
        let RateSettings {
            current,
            parent,
            inherited,
        } = RateSettings::load(storage, item)?;
        let mut rate = TextEdit::new(current.hourly_rate.amount().to_string());
        rate.set_selection(0, rate.text.len());
        Ok(Self {
            item,
            rate,
            currency: current.hourly_rate.currency(),
            parent,
            inherited,
            menu: None,
            error: None,
        })
    }

    pub fn save(&self, storage: &mut dyn Storage) -> StorageResult<()> {
        RateSettings::save(
            storage,
            self.item,
            self.inherited,
            &self.rate.text,
            self.currency,
        )
    }
}
