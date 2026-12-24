use crate::state::State;
use crate::view::components::time_display::TimeDisplay;
use crate::view::components::tweaks::ElTweaks;
#[cfg(test)]
use crate::view::navigation::Page;
use crate::view::theme::period_color;
use crate::viewmodel::today::TimelineEntry;
use crate::viewmodel::today::TimelineViewModel;
use rune::{Color, El, MagnifyEvent, Shape, Tx, WheelEvent, canvas, el};

const HEIGHT: f32 = 172.0;
const SCALE_TOP: f32 = 44.0;
const SCALE_HEIGHT: f32 = 80.0;
const SCALE_PADDING: f32 = 32.0;
const TICK_BASELINE: f32 = 72.0;
const MIN_TICK_SPACING: f32 = 2.0;
const LABEL_WIDTH: f32 = 60.0;
const LABEL_HEIGHT: f32 = 20.0;
const CURSOR_WIDTH: f32 = 2.0;
const CURSOR_HEIGHT: f32 = 100.0;
const CURSOR_TOP: f32 = 42.0;
const READOUT_WIDTH: f32 = 144.0;
const READOUT_HEIGHT: f32 = 28.0;
const READOUT_TOP: f32 = 8.0;

pub struct Timeline;

impl Timeline {
    pub fn render(vm: &TimelineViewModel, entries: &[TimelineEntry]) -> El {
        el().key("timeline-viewport")
            .w_full()
            .h(HEIGHT)
            .tweak_standard_round()
            .on_layout(|s: &mut State, [_, _, width, _]| {
                s.today.timeline.viewport_width = width;
            })
            .hit()
            .on_wheel(Self::handle_wheel)
            .on_magnify(Self::handle_magnify)
            .child(Self::render_scale(vm))
            .child(Self::render_work_times(vm, entries))
            .child(Self::render_cursor(vm))
    }

    fn handle_wheel(s: &mut State, ev: WheelEvent, tx: &mut Tx) -> bool {
        const POINTS_PER_TICK: f32 = 10.0;
        const ZOOM_FACTOR: f32 = 1.2;
        if s.today.history.is_none() && s.today.is_timer_running() {
            return true;
        }
        if ev.cancelled {
            return false;
        }
        let delta = ev
            .ticks
            .unwrap_or(ev.unrouted_dy.unwrap_or(ev.dy) / POINTS_PER_TICK);
        if ev.mods.ctrl || ev.mods.cmd {
            s.today.timeline.zoom(ZOOM_FACTOR.powf(delta));
        } else if ev.mods.shift {
            s.today.timeline.scroll_minutes(delta);
        } else {
            s.today.timeline.scroll(delta);
        }
        tx.instant();
        true
    }

    fn handle_magnify(s: &mut State, ev: MagnifyEvent, tx: &mut Tx) -> bool {
        if s.today.history.is_none() && s.today.is_timer_running() {
            return true;
        }
        if ev.cancelled {
            return false;
        }
        s.today.timeline.zoom(1.0 + ev.delta);
        tx.instant();
        true
    }

    fn render_work_times(vm: &TimelineViewModel, entries: &[TimelineEntry]) -> El {
        const TRACK_HEIGHT: f32 = 12.0;
        let mut bars = Shape::with_capacity(entries.len());
        let width = vm.viewport_width - 2.0 * SCALE_PADDING;
        for entry in entries {
            let start = vm.second_at(entry.start.to_utc());
            let end = vm.second_at(entry.end.to_utc());
            let Some((x, length)) = Self::bar_bounds(vm, width, start, end) else {
                continue;
            };
            bars = bars.rounded_rect(
                [SCALE_PADDING + x, 0.0, length, TRACK_HEIGHT],
                3.0,
                period_color(entry.running),
            );
        }
        canvas(bars)
            .key("timeline-work-times")
            .absolute(0.0, SCALE_TOP + TICK_BASELINE + 10.0)
            .size(vm.viewport_width, TRACK_HEIGHT)
            .a11y_hidden()
    }

    fn bar_bounds(vm: &TimelineViewModel, width: f32, start: i32, end: i32) -> Option<(f32, f32)> {
        let span = vm.visible_minutes() * 60;
        let origin = vm.start_second();
        if width <= 0.0 || end < origin || start >= origin + span || end < start {
            return None;
        }
        let x = |second: i32| (second - origin) as f32 / span as f32 * width;
        let right = x(end).min(width);
        // Keep a newly started period visible behind the needle.
        let left = x(start).min(right - 3.0).max(0.0);
        (right > left).then_some((left, right - left))
    }

    fn render_scale(vm: &TimelineViewModel) -> El {
        let scale = el()
            .key("timeline-scale")
            .absolute(0.0, SCALE_TOP)
            .w_full()
            .h(SCALE_HEIGHT);
        let width = vm.viewport_width - 2.0 * SCALE_PADDING;
        if width <= 0.0 {
            return scale;
        }

        let minutes = vm.visible_minutes();
        let start = vm.start_minute();
        let step = width / minutes as f32;
        let (tick_interval, label_interval) = Self::intervals(if vm.day_minutes() > 1440 {
            step * 0.55
        } else {
            step
        });
        let mut ticks = Shape::with_capacity((minutes / tick_interval + 1) as usize);
        let mut labels = Vec::with_capacity((minutes / label_interval + 1) as usize);
        for minute in vm.visible_day_minutes().filter(|m| m % tick_interval == 0) {
            let offset = minute - start;
            let seconds = minute * 60 - vm.start_second();
            if seconds < 0 {
                continue;
            }
            let x = SCALE_PADDING + seconds as f32 / 60.0 * step;
            let multiplier = Self::tick_scale(minutes, offset);
            ticks = Self::draw_tick(ticks, vm.clock_minute(minute), x, multiplier);
            if minute % label_interval == 0 {
                let distance = (x - vm.viewport_width / 2.0).abs();
                labels.push(Self::render_label(vm, minute, x, multiplier, distance));
            }
        }
        scale
            .child(
                canvas(ticks)
                    .key("timeline-ticks")
                    .absolute(0.0, 0.0)
                    .size(vm.viewport_width, SCALE_HEIGHT)
                    .a11y_hidden(),
            )
            .children(labels)
    }

    fn intervals(step: f32) -> (i32, i32) {
        let tick = [1, 5, 15, 30]
            .into_iter()
            .find(|&minutes| step * minutes as f32 >= MIN_TICK_SPACING)
            .unwrap_or(60);
        let label = [30, 60, 120, 180, 240, 360, 720]
            .into_iter()
            .find(|&minutes| step * minutes as f32 >= LABEL_WIDTH)
            .unwrap_or(24 * 60);
        (tick, label)
    }

    fn draw_tick(ticks: Shape, minute: i32, x: f32, multiplier: f32) -> Shape {
        let (height, width, color) = match minute % 60 {
            0 => (30.0, 2.0, 0xDDDDDD),
            30 => (24.0, 1.5, 0xAAAAAA),
            m if m % 5 == 0 => (16.0, 1.0, 0x888888),
            _ => (8.0, 1.0, 0x555555),
        };
        let width = width * multiplier;
        let height = height * multiplier;
        ticks.rect(
            [x - width / 2.0, TICK_BASELINE - height, width, height],
            Color::srgb(color),
        )
    }

    fn render_label(
        vm: &TimelineViewModel,
        minute: i32,
        x: f32,
        multiplier: f32,
        distance: f32,
    ) -> El {
        const LABEL_TOP: f32 = 12.0;
        const EDGE_DROP: f32 = 5.0;
        let y = LABEL_TOP + EDGE_DROP * (1.0 - multiplier);
        let label = vm.label(minute);
        let width = if label.len() > 5 { 110. } else { LABEL_WIDTH };
        el().key(format!("timeline-label-{minute}"))
            .absolute(x - width / 2.0, y)
            .size(width, LABEL_HEIGHT)
            .center()
            .scale(0.5 + 0.5 * multiplier)
            .opacity(Self::label_opacity(distance))
            .child(TimeDisplay::render(label, Color::srgb(0xBBBBBB)))
    }

    fn render_cursor(vm: &TimelineViewModel) -> El {
        let center = vm.viewport_width / 2.0;
        let color = Color::srgb(0xFF4545);
        el().key("timeline-cursor")
            .absolute(0.0, 0.0)
            .w_full()
            .h(HEIGHT)
            .child(Self::render_needle(center, color))
            .child(Self::render_readout(
                center,
                color,
                vm.label(vm.selected_minute()),
            ))
    }

    fn render_needle(center: f32, color: Color) -> El {
        el().absolute(center - CURSOR_WIDTH / 2.0, CURSOR_TOP)
            .size(CURSOR_WIDTH, CURSOR_HEIGHT)
            .fill(color)
            .radius(CURSOR_WIDTH / 2.0)
    }

    fn render_readout(center: f32, color: Color, label: String) -> El {
        el().absolute(center - READOUT_WIDTH / 2.0, READOUT_TOP)
            .size(READOUT_WIDTH, READOUT_HEIGHT)
            .center()
            .child(TimeDisplay::render(label, color))
    }

    fn tick_scale(minutes: i32, offset: i32) -> f32 {
        const EDGE_REDUCTION: f32 = 0.7;
        let x = 2.0 * offset as f32 / minutes as f32 - 1.0;
        1.0 - EDGE_REDUCTION * x.powi(2)
    }

    fn label_opacity(distance: f32) -> f32 {
        const FADE_START: f32 = 15.0;
        const FADE_END: f32 = 70.0;
        let t = ((distance - FADE_START) / (FADE_END - FADE_START)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

#[test]
fn intervals_adapt_to_available_space_per_minute() {
    assert_eq!(Timeline::intervals(2.0), (1, 30));
    assert_eq!(Timeline::intervals(1.0), (5, 60));
    assert_eq!(Timeline::intervals(0.5), (5, 120));
    assert_eq!(Timeline::intervals(0.01), (60, 1440));
}

#[test]
fn labels_fade_near_the_cursor() {
    assert_eq!(Timeline::label_opacity(0.0), 0.0);
    assert_eq!(Timeline::label_opacity(15.0), 0.0);
    assert_eq!(Timeline::label_opacity(42.5), 0.5);
    assert_eq!(Timeline::label_opacity(70.0), 1.0);
}

#[test]
fn tick_canvas_matches_the_scale_and_keeps_the_center_label_aligned() {
    use rune::{Env, Runtime};

    let state = State::on_page(Page::Today);
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.02);
    let scale = rt.presented("timeline-scale").unwrap().0;
    let ticks = rt.presented("timeline-ticks").unwrap().0;
    assert_eq!(ticks, scale);
    let [x, _, width, _] = rt.presented("timeline-label-840").unwrap().0;
    assert!((x + width / 2.0 - (scale[0] + scale[2] / 2.0)).abs() < 1.0);
}

#[test]
fn wheel_supports_coarse_scroll_fine_scroll_and_centered_zoom() {
    use rune::{Env, Mods, Runtime, WheelEvent};

    let state = State::on_page(Page::Today);
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.frame(0.02);
    let [left, top, width, height] = rt.presented("timeline-viewport").unwrap().0;
    let (x, y) = (left + width / 2., top + height / 2.);
    rt.wheel_event(
        WheelEvent::new(0., 48.)
            .at(x, y)
            .notch(true)
            .ticks(Some(1.)),
    );
    rt.frame(0.1);
    assert_eq!(rt.state.today.timeline.selected_minute(), 14 * 60 + 5);
    assert!(rt.pinch_wheel(x, y, 48., Some(1.)));
    rt.frame(0.2);
    assert_eq!(rt.state.today.timeline.visible_minutes(), 200);
    assert_eq!(rt.state.today.timeline.selected_minute(), 14 * 60 + 5);
    rt.wheel_event(
        WheelEvent::new(0., -48.)
            .at(x, y)
            .notch(true)
            .ticks(Some(-1.))
            .mods(Mods {
                shift: true,
                ..Mods::NONE
            }),
    );
    rt.frame(0.3);
    assert_eq!(rt.state.today.timeline.selected_minute(), 14 * 60 + 4);
}

#[test]
#[ignore = "manual benchmark: cargo test --release profile_timeline -- --ignored --nocapture"]
fn profile_timeline() {
    use rune::{Env, Runtime};
    use std::time::Instant;

    for (width, zoom) in [(1000., 1.), (1600., 0.5), (1000., 4.)] {
        let mut state = State::on_page(Page::Today);
        state.today.timeline.zoom(zoom);
        let mut rt = Runtime::new(
            state,
            crate::view::mainview::view,
            (width, 600.),
            Env::new(true, 1.),
        );
        rt.frame(0.);
        rt.frame(0.01);
        let [left, top, w, h] = rt.presented("timeline-viewport").unwrap().0;
        let mut samples = Vec::with_capacity(600);
        for i in 0..660 {
            let ticks = if i % 60 < 30 { 1. } else { -1. };
            let event = WheelEvent::new(0., ticks * 48.)
                .at(left + w / 2., top + h / 2.)
                .notch(true)
                .ticks(Some(ticks));
            let start = Instant::now();
            rt.wheel_event(event);
            rt.frame(1.0 / 60.0);
            let elapsed = start.elapsed();
            if i >= 60 {
                samples.push(elapsed);
            }
            if i % 60 == 29 {
                assert_eq!(rt.state.today.timeline.selected_minute(), 990);
            }
        }
        assert_eq!(rt.state.today.timeline.selected_minute(), 840);
        samples.sort_unstable();
        println!(
            "width={width} minutes={} median={:?} p95={:?}",
            rt.state.today.timeline.visible_minutes(),
            samples[300],
            samples[569]
        );
    }
}

#[test]
fn work_times_clip_to_scale_and_follow_the_needle() {
    let mut vm = TimelineViewModel::default();
    let day = crate::core::calendar::DaySpan::new(
        chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        chrono_tz::UTC,
    )
    .unwrap();
    vm.select_time(day, day.start + chrono::Duration::seconds(14 * 3600 + 30));
    let origin = vm.start_second();
    let center = 14 * 3600 + 30;
    let bounds = |start, end| Timeline::bar_bounds(&vm, 240.0, start, end);
    assert_eq!(bounds(origin - 60, origin + 3600), Some((0.0, 60.0)));
    assert_eq!(bounds(center, center + 8000), Some((120.0, 120.0)));
    assert_eq!(bounds(center, center), Some((117.0, 3.0)));
    assert_eq!(bounds(origin - 100, origin - 1), None);
    assert_eq!(bounds(center + 8000, center + 9000), None);
}
