use crate::core::calendar::DaySpan;
use chrono::{DateTime, Utc};
use chrono_tz::Tz;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrencyDisplay {
    pub unified: bool,
    pub base: super::Currency,
}

impl CurrencyDisplay {
    pub fn unified(base: super::Currency) -> Self {
        Self {
            unified: true,
            base,
        }
    }
    pub fn target(self) -> Option<super::Currency> {
        self.unified.then_some(self.base)
    }
}

impl Default for CurrencyDisplay {
    fn default() -> Self {
        Self {
            unified: false,
            base: super::Currency::Usd,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub currency_display: CurrencyDisplay,
    pub timezone: Tz,
    pub previous_day: Option<DaySpan>,
}

impl Default for Settings {
    fn default() -> Self {
        let timezone = iana_time_zone::get_timezone()
            .ok()
            .and_then(|name| name.parse().ok())
            .unwrap_or(chrono_tz::UTC);
        Self {
            currency_display: CurrencyDisplay::default(),
            timezone,
            previous_day: None,
        }
    }
}

impl Settings {
    pub fn day(self, at: DateTime<Utc>) -> Option<DaySpan> {
        let local = at.with_timezone(&self.timezone).date_naive();
        let Some(old) = self.previous_day else {
            return DaySpan::new(local, self.timezone);
        };
        if at < old.start {
            return DaySpan::new(at.with_timezone(&old.zone).date_naive(), old.zone);
        }
        if at < old.end {
            return Some(old);
        }
        // The first new workday begins at the old midnight, even when the new
        // local clock still shows yesterday. Never reopen the previous date.
        let first = old
            .date
            .succ_opt()?
            .max(old.end.with_timezone(&self.timezone).date_naive());
        if local > first {
            return DaySpan::new(local, self.timezone);
        }
        let mut day = first
            .iter_days()
            .find_map(|date| DaySpan::new(date, self.timezone))?;
        day.start = old.end;
        Some(day)
    }
}
