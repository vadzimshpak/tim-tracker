pub(crate) mod rate;
use crate::core::storage::Storage;
use crate::model::workspace::{ItemId, TaskId};
use crate::model::worktime::WorkDayError;
use crate::storage::memory::MemoryStorage;
use crate::view::components::toast::Notice;
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectLevel;
use crate::viewmodel::today::{ClockReading, TimerError, TodayViewModel};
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
        if let Err(TimerError::Day(error)) = &result {
            let message = match error {
                WorkDayError::AlreadyRunning => "This day already has a running timer.",
                WorkDayError::OverlappingPeriod => "This period overlaps an existing entry.",
                WorkDayError::WrongDate | WorkDayError::OutsideDay => {
                    "The period falls outside the workday."
                }
                WorkDayError::NotRunning => "There is no active period to stop.",
                WorkDayError::Period(_) => "The end time is invalid.",
            };
            self.notice = Some(Notice::new("Time entry conflict", message));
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
        if self.today.running_task(self.storage.as_ref()) == Some(id) {
            self.stop_timer(now)?;
        }
        let result = self.storage.complete_task(id).map_err(TimerError::Storage);
        self.handle_timer_result(result)?;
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
