use std::ptr::addr_of_mut;
use crate::State;
use rune::{canvas, el, oklch, text, Color, El, Shape, TextStyle};
use rune::popup::step;
use rune_kit::Kit;
use crate::components::tweaks::ElTweaks;

const LAST: i32 = 24 * 60 - 1;
const HEIGHT: f32 = 172.0;

pub struct Timeline {
    minute: i32,
    remainder: f32,
    first: i32,
    width: f32,
    scale: f32,
    scroll_speed: f32,
}

impl Default for Timeline {
    fn default() -> Self {
        Self {
            minute: 12 * 60,
            remainder: 0.0,
            first: 0,
            width: 0.0,
            scale: 2.0,
            scroll_speed: 5.0,
        }
    }
}

fn time(minute: i32) -> String {
    format!("{:02}:{:02}", minute / 60, minute % 60)
}

impl Timeline {
    pub fn render(&self) -> El {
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
                s.timeline.scroll(delta);

                tx.instant();
                true
            })
            .child(self.render_scale())
    }

    fn scroll(&mut self, delta: f32) {
        self.remainder += delta * self.scroll_speed;

        let steps = self.remainder.trunc() as i32;
        self.remainder -= steps as f32;

        let minutes = (120. * self.scale) as i32;
        let max = (LAST - minutes).max(0);

        self.minute = (self.minute + steps).clamp(0, max);
    }

    fn render_scale(&self) -> El {
        let mut scale = el()
            .key("timeline-scale")
            .w_full()
            .h(80.);

        let padding = 32.;
        let minutes = (120. * self.scale) as i32; // Scaling

        if self.width <= padding * 2.0 {
            return scale;
        }

        let step = (self.width - padding * 2.0) / minutes as f32;

        for i in 0..=minutes {
            let x = padding + i as f32 * step;
            let minute = self.minute + i;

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
                            text(time(minute))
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
}
