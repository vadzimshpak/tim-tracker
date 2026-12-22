use crate::view::components::tweaks::ElTweaks;
use rune::{Color, El, ScrollSpec, col, text};

const HEIGHT: f32 = 300.0;

pub struct TimelineEntries;

impl TimelineEntries {
    pub fn render<'a>(titles: impl Iterator<Item = &'a str>) -> El {
        col()
            .key("timeline_entries-viewport")
            .w_full()
            .h(HEIGHT)
            .tweak_standard_round()
            .padding(12.0)
            .gap(8.0)
            .scroll(ScrollSpec::default())
            .children(titles.enumerate().map(|(index, title)| {
                text(title.to_owned())
                    .key(format!("period-{index}"))
                    .color(Color::srgb(0xDDDDDD))
            }))
    }
}
