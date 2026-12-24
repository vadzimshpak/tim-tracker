use crate::state::State;
use crate::viewmodel::today::{Calendar, CalendarHover, TodayViewModel};
use chrono::{Datelike, Months, NaiveDate};
use rune::{Color, Cursor, El, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{HoverCard, Kit, Placement};

pub(super) fn trigger(date: NaiveDate, vm: &TodayViewModel, k: &Kit, overlays: &mut Vec<El>) -> El {
    if let Some(calendar) = &vm.calendar
        && calendar.hover.is_some()
    {
        HoverCard::new("day-menu")
            .anchor_key("today-date")
            .placement(Placement::BottomStart)
            .gutter(0.)
            .width(258.)
            .open(true)
            .on_hover_tx(|s: &mut State, inside, tx| hover(s, CalendarHover::Menu, inside, tx))
            .child(month(calendar, date, k))
            .build_overlay(k, overlays);
    }
    let format = if vm.history.is_none() {
        "Today, %B %-d, %Y"
    } else {
        "%A, %B %-d, %Y"
    };
    row()
        .key("today-date")
        .max_w(258.)
        .items_center()
        .min_w(0.)
        .gap(6.)
        .h(36.)
        .px(6.)
        .radius(6.)
        .cursor(Cursor::Pointer)
        .hover(k.c.surface_hover)
        .hit()
        .on_hover_change(move |s: &mut State, inside, tx: &mut Tx| {
            if inside && s.today.calendar.as_ref().is_none_or(|c| c.hover.is_none()) {
                s.show_calendar(date);
            }
            hover(s, CalendarHover::Trigger, inside, tx)
        })
        .child(
            text(date.format(format).to_string())
                .min_w(0.)
                .truncate_fade()
                .font(TextStyle {
                    size: 18.,
                    line_height: 24.,
                    ..k.ty.body_medium
                })
                .color(k.c.text_base),
        )
        .child(
            icon(k.glyph.chevron_down, 16.)
                .key("day-chevron")
                .color(k.c.text_muted),
        )
}

fn hover(s: &mut State, part: CalendarHover, inside: bool, tx: &mut Tx) {
    if let Some(calendar) = &mut s.today.calendar {
        if inside {
            calendar.hover = Some(part);
        } else if calendar.hover == Some(part) {
            calendar.hover = None;
        }
        tx.instant();
    }
}

fn month(calendar: &Calendar, selected: NaiveDate, k: &Kit) -> El {
    let first = calendar.month;
    let offset = first.weekday().num_days_from_monday() as i64;
    let weekdays = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    let mut grid = col()
        .key("day-grid")
        .padding(6.)
        .gap(3.)
        .child(navigation(calendar, k))
        .child(row().children(weekdays.map(|day| {
            el().size(34., 22.)
                .center()
                .child(text(day).font(k.ty.small).color(k.c.text_muted))
        })));
    for week in 0..6 {
        let cells = (0..7).map(|d| {
            let date = first.checked_add_signed(chrono::Duration::days(week * 7 + d - offset));
            match date.filter(|date| date.month() == first.month()) {
                Some(date) => day_cell(calendar, date, selected == date, k),
                None => el().key(format!("blank-{week}-{d}")).size(34., 32.),
            }
        });
        grid = grid.child(row().key(format!("week-{week}")).children(cells));
    }
    grid.child(
        row()
            .w_full()
            .h(30.)
            .radius(5.)
            .center()
            .key("calendar-today")
            .hover(k.c.surface_hover)
            .cursor(Cursor::Pointer)
            .role("button")
            .on_press(|s: &mut State, tx: &mut Tx| {
                s.today.history = None;
                s.refresh();
                tx.instant();
            })
            .child(text("Today").font(k.ty.body_medium).color(k.c.text_base)),
    )
}

fn navigation(calendar: &Calendar, k: &Kit) -> El {
    let first = calendar.month;
    let button = |key: &'static str, title: &'static str, target: Option<NaiveDate>| {
        let button = el().key(key).size(27., 30.).radius(5.).center().child(
            text(title)
                .font(TextStyle::new(18., 500.))
                .color(k.c.text_base),
        );
        if let Some(date) = target.filter(|d| *d <= calendar.today) {
            button
                .cursor(Cursor::Pointer)
                .role("button")
                .hover(k.c.surface_hover)
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.show_calendar(date);
                    tx.instant();
                })
        } else {
            button.opacity(0.25)
        }
    };
    row()
        .w_full()
        .items_center()
        .child(button(
            "prev-year",
            "\u{ab}",
            first.checked_sub_months(Months::new(12)),
        ))
        .child(button(
            "prev-month",
            "\u{2039}",
            first.checked_sub_months(Months::new(1)),
        ))
        .child(
            el().grow(1.).center().child(
                text(first.format("%B %Y").to_string())
                    .font(k.ty.body_medium)
                    .color(k.c.text_base),
            ),
        )
        .child(button(
            "next-month",
            "\u{203a}",
            first.checked_add_months(Months::new(1)),
        ))
        .child(button(
            "next-year",
            "\u{bb}",
            first.checked_add_months(Months::new(12)),
        ))
}

fn day_cell(calendar: &Calendar, date: NaiveDate, selected: bool, k: &Kit) -> El {
    let mut cell = el()
        .key(format!("day-{date}"))
        .size(34., 32.)
        .center()
        .radius(7.)
        .child(
            text(date.day().to_string())
                .font(k.ty.small)
                .color(k.c.text_base),
        );
    if date > calendar.today {
        return cell.opacity(0.28);
    }
    if selected {
        cell = cell.fill(k.c.text_base.alpha(0.14));
    }
    if calendar.activity.contains(&date) {
        cell = cell.child(
            el().key(format!("activity-{date}"))
                .absolute(14.5, 25.)
                .size(5., 5.)
                .radius(2.5)
                .fill(Color::srgb(0x43D69C)),
        );
    }
    cell.role("button")
        .label(date.to_string())
        .hover(k.c.surface_hover)
        .cursor(Cursor::Pointer)
        .on_press(move |s: &mut State, tx: &mut Tx| {
            s.show_day(date);
            tx.instant();
        })
}
