use crate::state::State;
use crate::viewmodel::dashboard::{DashboardViewModel, Grouping, Period, PeriodHover};
use rune::{Color, Cursor, El, Tx, el, icon, row, text};
use rune_kit::{HoverCard, Kit, Placement};

pub(crate) fn grouping_picker(current: Grouping, k: &Kit) -> El {
    let options = [
        (Grouping::Days, "group-days", "Days", 54.),
        (Grouping::Months, "group-months", "Months", 68.),
        (Grouping::Years, "group-years", "Years", 58.),
    ];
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
                    s.dashboard.grouping = value;
                    s.dashboard.period_hover = None;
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

pub(crate) fn period_picker(
    dates: String,
    vm: &DashboardViewModel,
    k: &Kit,
    overlays: &mut Vec<El>,
) -> El {
    let title = text(dates).font(k.ty.body_medium).color(k.c.text_base);
    if vm.grouping != Grouping::Days {
        return title.key("dashboard-dates");
    }
    if vm.period_hover.is_some() {
        let mut menu = HoverCard::new("period-picker")
            .open(true)
            .anchor_key("dashboard-dates")
            .placement(Placement::BottomEnd)
            .width(148.)
            .gutter(0.)
            .role("menu")
            .label("Date range")
            .on_hover_tx(|s: &mut State, inside, tx| hover(s, PeriodHover::Menu, inside, tx));
        for (period, key, title) in [
            (Period::Week, "range-7", "7 days"),
            (Period::TwoWeeks, "range-14", "14 days"),
            (Period::ThirtyDays, "range-30", "30 days"),
            (Period::CurrentMonth, "range-month", "This month"),
        ] {
            menu = menu.child(period_item(period, title, vm.range == period, k).key(key));
        }
        menu.build_overlay(k, overlays);
    }
    row()
        .key("dashboard-dates")
        .items_center()
        .gap(6.)
        .padding(6.)
        .radius(6.)
        .cursor(Cursor::Pointer)
        .hover(k.c.surface_hover)
        .hit()
        .on_hover_change(|s: &mut State, inside, tx: &mut Tx| {
            hover(s, PeriodHover::Dates, inside, tx)
        })
        .child(title)
        .child(
            icon(k.glyph.chevron_down, 14.)
                .key("period-chevron")
                .color(k.c.text_muted),
        )
}

fn hover(s: &mut State, part: PeriodHover, inside: bool, tx: &mut Tx) {
    let current = &mut s.dashboard.period_hover;
    if inside {
        *current = Some(part);
    } else if *current == Some(part) {
        *current = None;
    }
    tx.instant();
}

fn period_item(period: Period, title: &str, selected: bool, k: &Kit) -> El {
    row()
        .role("menuitem")
        .w_full()
        .h(32.)
        .items_center()
        .px(10.)
        .radius(5.)
        .cursor(Cursor::Pointer)
        .hover(k.c.surface_hover)
        .child(
            text(title)
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .grow(1.),
        )
        .children(selected.then(|| icon(k.glyph.check_small, 16.).color(k.c.text_base)))
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.dashboard.range = period;
            s.dashboard.period_hover = None;
            s.dashboard.hovered_index = None;
            tx.instant();
        })
}
