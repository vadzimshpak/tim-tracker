pub(crate) mod rate;
use crate::core::storage::Storage;
use crate::model::workspace::{ItemId, TaskId};
use crate::storage::memory::MemoryStorage;
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectLevel;
use crate::viewmodel::today::TodayViewModel;
use rune::TextEdit;
use rune_kit::shell::PaneState;

pub(crate) struct RenameDraft {
    pub item: ItemId,
    pub editor: TextEdit,
}

pub struct State {
    pub(crate) rate: Option<rate::RateDraft>,
    pub(crate) rename: Option<RenameDraft>,
    pub(crate) page: Page,
    pub(crate) sidebar: PaneState,
    pub(crate) selected_task: TaskId,
    pub(crate) projects: ProjectLevel,
    pub(crate) today: TodayViewModel,
    pub(crate) storage: Box<dyn Storage>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            rate: None,
            rename: None,
            page: Page::default(),
            sidebar: PaneState::new(240.0).range(180.0, 400.0),
            selected_task: TaskId::UNASSIGNED,
            projects: ProjectLevel::default(),
            today: TodayViewModel::default(),
            storage: Box::new(MemoryStorage::default()),
        }
    }
}
