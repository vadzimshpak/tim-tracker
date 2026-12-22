use super::timeline::TimelineViewModel;
use super::timeline_entries::TimelineEntriesViewModel;

#[derive(Default)]
pub struct TodayViewModel {
    pub timeline: TimelineViewModel,
    pub entries: TimelineEntriesViewModel,
    timer_running: bool,
}

impl TodayViewModel {
    pub fn is_timer_running(&self) -> bool {
        self.timer_running
    }

    pub fn toggle_timer(&mut self) {
        self.timer_running = !self.timer_running;
    }
}
