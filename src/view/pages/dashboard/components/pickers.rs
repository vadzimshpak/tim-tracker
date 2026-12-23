use crate::state::State;
use crate::viewmodel::dashboard::{DashboardViewModel, Grouping, Period};
use rune::{Color, Cursor, El, Tx, el, row, text};
use rune_kit::Kit;

pub(crate) fn grouping_picker(current: Grouping, k: &Kit) -> El {
    picker(
        k,
        current,
        [
            (Grouping::Days, "group-days", "Days", 54.),
            (Grouping::Months, "group-months", "Months", 68.),
            (Grouping::Years, "group-years", "Years", 58.),
        ],
        |vm, group| vm.grouping = group,
    )
}

pub(crate) fn period_picker(current: Period, k: &Kit) -> El {
    picker(
        k,
        current,
        [
            (Period::Week, "range-7", "7D", 40.),
            (Period::TwoWeeks, "range-14", "14D", 40.),
            (Period::ThirtyDays, "range-30", "30D", 40.),
            (Period::CurrentMonth, "range-month", "Month", 60.),
        ],
        |vm, range| vm.range = range,
    )
}

fn picker<T: Copy + PartialEq + 'static, const N: usize>(
    k: &Kit,
    current: T,
    options: [(T, &'static str, &'static str, f32); N],
    select: fn(&mut DashboardViewModel, T),
) -> El {
    let width = options.iter().map(|option| option.3).sum::<f32>() + 6.;
    row()
        .w(width)
        .padding(3.)
        .radius(8.)
        .fill(Color::srgb(0x131416))
        .children(options.map(|(value, key, title, width)| {
            let selected = value == current;
            let button = el()
                .key(key)
                .role("button")
                .cursor(Cursor::Pointer)
                .size(width, 26.)
                .center()
                .radius(5.)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    select(&mut s.dashboard, value);
                    s.dashboard.hovered_index = None;
                    tx.instant();
                });
            let button = if selected {
                button.fill(Color::srgb(0x373A41))
            } else {
                button.hover(k.c.surface_hover)
            };
            button.child(text(title).font(k.ty.small).color(if selected {
                k.c.text_base
            } else {
                k.c.text_muted
            }))
        }))
}
