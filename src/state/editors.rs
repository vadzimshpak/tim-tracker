use super::rate::RateDraft;
use crate::model::workspace::ItemId;
use rune::TextEdit;

#[derive(Default)]
pub(crate) struct ProjectEditors {
    pub rate: Option<RateDraft>,
    pub rename: Option<RenameDraft>,
}

pub(crate) struct RenameDraft {
    pub item: ItemId,
    pub editor: TextEdit,
}
