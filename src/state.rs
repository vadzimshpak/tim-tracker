use crate::core::storage::Storage;
use crate::storage::memory::MemoryStorage;
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectLevel;
use crate::viewmodel::today::TodayViewModel;
use rune_kit::shell::PaneState;

pub struct State {
    pub(crate) page: Page,
    pub(crate) sidebar: PaneState,
    pub(crate) projects: ProjectLevel,
    pub(crate) today: TodayViewModel,
    pub(crate) storage: Box<dyn Storage>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            page: Page::default(),
            sidebar: PaneState::new(240.0).range(180.0, 400.0),
            projects: ProjectLevel::default(),
            today: TodayViewModel::default(),
            storage: Box::new(MemoryStorage::default()),
        }
    }
}
