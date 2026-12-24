use super::components::{chart, grouping_picker, metrics, period_picker};
use crate::state::State;
use crate::view::components::tweaks::ElTweaks;
use crate::viewmodel::dashboard::{Grouping, Period};
use chrono::Datelike;
use rune::{El, TextStyle, col, row, text};
use rune_kit::Kit;

pub fn render(s: &State, k: &Kit, overlays: &mut Vec<El>) -> El {
    let vm = &s.dashboard;
    let stats = match &vm.data {
        crate::viewmodel::LoadState::Ready(data) => data,
        crate::viewmodel::LoadState::Error(e) => {
            return crate::view::components::error_state::render("Could not load dashboard.", e, k);
        }
    };
    let Some((first, last)) = stats.first().zip(stats.last()) else {
        return col();
    };
    let (first, today) = (first.date, last.date);
    let dates = match vm.grouping {
        Grouping::Days if vm.range == Period::CurrentMonth => today.format("%B %Y").to_string(),
        Grouping::Days => format!("{} - {}", first.format("%b %-d"), today.format("%b %-d")),
        Grouping::Months if first.month() == today.month() => today.format("%B %Y").to_string(),
        Grouping::Months => format!("Jan - {}", today.format("%b %Y")),
        Grouping::Years => format!("{} - {}", first.format("%Y"), today.format("%Y")),
    };
    col()
        .w_full()
        .h_full()
        .padding(24.)
        .gap(18.)
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap(8.)
                .child(
                    text("Dashboard")
                        .key("dashboard-title")
                        .font(TextStyle::new(22., 600.))
                        .color(k.c.text_base),
                )
                .child(grouping_picker(vm.grouping, k).key("grouping-picker")),
        )
        .child(
            col()
                .w_full()
                .key("dashboard-card")
                .tweak_standard_round()
                .padding(18.)
                .gap(18.)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .justify_between()
                        .flex_wrap()
                        .gap(8.)
                        .child(metrics(vm, stats, k, overlays))
                        .child(period_picker(dates, vm, k, overlays)),
                )
                .child(chart(stats, vm, k))
                .children(vm.rate_note.as_ref().map(|note| {
                    text(note.clone())
                        .key("dashboard-rate-note")
                        .font(k.ty.small)
                        .color(k.c.text_muted)
                        .w_full()
                        .wrap()
                })),
        )
}
