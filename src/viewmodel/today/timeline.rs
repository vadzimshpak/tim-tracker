use std::ops::RangeInclusive;

const LAST_MINUTE_OF_DAY: i32 = 24 * 60 - 1;
const MINUTES_PER_TICK: f32 = 5.0;

pub struct TimelineViewModel {
    pub(crate) viewport_width: f32,
    selected_minute: i32,
    second: u32,
    remainder: f32,
    half_span: f32,
}

impl Default for TimelineViewModel {
    fn default() -> Self {
        Self {
            viewport_width: 0.0,
            selected_minute: 14 * 60,
            second: 0,
            remainder: 0.0,
            half_span: 120.0,
        }
    }
}

impl TimelineViewModel {
    // Keep both halves symmetric at every zoom level.
    pub fn visible_minutes(&self) -> i32 {
        2 * self.half_span.round() as i32
    }

    pub fn start_minute(&self) -> i32 {
        self.selected_minute - self.visible_minutes() / 2
    }

    pub fn visible_day_minutes(&self) -> RangeInclusive<i32> {
        let start = self.start_minute();
        start.max(0)..=(start + self.visible_minutes()).min(LAST_MINUTE_OF_DAY)
    }

    pub fn selected_minute(&self) -> i32 {
        self.selected_minute
    }

    pub fn start_second(&self) -> i32 {
        self.start_minute() * 60 + self.second as i32
    }

    pub fn select_time(&mut self, time: chrono::NaiveTime) {
        use chrono::Timelike;
        self.selected_minute = (time.num_seconds_from_midnight() / 60) as i32;
        self.second = time.second();
        self.remainder = 0.0;
    }

    pub fn zoom(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.half_span = (self.half_span / factor).clamp(15.0, 720.0);
        }
    }

    pub fn scroll(&mut self, delta: f32) {
        self.scroll_minutes(delta * MINUTES_PER_TICK);
    }

    pub fn scroll_minutes(&mut self, delta: f32) {
        if !delta.is_finite() {
            return;
        }

        let movement = self.remainder + delta;
        let steps = movement.clamp(
            -self.selected_minute as f32,
            (LAST_MINUTE_OF_DAY - self.selected_minute) as f32,
        );
        if steps.abs() >= 1.0 {
            self.second = 0;
        }
        self.selected_minute += steps.trunc() as i32;
        self.remainder = steps.fract();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ends_of_the_day_are_selectable() {
        let mut vm = TimelineViewModel::default();
        vm.scroll(-1000.0);
        assert_eq!(vm.selected_minute(), 0);
        assert_eq!(vm.visible_day_minutes(), 0..=120);
        vm.scroll(1000.0);
        assert_eq!(vm.selected_minute(), 1439);
        assert_eq!(vm.visible_day_minutes(), 1319..=1439);
    }

    #[test]
    fn fractional_scroll_accumulates_and_resets_at_the_edge() {
        let mut vm = TimelineViewModel::default();
        vm.scroll(-1000.0);
        vm.scroll(-0.1);
        vm.scroll(0.1);
        assert_eq!(vm.selected_minute(), 0);
        vm.scroll(0.1);
        assert_eq!(vm.selected_minute(), 1);
        vm.scroll(-0.2);
        assert_eq!(vm.selected_minute(), 0);
    }

    #[test]
    fn zoom_preserves_the_center_at_every_scale() {
        let mut vm = TimelineViewModel::default();
        vm.scroll(1.0);
        for factor in [1.3, 0.01, 100.0] {
            vm.zoom(factor);
            assert_eq!(vm.selected_minute(), 845);
            assert_eq!(2 * vm.start_minute() + vm.visible_minutes(), 2 * 845);
        }
        assert_eq!(vm.visible_minutes(), 30);
        vm.zoom(0.001);
        assert_eq!(vm.visible_minutes(), 1440);
    }
}
