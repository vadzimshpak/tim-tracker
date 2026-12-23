use super::components::chart;
use crate::state::State;
use crate::view::components::tweaks::ElTweaks;
use crate::viewmodel::dashboard::Period;
use rune::{Color, Cursor, El, TextStyle, Tx, col, el, row, text};
use rune_kit::Kit;

pub fn render(s: &State, k: &Kit) -> El {
    let now = chrono::Utc::now();
    let today = s
        .settings()
        .day(now)
        .map_or(now.date_naive(), |day| day.date);
    let vm = &s.dashboard;
    let days = vm.range.demo(today);
    let dates = format!(
        "{} \u{2013} {}",
        days[0].date.format("%b %-d"),
        today.format("%b %-d")
    );
    col()
        .w_full()
        .h_full()
        .padding(24.)
        .gap(18.)
        .child(
            text("Dashboard")
                .font(TextStyle::new(22., 600.))
                .color(k.c.text_base),
        )
        .child(
            col()
                .w_full()
                .tweak_standard_round()
                .padding(18.)
                .gap(18.)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .child(
                            text("Demo data")
                                .font(k.ty.small)
                                .color(Color::srgb(0xE6B975))
                                .grow(1.),
                        )
                        .child(period_picker(vm.range, k)),
                )
                .child(text(dates).font(k.ty.body_medium).color(k.c.text_base))
                .child(chart(&days, vm.chart_width, k)),
        )
}

fn period_picker(current: Period, k: &Kit) -> El {
    row()
        .padding(3.)
        .radius(8.)
        .fill(Color::srgb(0x131416))
        .children(Period::ALL.map(|period| {
            let selected = period == current;
            let button = el()
                .key(format!("range-{}", period.days()))
                .role("button")
                .cursor(Cursor::Pointer)
                .size(40., 26.)
                .center()
                .radius(5.)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.dashboard.range = period;
                    tx.instant();
                });
            let button = if selected {
                button.fill(Color::srgb(0x373A41))
            } else {
                button.hover(k.c.surface_hover)
            };
            button.child(
                text(format!("{}D", period.days()))
                    .font(k.ty.small)
                    .color(if selected {
                        k.c.text_base
                    } else {
                        k.c.text_muted
                    }),
            )
        }))
}
