pub(crate) mod rate;
use crate::core::storage::Storage;
use crate::model::workspace::{ItemId, TaskId};
use crate::storage::memory::MemoryStorage;
use crate::view::components::toast::Notice;
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectLevel;
use crate::viewmodel::today::{TimerError, TodayViewModel};
use rune::TextEdit;
use rune_kit::shell::PaneState;

pub(crate) struct RenameDraft {
    pub item: ItemId,
    pub editor: TextEdit,
}

pub struct State {
    pub(crate) notice: Option<Notice>,
    pub(crate) rate: Option<rate::RateDraft>,
    pub(crate) rename: Option<RenameDraft>,
    pub(crate) page: Page,
    pub(crate) sidebar: PaneState,
    pub(crate) selected_task: Option<TaskId>,
    pub(crate) projects: ProjectLevel,
    pub(crate) today: TodayViewModel,
    pub(crate) storage: Box<dyn Storage>,
}

impl State {
    pub(crate) fn toggle_task_selection(
        &mut self,
        id: TaskId,
        now: chrono::DateTime<chrono::Local>,
    ) -> Result<(), TimerError> {
        if self.selected_task == Some(id) {
            self.today.stop_timer(self.storage.as_mut(), now)?;
            self.selected_task = None;
        } else {
            self.selected_task = Some(id);
        }
        Ok(())
    }

    pub(crate) fn complete_task(
        &mut self,
        id: TaskId,
        now: chrono::DateTime<chrono::Local>,
    ) -> Result<(), TimerError> {
        let storage = self.storage.as_mut();
        if self.today.running_task(storage) == Some(id) {
            self.today.stop_timer(storage, now)?;
        }
        storage.complete_task(id).map_err(TimerError::Storage)?;
        if self.selected_task == Some(id) {
            self.selected_task = None;
        }
        Ok(())
    }
}

impl Default for State {
    fn default() -> Self {
        Self {
            notice: None,
            rate: None,
            rename: None,
            page: Page::default(),
            sidebar: PaneState::new(240.0).range(180.0, 400.0),
            selected_task: None,
            projects: ProjectLevel::default(),
            today: TodayViewModel::default(),
            storage: Box::new(MemoryStorage::default()),
        }
    }
}
