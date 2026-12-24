use crate::model::report::{ReportData, ReportRow};
use crate::reports::format::{duration, earnings, rate};
use crate::view::components::{hourly_rate, tweaks::ElTweaks};
use rune::{Color, El, ScrollSpec, TextStyle, col, el, row, text};
use rune_kit::Kit;

pub(crate) fn overview(
    vm: &crate::viewmodel::reports::ReportsViewModel,
    data: &ReportData,
    k: &Kit,
    overlays: &mut Vec<El>,
) -> El {
    col()
        .key("report-overview")
        .w_full()
        .shrink_by(0.)
        .tweak_standard_round()
        .padding(16.)
        .gap(12.)
        .child(
            text(format!(
                "{} – {}",
                data.from.format("%b %-d, %Y"),
                data.to.format("%b %-d, %Y")
            ))
            .key("report-range")
            .font(k.ty.body_medium)
            .color(k.c.text_muted),
        )
        .children(data.live_as_of.as_ref().map(|time| {
            text(format!("Includes running time as of {time}"))
                .key("report-live")
                .font(k.ty.small)
                .color(k.c.text_muted)
        }))
        .children(data.rate_note.as_ref().map(|note| {
            text(note.clone())
                .key("report-rate-note")
                .font(k.ty.small)
                .color(k.c.text_muted)
                .w_full()
                .wrap()
        }))
        .child(metrics(data, k))
        .children(selected_chart(vm, data, k, overlays))
}

pub(crate) fn task_list(rows: &[ReportRow], k: &Kit) -> El {
    col()
        .key("report-tasks")
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .tweak_standard_round()
        .padding(16.)
        .gap(12.)
        .scroll(ScrollSpec::default())
        .children(rows.is_empty().then(|| {
            text("No time tracked in this period.")
                .key("report-empty")
                .font(k.ty.body)
                .color(k.c.text_muted)
        }))
        .children(
            rows.iter()
                .enumerate()
                .map(|(index, entry)| task(entry, k).key(format!("report-row-{index}"))),
        )
}

fn metrics(data: &ReportData, k: &Kit) -> El {
    let metric = |label: &'static str, value: String, color: Color| {
        col()
            .gap(5.)
            .child(text(label).font(k.ty.small).color(k.c.text_muted))
            .child(
                text(value)
                    .font(TextStyle::new(18., 600.))
                    .color(color)
                    .wrap(),
            )
    };
    row()
        .key("report-summary")
        .w_full()
        .flex_wrap()
        .gap(24.)
        .py(8.)
        .child(metric(
            "Total time",
            duration(data.summary.duration),
            k.c.text_base,
        ))
        .child(metric(
            "Tasks done",
            data.completed.to_string(),
            k.c.text_accent,
        ))
        .child(metric(
            "Earnings",
            earnings(&data.summary),
            hourly_rate::color(),
        ))
}

fn task(entry: &ReportRow, k: &Kit) -> El {
    let path = entry.path[..2].join(" / ");
    let label = |value: String, color| {
        text(value.clone())
            .help(value)
            .font(k.ty.small)
            .color(color)
            .w_full()
            .truncate_fade()
    };
    row()
        .w_full()
        .items_center()
        .gap(14.)
        .flex_wrap()
        .padding(12.)
        .radius(8.)
        .fill(k.c.surface_weak)
        .child(
            col()
                .grow(1.)
                .min_w(115.)
                .gap(4.)
                .clip_soft(0.)
                .children(
                    entry
                        .rate
                        .map(|_| label(path, k.c.text_muted).key("parents")),
                )
                .child(
                    label(entry.path[2].clone(), k.c.text_base)
                        .key("task")
                        .font(k.ty.body_medium),
                ),
        )
        .child(
            text(duration(entry.summary.duration))
                .font(k.ty.body_medium)
                .color(k.c.text_base),
        )
        .child(
            text(rate(entry.rate))
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
        .child(
            text(earnings(&entry.summary))
                .font(k.ty.body_medium)
                .color(hourly_rate::color()),
        )
}

fn selected_chart(
    vm: &crate::viewmodel::reports::ReportsViewModel,
    data: &ReportData,
    k: &Kit,
    overlays: &mut Vec<El>,
) -> Option<El> {
    use crate::{model::Currency, state::State};
    let charts: Vec<_> = crate::reports::format::charts(data).collect();
    let codes: Vec<_> = charts
        .iter()
        .map(|(currency, _, _)| currency.code())
        .collect();
    let selected = charts
        .iter()
        .position(|(c, _, _)| Some(*c) == vm.chart_currency)
        .unwrap_or_default();
    let (currency, title, bars) = charts.into_iter().nth(selected)?;
    let picker = (codes.len() > 1).then(|| {
        rune_kit::Select::new("report-currency", &codes)
            .label("Daily earnings currency")
            .current(Some(currency.code()))
            .open(vm.chart_menu)
            .on_toggle(|s: &mut State| s.reports.chart_menu = !s.reports.chart_menu)
            .on_close(|s: &mut State| s.reports.chart_menu = false)
            .on_choose(|s: &mut State, value, tx| {
                s.reports.chart_currency = Currency::from_code(value);
                s.reports.chart_menu = false;
                tx.instant();
            })
            .build(k, overlays)
    });
    Some(chart(title, bars, picker, k))
}

fn chart(title: String, bars: Vec<f64>, picker: Option<El>, k: &Kit) -> El {
    let bars = bars.into_iter().enumerate().map(|(index, height)| {
        let color = hourly_rate::color();
        col()
            .grow(1.)
            .w(0.)
            .h(60.)
            .justify_end()
            .key(format!("day-{index}"))
            .help(format!("Day {}", index + 1))
            .child(
                el().w_full()
                    .h((height as f32 * 60.).max(1.))
                    .radius(2.)
                    .fill(if height > 0. { color } else { k.c.border_muted }),
            )
    });
    col()
        .key(format!("chart-{title}"))
        .w_full()
        .gap(6.)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(
                    text(format!("Daily earnings   {title}"))
                        .font(k.ty.small)
                        .color(k.c.text_muted),
                )
                .children(picker),
        )
        .child(row().w_full().gap(3.).children(bars))
}
