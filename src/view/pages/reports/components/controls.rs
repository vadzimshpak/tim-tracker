use crate::{model::report::ReportData, state::State, viewmodel::LoadState};
use chrono::Months;
use rune::{El, TextStyle, Tx, row, text};
use rune_kit::{Button, ButtonVariant, Kit, Select, SelectAppearance};

pub(crate) fn header(s: &State, k: &Kit) -> El {
    let busy = s.export.is_some();
    row()
        .key("report-header")
        .w_full()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap(8.)
        .child(
            text("Reports")
                .font(TextStyle::new(22., 600.))
                .color(k.c.text_base),
        )
        .child(
            Button::new(if busy { "Exporting..." } else { "Export PDF" })
                .variant(ButtonVariant::Submit)
                .disabled(busy || !matches!(s.reports.data, LoadState::Ready(Some(_))))
                .on_press(State::export_report)
                .build(k)
                .key("export-pdf"),
        )
}

pub(crate) fn filters(s: &State, report: &ReportData, k: &Kit, overlays: &mut Vec<El>) -> El {
    let previous = report.from.checked_sub_months(Months::new(1));
    let next = report
        .from
        .checked_add_months(Months::new(1))
        .filter(|month| Some(*month) <= s.reports.current);
    let change = |title: &'static str, month: Option<chrono::NaiveDate>, key: &'static str| {
        Button::new(title)
            .disabled(month.is_none())
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.reports.month = month;
                s.refresh();
                tx.instant();
            })
            .build(k)
            .key(key)
    };
    row()
        .key("report-filters")
        .w_full()
        .items_center()
        .flex_wrap()
        .gap(12.)
        .child(
            row()
                .items_center()
                .gap(8.)
                .child(change("‹", previous, "report-prev"))
                .child(
                    text(report.from.format("%B %Y").to_string())
                        .font(k.ty.body_medium)
                        .color(k.c.text_base),
                )
                .child(change("›", next, "report-next")),
        )
        .child(projects(s, report, k, overlays))
        .child(
            Button::new("Refresh")
                .on_press(|s: &mut State, tx: &mut Tx| {
                    s.refresh();
                    tx.instant();
                })
                .build(k)
                .key("report-refresh"),
        )
}

fn projects(s: &State, report: &ReportData, k: &Kit, overlays: &mut Vec<El>) -> El {
    let labels: Vec<_> = s
        .reports
        .choices
        .iter()
        .map(|(name, _)| name.as_str())
        .collect();
    Select::new("report-project", &labels)
        .appearance(SelectAppearance::Field)
        .label("Project")
        .current(Some(&report.scope))
        .open(s.reports.menu)
        .on_toggle(|s: &mut State| s.reports.menu = !s.reports.menu)
        .on_close(|s: &mut State| s.reports.menu = false)
        .on_choose(|s: &mut State, value, tx| {
            s.reports.scope = s
                .reports
                .choices
                .iter()
                .find(|(name, _)| name == value)
                .map(|(_, scope)| *scope);
            s.refresh();
            tx.instant();
        })
        .build(k, overlays)
        .w(238.)
}
