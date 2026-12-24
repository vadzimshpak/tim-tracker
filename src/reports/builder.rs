use crate::core::statistics::WorkSummary;
use crate::core::storage::{Storage, StorageResult, WorkTimeFilter};
use crate::model::report::{ReportData, ReportRow};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

pub fn build(
    storage: &dyn Storage,
    filter: WorkTimeFilter,
    scope: String,
    now: DateTime<Utc>,
) -> StorageResult<ReportData> {
    filter.validate()?;
    let completed = storage
        .completed_tasks_by_day(filter)?
        .values()
        .copied()
        .map(u64::from)
        .sum();
    let conversion = crate::core::exchange::Conversion::from_storage(storage);
    let summary = WorkSummary::for_display(conversion.clone());
    let mut report = ReportData {
        from: filter.from,
        to: filter.to,
        scope,
        completed,
        rows: Vec::new(),
        rate_note: crate::core::exchange::Conversion::note(storage),
        summary: summary.clone(),
        daily: vec![summary.clone(); (filter.to - filter.from).num_days() as usize + 1],
        live_as_of: None,
    };
    let mut indices = HashMap::new();
    for record in storage.work_times(filter)? {
        let period = record.period;
        if period.is_running() {
            report.live_as_of = Some(
                now.with_timezone(&record.zone)
                    .format("%Y-%m-%d %H:%M:%S %Z")
                    .to_string(),
            );
        }
        let rate = period.hourly_rate();
        let key = (period.task_id(), rate.map(|r| (r.currency(), r.amount())));
        let index = *indices.entry(key).or_insert_with(|| {
            report.rows.push(ReportRow {
                path: record
                    .path
                    .unwrap_or_else(|| [String::new(), String::new(), "No task".into()]),
                rate: rate.map(|r| conversion.as_ref().map_or(r, |fx| fx.convert(r))),
                summary: summary.clone(),
            });
            report.rows.len() - 1
        });
        report.rows[index].summary.include(&period, now);
        report.summary.include(&period, now);
        report.daily[(record.day - filter.from).num_days() as usize].include(&period, now);
    }
    Ok(report)
}
