use crate::State;
use crate::view::components::tweaks::ElTweaks;
use crate::viewmodel::timeline::TimelineViewModel;
use rune::{Color, El, el, text};

const HEIGHT: f32 = 172.0;

#[derive(Default)]
pub struct Timeline {
    width: f32,
}


impl Timeline {
    pub fn render(&self, vm: &TimelineViewModel) -> El {
        el()
            .key("timeline-viewport")
            .w_full()
            .h(HEIGHT)
            .tweak_standard_round()
            .on_layout(|s: &mut State, [_, _, width, _]| {
                s.timeline.width = width;
            })
            .hit()
            .on_wheel(|s: &mut State, ev, tx| {
                let delta = ev.ticks.unwrap_or(ev.dy / 10.);
                s.timeline_vm.scroll(delta);

                tx.instant();
                true
            })
            .child(self.render_scale(vm))
    }

    fn render_scale(&self, vm: &TimelineViewModel) -> El {
        let mut scale = el()
            .key("timeline-scale")
            .w_full()
            .h(80.);

        let padding = 32.;
        let minutes = vm.visible_minutes(); // Scaling

        if self.width <= padding * 2.0 {
            return scale;
        }

        let step = (self.width - padding * 2.0) / minutes as f32;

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

            let multiplier = self.calc_scale_multiplier(minutes, i);
            let width = width * multiplier;
            let height = height * multiplier;

            scale = scale.child(
                el()
                    .absolute(x - width / 2.0, 72. - height)
                    .size(width, height)
                    .fill(Color::srgb(color))
            );

            if minute % 30 == 0 {
                scale = scale.child(
                    el()
                        .absolute(x - 30., 12. + 5. * (1. - multiplier))
                        .size(60., 20.)
                        .center()
                        .scale(0.5 + 0.5 * multiplier)
                        .child(
                            text(self.time(minute))
                                .color(Color::srgb(0xBBBBBB))
                        )
                )
            }
        }

        scale
    }

    fn calc_scale_multiplier(&self, minutes: i32, i: i32) -> f32 {
        let x = 2.0 * i as f32 / minutes as f32 - 1.0;

        1.0 - 0.7 * x.powi(2)
    }
    
    fn time(&self, minute: i32) -> String {
        format!("{:02}:{:02}", minute / 60, minute % 60)
    }
}
