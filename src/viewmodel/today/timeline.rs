use std::ops::RangeInclusive;

use crate::core::calendar::DaySpan;
use chrono::{DateTime, Duration, TimeZone, Timelike, Utc};
const MINUTES_PER_TICK: f32 = 5.0;

pub struct TimelineViewModel {
    pub day: Option<DaySpan>,
    pub(crate) viewport_width: f32,
    selected_minute: i32,
    second: u32,
    remainder: f32,
    half_span: f32,
}

impl Default for TimelineViewModel {
    fn default() -> Self {
        Self {
            day: None,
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
        start.max(0)..=(start + self.visible_minutes()).min(self.day_minutes() - 1)
    }

    pub fn selected_minute(&self) -> i32 {
        self.selected_minute
    }

    pub fn start_second(&self) -> i32 {
        self.start_minute() * 60 + self.second as i32
    }

    pub fn set_day(&mut self, day: DaySpan) {
        self.day = Some(day);
        self.selected_minute = self.selected_minute.min(self.day_minutes() - 1);
        self.half_span = self.half_span.min(self.day_minutes() as f32 / 2.);
    }

    pub fn day_minutes(&self) -> i32 {
        self.day
            .map_or(1440, |day| (day.end - day.start).num_minutes() as i32)
    }

    pub fn second_at(&self, at: DateTime<Utc>) -> i32 {
        self.day.map_or_else(
            || at.time().num_seconds_from_midnight() as i32,
            |day| (at - day.start).num_seconds() as i32,
        )
    }

    pub fn select_time(&mut self, day: DaySpan, at: DateTime<Utc>) {
        self.set_day(day);
        let seconds = self.second_at(at);
        self.selected_minute = seconds / 60;
        self.second = (seconds % 60) as u32;
        self.remainder = 0.;
    }

    pub fn clock_minute(&self, minute: i32) -> i32 {
        self.day.map_or(minute, |day| {
            let time = (day.start + Duration::minutes(minute.into())).with_timezone(&day.zone);
            (time.time().num_seconds_from_midnight() / 60) as i32
        })
    }

    pub fn label(&self, minute: i32) -> String {
        let Some(day) = self.day else {
            return format!("{:02}:{:02}", minute / 60, minute % 60);
        };
        let time = (day.start + Duration::minutes(minute.into())).with_timezone(&day.zone);
        let repeated = day
            .zone
            .from_local_datetime(&time.naive_local())
            .single()
            .is_none();
        if repeated || time.date_naive() != day.date {
            time.format("%H:%M %:z").to_string()
        } else {
            time.format("%H:%M").to_string()
        }
    }

    pub fn zoom(&mut self, factor: f32) {
        if factor.is_finite() && factor > 0.0 {
            self.half_span =
                (self.half_span / factor).clamp(15.0, (self.day_minutes() as f32 / 2.).max(15.));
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
            (self.day_minutes() - 1 - self.selected_minute) as f32,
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

#[test]
fn spring_skips_missing_hour_and_fall_distinguishes_both_occurrences() {
    let berlin = chrono_tz::Europe::Berlin;
    let mut vm = TimelineViewModel::default();
    let spring = DaySpan::new(
        chrono::NaiveDate::from_ymd_opt(2026, 3, 29).unwrap(),
        berlin,
    )
    .unwrap();
    vm.set_day(spring);
    assert_eq!(vm.day_minutes(), 1380);
    assert_eq!(vm.label(119), "01:59");
    assert_eq!(vm.label(120), "03:00");
    vm.scroll(1000.);
    assert_eq!(vm.label(vm.selected_minute()), "23:59");
    let fall = DaySpan::new(
        chrono::NaiveDate::from_ymd_opt(2026, 10, 25).unwrap(),
        berlin,
    )
    .unwrap();
    vm.set_day(fall);
    assert_eq!(vm.day_minutes(), 1500);
    assert_eq!(vm.label(130), "02:10 +02:00");
    assert_eq!(vm.label(190), "02:10 +01:00");
    vm.zoom(0.001);
    assert_eq!(vm.visible_minutes(), 1500);
    vm.scroll(1000.);
    assert_eq!(vm.selected_minute(), 1499);
}

#[test]
fn non_hour_changes_and_missing_dates_have_real_day_boundaries() {
    let date = chrono::NaiveDate::from_ymd_opt(2026, 4, 5).unwrap();
    let day = DaySpan::new(date, chrono_tz::Australia::Lord_Howe).unwrap();
    assert_eq!((day.end - day.start).num_minutes(), 1470);
    let skipped = chrono::NaiveDate::from_ymd_opt(2011, 12, 30).unwrap();
    assert!(DaySpan::new(skipped, chrono_tz::Pacific::Apia).is_none());
    let prior = DaySpan::new(skipped.pred_opt().unwrap(), chrono_tz::Pacific::Apia).unwrap();
    assert_eq!(
        prior.end.with_timezone(&prior.zone).date_naive(),
        skipped.succ_opt().unwrap()
    );
}
