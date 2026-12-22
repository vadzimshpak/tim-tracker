const LAST_MINUTE_OF_DAY: i32 = 24 * 60 - 1;

pub struct TimelineViewModel {
    pub(crate) viewport_width: f32,
    start_minute: i32,
    remainder: f32,
    scale: f32,
    scroll_speed: f32,
}

impl Default for TimelineViewModel {
    fn default() -> Self {
        Self {
            viewport_width: 0.0,
            start_minute: 12 * 60,
            remainder: 0.0,
            scale: 2.0,
            scroll_speed: 5.0,
        }
    }
}

impl TimelineViewModel {
    pub fn visible_minutes(&self) -> i32 {
        (120. * self.scale) as i32
    }

    pub fn start_minute(&self) -> i32 {
        self.start_minute
    }

    pub fn selected_minute(&self) -> i32 {
        self.start_minute + self.visible_minutes() / 2
    }

    pub fn scroll(&mut self, delta: f32) {
        self.remainder += delta * self.scroll_speed;

        let steps = self.remainder.trunc() as i32;
        self.remainder -= steps as f32;

        let max = (LAST_MINUTE_OF_DAY - self.visible_minutes()).max(0);

        self.start_minute = (self.start_minute + steps).clamp(0, max);
    }
}
