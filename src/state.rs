mod editors;
mod navigation;
mod projects;
pub(crate) mod rate;
mod selection;
mod timer;

use crate::core::storage::Storage;
use crate::view::components::toast::Notice;
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectsViewModel;
use crate::viewmodel::today::TodayViewModel;
use editors::ProjectEditors;
pub(crate) use editors::RenameDraft;
pub(crate) use navigation::NavigationState;
use selection::SelectionState;

pub struct State {
    pub(crate) data_unavailable: bool,
    pub(crate) selection: SelectionState,
    pub(crate) notice: Option<Notice>,
    pub(crate) editors: ProjectEditors,
    pub(crate) navigation: NavigationState,
    pub(crate) projects: ProjectsViewModel,
    pub(crate) today: TodayViewModel,
    storage: Box<dyn Storage>,
}

impl State {
    #[cfg(test)]
    pub(crate) fn test_storage(&self) -> &dyn Storage {
        self.storage.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn test_storage_mut(&mut self) -> &mut dyn Storage {
        self.storage.as_mut()
    }

    #[cfg(test)]
    pub(crate) fn on_page(page: Page) -> Self {
        let mut state = Self::default();
        state.navigation.page = page;
        state
    }

    pub(crate) fn refresh(&mut self) {
        let now = self.today.last_tick().unwrap_or_else(chrono::Local::now);
        self.refresh_at(now);
    }

    pub(crate) fn refresh_at(&mut self, now: chrono::DateTime<chrono::Local>) {
        if let Err(error) = self.load_page(now) {
            self.selection.clear_details();
            self.projects.clear_data();
            self.today.entries = Default::default();
            self.data_unavailable = true;
            self.report_storage_error(&error);
        } else {
            self.data_unavailable = false;
        }
    }

    fn load_page(
        &mut self,
        now: chrono::DateTime<chrono::Local>,
    ) -> crate::core::storage::StorageResult<()> {
        let storage = self.storage.as_ref();
        self.selection.refresh(storage)?;
        match self.navigation.page {
            Page::Projects => self.projects.refresh(storage)?,
            Page::Today => {
                self.today.entries =
                    crate::viewmodel::today::TimelineEntriesViewModel::load(storage, now)?
            }
            _ => {}
        }
        Ok(())
    }

    fn report_storage_error(&mut self, error: &crate::core::storage::StorageError) {
        self.notice = Some(Notice::new("Storage error", error.to_string()));
    }

    pub(crate) fn with_storage(storage: Box<dyn Storage>) -> Self {
        Self {
            data_unavailable: false,
            selection: SelectionState::default(),
            notice: None,
            navigation: NavigationState::default(),
            editors: ProjectEditors::default(),
            projects: ProjectsViewModel::default(),
            today: TodayViewModel::default(),
            storage,
        }
    }
}

#[cfg(test)]
impl Default for State {
    fn default() -> Self {
        Self::with_storage(Box::new(crate::storage::memory::MemoryStorage::default()))
    }
}
