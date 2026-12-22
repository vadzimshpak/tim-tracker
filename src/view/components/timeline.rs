use crate::State;
use crate::view::components::tweaks::ElTweaks;
use crate::viewmodel::timeline::TimelineViewModel;
use rune::{Color, El, el, text};

const HEIGHT: f32 = 172.0;

pub struct Timeline;

impl Timeline {
    pub fn render(vm: &TimelineViewModel) -> El {
        el()
            .key("timeline-viewport")
            .w_full()
            .h(HEIGHT)
            .tweak_standard_round()
            .on_layout(|s: &mut State, [_, _, width, _]| {
                s.timeline_vm.viewport_width = width;
            })
            .hit()
            .on_wheel(|s: &mut State, ev, tx| {
                let delta = ev.ticks.unwrap_or(ev.dy / 10.);
                s.timeline_vm.scroll(delta);

                tx.instant();
                true
            })
            .child(Self::render_scale(vm))
            .child(Self::render_cursor(vm))
    }

    fn render_scale(vm: &TimelineViewModel) -> El {
        let mut scale = el()
            .key("timeline-scale")
            .absolute(0., 44.)
            .w_full()
            .h(80.);

        let padding = 32.;
        let minutes = vm.visible_minutes(); // Scaling

        if vm.viewport_width <= padding * 2.0 {
            return scale;
        }

        let step = (vm.viewport_width - padding * 2.0) / minutes as f32;

        for i in 0..=minutes {
            let x = padding + i as f32 * step;
            let minute = vm.start_minute() + i;

            // Calculate
            let (height, width, color) = match minute % 60 {
                0 => (30., 2., 0xDDDDDD),
                30 => (24., 1.5, 0xAAAAAA),
                m if m % 5 == 0 => (16., 1., 0x888888),
                _ => (8., 1.0, 0x555555)
            };

            let multiplier = Self::calc_scale_multiplier(minutes, i);
            let width = width * multiplier;
            let height = height * multiplier;

            scale = scale.child(
                el()
                    .absolute(x - width / 2.0, 72. - height)
                    .size(width, height)
                    .fill(Color::srgb(color))
            );

            if minute % 30 == 0 {
                let opacity = Self::calc_label_opacity(x, vm.viewport_width / 2.0);

                scale = scale.child(
                    el()
                        .absolute(x - 30., 12. + 5. * (1. - multiplier))
                        .size(60., 20.)
                        .center()
                        .scale(0.5 + 0.5 * multiplier)
                        .opacity(opacity)
                        .child(
                            text(Self::time(minute))
                                .color(Color::srgb(0xBBBBBB))
                        )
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

        el()
            .key("timeline-cursor")
            .absolute(0., 0.)
            .w_full()
            .h(HEIGHT)
            .child(
                el()
                    .absolute(center - line_width / 2., 42.)
                    .size(line_width, line_height)
                    .fill(color)
                    .radius(1.)
            )
            .child(
                el()
                    .absolute(center - 40., 8.)
                    .size(80., 28.)
                    .center()
                    .child(
                        text(Self::time(vm.selected_minute()))
                            .color(color)
                    )
            )
    }

    fn calc_scale_multiplier(minutes: i32, i: i32) -> f32 {
        let x = 2.0 * i as f32 / minutes as f32 - 1.0;

        1.0 - 0.7 * x.powi(2)
    }

    fn calc_label_opacity(x: f32, center: f32) -> f32 {
        let distance = (x - center).abs();

        let fade_start = 15.;
        let fade_end = 70.;

        let t = ((distance - fade_start) / (fade_end - fade_start)).clamp(0., 1.);

        t * t * (3. - 2. * t)
    }
    
    fn time(minute: i32) -> String {
        format!("{:02}:{:02}", minute / 60, minute % 60)
    }
}
