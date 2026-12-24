use super::format::{duration, earnings, rate};
use crate::model::report::ReportData;
use typst::foundations::{Dict, IntoValue};
use typst_as_lib::TypstEngine;

pub fn export(data: &ReportData) -> Result<Vec<u8>, String> {
    let engine = TypstEngine::builder()
        .main_file(include_str!("templates/report.typ"))
        .fonts(typst_assets::fonts())
        .build();
    let document = engine
        .compile_with_input(inputs(data))
        .output
        .map_err(|error| format!("Report layout failed: {error:?}"))?;
    typst_pdf::pdf(&document, &Default::default())
        .map_err(|errors| format!("PDF export failed: {errors:?}"))
}

fn inputs(data: &ReportData) -> Dict {
    let mut fields = Dict::new();
    let dates = format!(
        "{} – {}",
        data.from.format("%b %-d, %Y"),
        data.to.format("%b %-d, %Y")
    );
    for (name, value) in [
        ("period", dates),
        ("scope", data.scope.clone()),
        ("time", duration(data.summary.duration)),
        ("tasks", data.completed.to_string()),
        ("total", earnings(&data.summary)),
        ("conversion", data.rate_note.clone().unwrap_or_default()),
        ("snapshot", data.live_as_of.clone().unwrap_or_default()),
    ] {
        fields.insert(name.into(), value.into_value());
    }
    let rows: Vec<_> = data
        .rows
        .iter()
        .map(|r| {
            vec![
                r.path[2].clone(),
                r.path[..2].join(" / "),
                duration(r.summary.duration),
                rate(r.rate),
                earnings(&r.summary),
            ]
        })
        .collect();
    fields.insert("rows".into(), rows.into_value());
    let charts: Vec<_> = super::format::charts(data)
        .map(|(_, label, bars)| {
            let mut chart = Dict::new();
            chart.insert("label".into(), label.into_value());
            chart.insert("bars".into(), bars.into_value());
            chart
        })
        .collect();
    fields.insert("charts".into(), charts.into_value());
    fields
}
