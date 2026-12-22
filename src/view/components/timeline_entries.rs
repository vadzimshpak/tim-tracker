use crate::view::components::tweaks::ElTweaks;
use crate::viewmodel::timeline_entries::TimelineEntry;
use rune::{Color, El, ScrollSpec, col, row, text};

const HEIGHT: f32 = 300.0;

pub struct TimelineEntries;

impl TimelineEntries {
    pub fn render(entries: &[TimelineEntry<'_>]) -> El {
        col()
            .key("timeline_entries-viewport")
            .w_full()
            .h(HEIGHT)
            .tweak_standard_round()
            .padding(12.0)
            .gap(8.0)
            .scroll(ScrollSpec::default())
            .children(
                entries
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| Self::render_row(index, entry)),
            )
    }

    fn render_row(index: usize, entry: &TimelineEntry<'_>) -> El {
        let range = format!(
            "{} \u{2013} {}",
            entry.start.format("%H:%M:%S"),
            entry.end.format("%H:%M:%S")
        );
        row()
            .key(format!("period-{index}"))
            .w_full()
            .gap(16.0)
            .child(
                text(entry.title.to_owned())
                    .grow(1.0)
                    .min_w(0.0)
                    .color(Color::srgb(0xDDDDDD)),
            )
            .child(text(range).color(Color::srgb(0xA7B4C4)))
            .child(text(super::format_duration(entry.duration)).color(Color::srgb(0xDDDDDD)))
    }
}
