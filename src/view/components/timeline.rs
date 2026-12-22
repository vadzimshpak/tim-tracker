use crate::State;
use crate::view::components::tweaks::ElTweaks;
use crate::viewmodel::timeline::TimelineViewModel;
use rune::{Color, El, el, text};

const HEIGHT: f32 = 172.0;

pub struct Timeline;

impl Timeline {
    pub fn render(vm: &TimelineViewModel) -> El {
        el().key("timeline-viewport")
            .w_full()
            .h(HEIGHT)
            .tweak_standard_round()
            .on_layout(|s: &mut State, [_, _, width, _]| {
                s.timeline_vm.viewport_width = width;
            })
            .hit()
            .on_wheel(|s: &mut State, ev, tx| {
                if ev.cancelled {
                    return false;
                }
                let delta = ev.ticks.unwrap_or(ev.unrouted_dy.unwrap_or(ev.dy) / 10.);
                if ev.mods.ctrl || ev.mods.cmd {
                    s.timeline_vm.zoom(1.2_f32.powf(delta));
                } else if ev.mods.shift {
                    s.timeline_vm.scroll_minutes(delta);
                } else {
                    s.timeline_vm.scroll(delta);
                }
                tx.instant();
                true
            })
            .on_magnify(|s: &mut State, ev, tx| {
                if ev.cancelled {
                    return false;
                }
                s.timeline_vm.zoom(1.0 + ev.delta);
                tx.instant();
                true
            })
            .child(Self::render_scale(vm))
            .child(Self::render_cursor(vm))
    }

    fn render_scale(vm: &TimelineViewModel) -> El {
        let mut scale = el().key("timeline-scale").absolute(0., 44.).w_full().h(80.);

        let padding = 32.;
        let minutes = vm.visible_minutes();

        if vm.viewport_width <= padding * 2.0 {
            return scale;
        }

        let step = (vm.viewport_width - padding * 2.0) / minutes as f32;
        let tick_interval = [1, 5, 15, 30, 60]
            .into_iter()
            .find(|&interval| step * interval as f32 >= 2.0)
            .unwrap_or(60);
        let label_interval = [30, 60, 120, 180, 240, 360, 720]
            .into_iter()
            .find(|&interval| step * interval as f32 >= 60.0)
            .unwrap_or(1440);

        for minute in vm.visible_day_minutes() {
            if minute % tick_interval != 0 {
                continue;
            }
            let i = minute - vm.start_minute();
            let x = padding + i as f32 * step;

            let (height, width, color) = match minute % 60 {
                0 => (30., 2., 0xDDDDDD),
                30 => (24., 1.5, 0xAAAAAA),
                m if m % 5 == 0 => (16., 1., 0x888888),
                _ => (8., 1.0, 0x555555),
            };

            let multiplier = Self::tick_scale(minutes, i);
            let width = width * multiplier;
            let height = height * multiplier;

            scale = scale.child(
                el().absolute(x - width / 2.0, 72. - height)
                    .size(width, height)
                    .fill(Color::srgb(color)),
            );

            if minute % label_interval == 0 {
                let opacity = Self::label_opacity(x, vm.viewport_width / 2.0);

                scale = scale.child(
                    el().absolute(x - 30., 12. + 5. * (1. - multiplier))
                        .size(60., 20.)
                        .center()
                        .scale(0.5 + 0.5 * multiplier)
                        .opacity(opacity)
                        .child(text(Self::format_time(minute)).color(Color::srgb(0xBBBBBB))),
                )
            }
        }

        scale
    }

    fn render_cursor(vm: &TimelineViewModel) -> El {
        let center = vm.viewport_width / 2.0;
        let color = Color::srgb(0xFF4545);

        let line_width = 2.0;
        let line_height = 100.0;

        el().key("timeline-cursor")
            .absolute(0., 0.)
            .w_full()
            .h(HEIGHT)
            .child(
                el().absolute(center - line_width / 2., 42.)
                    .size(line_width, line_height)
                    .fill(color)
                    .radius(1.),
            )
            .child(
                el().absolute(center - 40., 8.)
                    .size(80., 28.)
                    .center()
                    .child(text(Self::format_time(vm.selected_minute())).color(color)),
            )
    }

    fn tick_scale(minutes: i32, i: i32) -> f32 {
        let x = 2.0 * i as f32 / minutes as f32 - 1.0;

        1.0 - 0.7 * x.powi(2)
    }

    fn label_opacity(x: f32, center: f32) -> f32 {
        let distance = (x - center).abs();

        let fade_start = 15.;
        let fade_end = 70.;

        let t = ((distance - fade_start) / (fade_end - fade_start)).clamp(0., 1.);

        t * t * (3. - 2. * t)
    }

    fn format_time(minute: i32) -> String {
        format!("{:02}:{:02}", minute / 60, minute % 60)
    }
}

#[test]
fn wheel_supports_coarse_scroll_fine_scroll_and_centered_zoom() {
    use rune::{Env, Mods, Runtime, WheelEvent};

    let mut state = crate::init();
    state.page = crate::Page::Today;
    let mut rt = Runtime::new(
        state,
        crate::mainview::view,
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
    assert_eq!(rt.state.timeline_vm.selected_minute(), 14 * 60 + 5);
    assert!(rt.pinch_wheel(x, y, 48., Some(1.)));
    rt.frame(0.2);
    assert_eq!(rt.state.timeline_vm.visible_minutes(), 200);
    assert_eq!(rt.state.timeline_vm.selected_minute(), 14 * 60 + 5);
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
    assert_eq!(rt.state.timeline_vm.selected_minute(), 14 * 60 + 4);
}
