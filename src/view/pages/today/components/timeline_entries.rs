use crate::view::components::hourly_rate;
use crate::view::components::time_display::TimeDisplay;
use crate::view::components::tweaks::ElTweaks;
use crate::view::theme::period_color;
use crate::viewmodel::today::TimelineEntry;
use rune::{Color, El, ScrollSpec, TextStyle, col, el, row, text};

const HEIGHT: f32 = 300.0;

pub struct TimelineEntries;

impl TimelineEntries {
    const VIEWPORT: &'static str = "timeline_entries-viewport";

    pub(super) fn scroll_to_latest(tx: &mut rune::Tx) {
        tx.scroll_to_bottom_instant(Self::VIEWPORT);
    }

    pub fn render(entries: &[TimelineEntry<'_>]) -> El {
        col()
            .key(Self::VIEWPORT)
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
        let accent = period_color(entry.running);
        let opacity = if entry.running { 0.26 } else { 0.18 };
        el().key(format!("period-{index}"))
            .w_full()
            .padding(2.0)
            .fill(accent.alpha(opacity))
            .radius(8.0)
            .border_gradient(1.0, Color::BLACK.alpha(0.18), Color::BLACK.alpha(0.52))
            .child(Self::render_content(entry, accent))
    }

    fn render_path(entry: &TimelineEntry<'_>, color: Color) -> El {
        col()
            .grow(1.0)
            .min_w(0.0)
            .gap(4.0)
            .children(entry.parents.map(|[workspace, project]| {
                let path = format!("{workspace} › {project}");
                text(path.clone())
                    .help(path)
                    .elide_middle()
                    .font(TextStyle::new(12., 400.))
                    .color(color.alpha(0.76))
            }))
            .child(
                text(entry.title.to_owned())
                    .help(entry.title.to_owned())
                    .truncate_fade()
                    .font(TextStyle::new(14., 500.))
                    .color(color),
            )
    }

    fn render_amounts(entry: &TimelineEntry<'_>, color: Color) -> El {
        let rate = hourly_rate::label(&entry.hourly_rate);
        let earned = format!(
            "{} {:.2}",
            entry.hourly_rate.currency().symbol(),
            entry.earnings
        );
        row()
            .w_full()
            .items_center()
            .justify_end()
            .gap(16.)
            .child(
                text(rate)
                    .color(color.alpha(0.8))
                    .font(TextStyle::new(12., 400.))
                    .truncate_fade(),
            )
            .child(
                TimeDisplay::render(earned, hourly_rate::color())
                    .font(TextStyle::new(14., 600.))
                    .truncate_fade(),
            )
    }

    fn render_content(entry: &TimelineEntry<'_>, accent: Color) -> El {
        let color = Color::srgb(0xE8EAED);
        row()
            .w_full()
            .radius(6.0)
            .border_gradient(1.0, accent.alpha(0.55), accent.alpha(0.10))
            .px(12.0)
            .py(9.0)
            .items_center()
            .gap(16.0)
            .child(Self::render_path(entry, color))
            .child(
                col()
                    .w(278.)
                    .gap(4.)
                    .child(Self::render_time(entry, color))
                    .child(Self::render_amounts(entry, color)),
            )
    }

    fn render_time(entry: &TimelineEntry<'_>, color: Color) -> El {
        let range = format!(
            "{} \u{2013} {}",
            entry.start.format("%H:%M:%S"),
            entry.end.format("%H:%M:%S")
        );
        row()
            .w_full()
            .items_center()
            .gap(16.)
            .child(
                el().w(178.0)
                    .center()
                    .child(TimeDisplay::render(range, color)),
            )
            .child(TimeDisplay::duration_cell(entry.duration, color))
    }
}
