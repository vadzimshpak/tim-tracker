use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DaySpan {
    pub date: NaiveDate,
    pub zone: Tz,
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl DaySpan {
    pub fn new(date: NaiveDate, zone: Tz) -> Option<Self> {
        let start = midnight(date, zone)?;
        let end = date
            .succ_opt()?
            .iter_days()
            .find_map(|day| midnight(day, zone))?;
        Some(Self {
            date,
            zone,
            start,
            end,
        })
    }
}

// Midnight may repeat, be skipped, or belong to an entirely skipped date.
fn midnight(date: NaiveDate, zone: Tz) -> Option<DateTime<Utc>> {
    (0..1440).find_map(|minute| {
        date.and_hms_opt(minute / 60, minute % 60, 0)?
            .and_local_timezone(zone)
            .earliest()
            .map(|t| t.to_utc())
    })
}

#[cfg(test)]
pub fn start_of_day(date: NaiveDate) -> Option<DateTime<chrono::Local>> {
    midnight(date, crate::model::Settings::default().timezone)
        .map(|t| t.with_timezone(&chrono::Local))
}
