use super::{Notice, State};
use crate::model::TaskId;
use crate::viewmodel::today::{ClockReading, TimerError};

impl State {
    pub(crate) fn active_earnings(
        &mut self,
    ) -> Result<Option<crate::model::Money>, crate::core::storage::StorageError> {
        self.today.active_earnings(self.storage.as_ref())
    }

    pub(crate) fn toggle_timer(&mut self, now: ClockReading) -> Result<(), TimerError> {
        if !self.today.is_timer_running() && self.selection.task.is_none() {
            self.notice = Some(Notice::TaskRequired);
            return Ok(());
        }
        let result = self
            .today
            .toggle_timer(self.storage.as_mut(), self.selection.task, now);
        self.handle_timer_result(result)?;
        self.refresh_at(now.wall);
        Ok(())
    }

    pub(crate) fn follow_clock(&mut self, now: ClockReading) -> Result<(), TimerError> {
        let result = self.today.follow_clock(self.storage.as_mut(), now);
        self.handle_timer_result(result)
    }

    fn handle_timer_result(&mut self, result: Result<(), TimerError>) -> Result<(), TimerError> {
        if matches!(result, Err(TimerError::RolloverConflict)) {
            self.notice = Some(Notice::new(
                "Timer stopped",
                "Tracking stopped at the start of a day that already contains time entries. Existing entries were preserved.",
            ));
            return Ok(());
        }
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

    pub(crate) fn stop_timer(&mut self, now: ClockReading) -> Result<(), TimerError> {
        let result = self.today.stop_timer(self.storage.as_mut(), now);
        self.handle_timer_result(result)
    }

    pub(crate) fn toggle_task_selection(
        &mut self,
        id: TaskId,
        now: ClockReading,
    ) -> Result<(), TimerError> {
        if self.selection.task == Some(id) {
            self.stop_timer(now)?;
            self.selection.task = None;
        } else {
            self.selection.task = Some(id);
            if matches!(self.notice, Some(Notice::TaskRequired)) {
                self.notice = None;
            }
        }
        self.refresh();
        Ok(())
    }

    pub(crate) fn complete_task(
        &mut self,
        id: TaskId,
        now: ClockReading,
    ) -> Result<(), TimerError> {
        let result = self.today.complete_task(self.storage.as_mut(), id, now);
        self.handle_timer_result(result)?;
        if self.selection.task == Some(id) {
            self.selection.task = None;
        }
        self.refresh();
        Ok(())
    }
}
