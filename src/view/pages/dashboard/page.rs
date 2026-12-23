use super::components::{chart, grouping_picker, metrics, period_picker};
use crate::state::State;
use crate::view::components::tweaks::ElTweaks;
use crate::viewmodel::dashboard::{Grouping, Period};
use chrono::Datelike;
use rune::{El, TextStyle, col, row, text};
use rune_kit::Kit;

pub fn render(s: &State, k: &Kit) -> El {
    let now = chrono::Utc::now();
    let today = s
        .settings()
        .day(now)
        .map_or(now.date_naive(), |day| day.date);
    let vm = &s.dashboard;
    let stats = vm.demo(today);
    let first = stats[0].date;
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
                        .child(metrics(vm.metrics(&stats), k))
                        .child(
                            text(dates)
                                .key("dashboard-dates")
                                .font(k.ty.body_medium)
                                .color(k.c.text_base),
                        ),
                )
                .children(
                    (vm.grouping == Grouping::Days)
                        .then(|| period_picker(vm.range, k).key("period-picker")),
                )
                .child(chart(&stats, vm, k)),
        )
}
