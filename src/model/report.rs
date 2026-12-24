use super::Money;
use crate::core::statistics::WorkSummary;
use chrono::NaiveDate;

pub struct ReportData {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub scope: String,
    pub summary: WorkSummary,
    pub completed: u64,
    pub rows: Vec<ReportRow>,
    pub daily: Vec<WorkSummary>,
    pub rate_note: Option<String>,
    pub live_as_of: Option<String>,
}

pub struct ReportRow {
    pub path: [String; 3],
    pub rate: Option<Money>,
    pub summary: WorkSummary,
}
