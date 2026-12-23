use crate::model::workspace::Currency;
use crate::view::components::hourly_rate;
use crate::view::components::time_display::TimeDisplay;
use crate::view::components::tweaks::ElTweaks;
use crate::view::theme::period_color;
use crate::viewmodel::today::{TimelineEntry, daily_duration, daily_totals};
use rune::{Color, El, ScrollSpec, TextStyle, col, el, row, text};

const TIME_WIDTH: f32 = 148.;
const AMOUNT_WIDTH: f32 = 108.;

pub struct TimelineEntries;

impl TimelineEntries {
    const VIEWPORT: &'static str = "timeline_entries-viewport";

    pub(super) fn scroll_to_latest(tx: &mut rune::Tx) {
        tx.scroll_to_bottom_instant(Self::VIEWPORT);
    }

    pub fn render(entries: &[TimelineEntry<'_>]) -> El {
        col()
            .w_full()
            .h_full()
            .min_h(0.)
            .tweak_standard_round()
            .padding(12.0)
            .gap(8.0)
            .child(Self::render_total(entries))
            .child(el().w_full().h(1.).fill(Color::WHITE.alpha(0.12)))
            .child(Self::render_periods(entries))
    }

    fn render_periods(entries: &[TimelineEntry<'_>]) -> El {
        col()
            .key(Self::VIEWPORT)
            .w_full()
            .grow(1.)
            .min_h(0.)
            .gap(8.)
            .scroll(ScrollSpec::default())
            .children(
                entries
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| Self::render_row(index, entry)),
            )
    }

    fn divider(accent: Color) -> El {
        el().w(1.).h(30.).fill(accent.alpha(0.32))
    }

    fn render_total(entries: &[TimelineEntry<'_>]) -> El {
        let accent = hourly_rate::color();
        let amounts = daily_totals(entries).into_iter().map(|(currency, amount)| {
            TimeDisplay::render(format_amount(currency, amount), accent)
                .key(format!("total-today-{}", currency.code()))
                .font(TextStyle::new(18., 600.))
        });
        row()
            .key("total-today")
            .w_full()
            .items_center()
            .gap(16.)
            .px(14.)
            .py(12.)
            .radius(8.)
            .fill(accent.alpha(0.08))
            .border_gradient(1., accent.alpha(0.42), accent.alpha(0.14))
            .child(
                text("Total today")
                    .grow(1.)
                    .font(TextStyle::new(14., 600.))
                    .color(Color::srgb(0xE8EAED)),
            )
            .child(
                el().w(TIME_WIDTH).center().child(
                    TimeDisplay::duration(daily_duration(entries), Color::srgb(0xE8EAED))
                        .key("total-today-duration")
                        .font(TextStyle::new(18., 600.)),
                ),
            )
            .child(Self::divider(accent))
            .child(
                col()
                    .min_w(AMOUNT_WIDTH)
                    .items_end()
                    .gap(4.)
                    .children(amounts),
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
            .child(Self::render_content(index, entry, accent))
    }

    fn path_line(value: String) -> El {
        text(value.clone()).help(value).w_full().truncate_fade()
    }

    fn render_path(index: usize, entry: &TimelineEntry<'_>, color: Color) -> El {
        col()
            .grow(1.0)
            .min_w(0.0)
            .clip_soft(0.)
            .gap(4.0)
            .children(entry.parents.map(|[workspace, project]| {
                Self::path_line(format!("{workspace} › {project}"))
                    .key(format!("period-path-{index}"))
                    .font(TextStyle::new(12., 400.))
                    .color(color.alpha(0.76))
            }))
            .child(
                Self::path_line(entry.title.to_owned())
                    .key(format!("period-title-{index}"))
                    .font(TextStyle::new(14., 500.))
                    .color(color),
            )
    }

    fn render_amounts(entry: &TimelineEntry<'_>, color: Color) -> El {
        let rate = hourly_rate::label(&entry.hourly_rate);
        let earned = format_amount(entry.hourly_rate.currency(), entry.earnings);
        col()
            .w(AMOUNT_WIDTH)
            .items_end()
            .gap(4.)
            .child(
                text(rate.clone())
                    .help(rate)
                    .color(color.alpha(0.76))
                    .font(TextStyle::new(12., 400.))
                    .truncate_fade(),
            )
            .child(
                TimeDisplay::render(earned.clone(), hourly_rate::color())
                    .help(earned)
                    .font(TextStyle::new(14., 600.))
                    .truncate_fade(),
            )
    }

    fn render_content(index: usize, entry: &TimelineEntry<'_>, accent: Color) -> El {
        let color = Color::srgb(0xE8EAED);
        row()
            .w_full()
            .radius(6.0)
            .border_gradient(1.0, accent.alpha(0.55), accent.alpha(0.10))
            .px(12.0)
            .py(9.0)
            .items_center()
            .gap(16.0)
            .child(Self::render_path(index, entry, color))
            .child(Self::render_time(index, entry, color))
            .child(Self::divider(accent))
            .child(Self::render_amounts(entry, color))
    }

    fn render_time(index: usize, entry: &TimelineEntry<'_>, color: Color) -> El {
        let range = format!(
            "{} \u{2013} {}",
            entry.start.format("%H:%M:%S"),
            entry.end.format("%H:%M:%S")
        );
        col()
            .w(TIME_WIDTH)
            .items_center()
            .gap(4.)
            .child(
                TimeDisplay::render(range, color.alpha(0.76))
                    .key(format!("period-range-{index}"))
                    .font(TextStyle::new(12., 400.)),
            )
            .child(
                TimeDisplay::duration(entry.duration, color)
                    .key(format!("period-duration-{index}"))
                    .font(TextStyle::new(14., 600.)),
            )
    }
}

fn format_amount(currency: Currency, amount: f64) -> String {
    format!("{} {amount:.2}", currency.symbol())
}
