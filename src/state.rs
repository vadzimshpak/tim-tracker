pub(crate) mod rate;
use crate::core::storage::Storage;
use crate::model::workspace::{ItemId, TaskId, WorkspaceParams};

use crate::view::components::toast::Notice;
use crate::view::navigation::Page;
use crate::viewmodel::projects::{ProjectData, ProjectLevel};
use crate::viewmodel::today::{ClockReading, TimerError, TodayViewModel};
use rune::TextEdit;
use rune_kit::shell::PaneState;

pub(crate) struct RenameDraft {
    pub item: ItemId,
    pub editor: TextEdit,
}

#[derive(Default)]
pub(crate) struct Selection {
    pub path: Option<[String; 3]>,
    pub rate: Option<WorkspaceParams>,
}

pub struct State {
    pub(crate) data_unavailable: bool,
    pub(crate) selection: Selection,
    pub(crate) project_data: ProjectData,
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
    pub(crate) fn refresh(&mut self) {
        let now = self.today.last_tick().unwrap_or_else(chrono::Local::now);
        self.refresh_at(now);
    }

    pub(crate) fn refresh_at(&mut self, now: chrono::DateTime<chrono::Local>) {
        if let Err(error) = self.load_page(now) {
            self.selection = Selection::default();
            self.project_data = ProjectData::Workspaces(Vec::new());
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
        self.selection = match self.selected_task {
            Some(id) => Selection {
                path: storage.task_path(id)?,
                rate: storage.task_params(id)?,
            },
            None => Selection::default(),
        };
        match self.page {
            Page::Projects => self.project_data = self.projects.load(storage)?,
            Page::Today => {
                self.today.entries =
                    crate::viewmodel::today::TimelineEntriesViewModel::load(storage, now)?
            }
            _ => {}
        }
        Ok(())
    }

    pub(crate) fn report_storage_error(&mut self, error: &crate::core::storage::StorageError) {
        self.notice = Some(Notice::new("Storage error", error.to_string()));
    }

    pub(crate) fn handle_timer_result(
        &mut self,
        result: Result<(), TimerError>,
    ) -> Result<(), TimerError> {
        if matches!(result, Err(TimerError::ClockChanged)) {
            self.notice = Some(Notice::new(
                "System time changed",
                "The timer stopped at the last confirmed time. Restart it to continue tracking.",
            ));
            // The period is already closed, so selection and completion can proceed.
            return Ok(());
        }
        if let Err(TimerError::Storage(error)) = &result {
            self.report_storage_error(error);
        }

        result
    }

    fn stop_timer(&mut self, now: ClockReading) -> Result<(), TimerError> {
        let result = self.today.stop_timer(self.storage.as_mut(), now);
        self.handle_timer_result(result)
    }

    pub(crate) fn toggle_task_selection(
        &mut self,
        id: TaskId,
        now: ClockReading,
    ) -> Result<(), TimerError> {
        if self.selected_task == Some(id) {
            self.stop_timer(now)?;
            self.selected_task = None;
        } else {
            self.selected_task = Some(id);
        }
        Ok(())
    }

    pub(crate) fn complete_task(
        &mut self,
        id: TaskId,
        now: ClockReading,
    ) -> Result<(), TimerError> {
        let result = self.today.complete_task(self.storage.as_mut(), id, now);
        self.handle_timer_result(result)?;
        if self.selected_task == Some(id) {
            self.selected_task = None;
        }
        Ok(())
    }
}

impl State {
    pub(crate) fn with_storage(storage: Box<dyn Storage>) -> Self {
        Self {
            data_unavailable: false,
            selection: Selection::default(),
            project_data: ProjectData::Workspaces(Vec::new()),
            notice: None,
            rate: None,
            rename: None,
            page: Page::default(),
            sidebar: PaneState::new(240.0).range(180.0, 400.0),
            selected_task: None,
            projects: ProjectLevel::default(),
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
