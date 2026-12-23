use super::{Notice, State};
use crate::model::workspace::TaskId;
use crate::viewmodel::today::{ClockReading, TimerError};

impl State {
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
        if self.selection.task == Some(id) {
            self.stop_timer(now)?;
            self.selection.task = None;
        } else {
            self.selection.task = Some(id);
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
        if self.selection.task == Some(id) {
            self.selection.task = None;
        }
        Ok(())
    }
}
