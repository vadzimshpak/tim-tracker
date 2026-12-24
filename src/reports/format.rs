pub use crate::core::format::format_duration as duration;
use crate::core::statistics::WorkSummary;
use crate::model::Money;
fn amount(value: Money) -> String {
    format!("{} {:.2}", value.currency().code(), value.amount())
}

pub fn rate(value: Option<Money>) -> String {
    value.map_or_else(|| "-".into(), |m| format!("{}/h", amount(m)))
}

pub fn earnings(summary: &WorkSummary) -> String {
    summary
        .earnings()
        .iter()
        .copied()
        .map(amount)
        .collect::<Vec<_>>()
        .join("   ")
}

pub fn charts(
    data: &crate::model::report::ReportData,
) -> impl Iterator<Item = (crate::model::Currency, String, Vec<f64>)> + '_ {
    data.summary.currencies().filter_map(|currency| {
        let amounts: Vec<_> = data.daily.iter().map(|d| d.amount(currency)).collect();
        let peak = amounts.iter().max().copied()?;
        if peak.is_zero() {
            return None;
        }
        let heights: Vec<_> = amounts
            .into_iter()
            .map(|amount| f64::try_from(amount / peak).unwrap_or_default())
            .collect();
        Some((
            currency,
            format!("{}  \u{b7}  peak {peak:.2}", currency.code()),
            heights,
        ))
    })
}
